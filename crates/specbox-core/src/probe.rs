use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::fs;
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::path::PathBuf;
use std::process::Stdio;
use std::sync::{mpsc, Mutex, OnceLock};
use std::time::{Duration, Instant};

const TOOLS_CACHE_TTL: Duration = Duration::from_millis(500);
type ToolsMemCache = HashMap<PathBuf, (Instant, BTreeMap<String, ProbeResult>)>;

fn tools_mem_cache() -> &'static Mutex<ToolsMemCache> {
    static CACHE: OnceLock<Mutex<ToolsMemCache>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

use crate::error::Result;
use crate::models::McpServer;
use crate::secrets::resolve_mcp_secrets;
use crate::store::Store;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpToolInfo {
    pub name: String,
    pub description: Option<String>,
    #[serde(default)]
    pub input_schema: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProbeResult {
    pub name: String,
    pub ok: bool,
    pub latency_ms: u64,
    pub detail: String,
    pub tools: Vec<McpToolInfo>,
}

pub fn load_tools_cache(store: &Store) -> Result<BTreeMap<String, ProbeResult>> {
    let path = store.root().join("tools_cache.json");
    if let Ok(guard) = tools_mem_cache().lock() {
        if let Some((at, val)) = guard.get(&path) {
            if at.elapsed() < TOOLS_CACHE_TTL {
                return Ok(val.clone());
            }
        }
    }
    if !path.exists() {
        return Ok(BTreeMap::new());
    }
    let raw = fs::read_to_string(&path)?;
    let parsed: BTreeMap<String, ProbeResult> = serde_json::from_str(&raw).unwrap_or_default();
    if let Ok(mut guard) = tools_mem_cache().lock() {
        guard.insert(path, (Instant::now(), parsed.clone()));
    }
    Ok(parsed)
}

pub fn save_tools_cache_entry(store: &Store, result: &ProbeResult) -> Result<()> {
    let mut cache = load_tools_cache(store)?;
    cache.insert(result.name.clone(), result.clone());
    let path = store.root().join("tools_cache.json");
    fs::write(&path, serde_json::to_string_pretty(&cache)?)?;
    if let Ok(mut guard) = tools_mem_cache().lock() {
        guard.insert(path, (Instant::now(), cache));
    }
    Ok(())
}

/// Probes multiple MCP servers concurrently using scoped threads.
pub fn probe_all_mcps(servers: &[(String, McpServer)]) -> Vec<ProbeResult> {
    std::thread::scope(|scope| {
        let handles: Vec<_> = servers
            .iter()
            .map(|(name, srv)| scope.spawn(move || probe_mcp(name, srv)))
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    })
}

/// Probes an MCP server by sending a JSON-RPC `initialize` request + `tools/list` (stdio)
/// or checking TCP reachability (HTTP/SSE).
pub fn probe_mcp(name: &str, raw_server: &McpServer) -> ProbeResult {
    let srv = resolve_mcp_secrets(raw_server);
    let start = Instant::now();

    if let Some(url) = &srv.url {
        return probe_http(name, url, start);
    }

    let Some(cmd) = &srv.command else {
        return ProbeResult {
            name: name.to_string(),
            ok: false,
            latency_ms: 0,
            detail: "no command or url configured".to_string(),
            tools: Vec::new(),
        };
    };

    let mut child = match crate::process_util::hidden_command(cmd)
        .args(&srv.args)
        .envs(&srv.env)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(c) => c,
        Err(e) => {
            return ProbeResult {
                name: name.to_string(),
                ok: false,
                latency_ms: start.elapsed().as_millis() as u64,
                detail: format!("failed to spawn `{cmd}`: {e}"),
                tools: Vec::new(),
            };
        }
    };

    if let Some(mut stdin) = child.stdin.take() {
        let init_req = "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{\"protocolVersion\":\"2024-11-05\",\"capabilities\":{},\"clientInfo\":{\"name\":\"specbox\",\"version\":\"0.1.0\"}}}\n";
        let initialized_notif = "{\"jsonrpc\":\"2.0\",\"method\":\"notifications/initialized\"}\n";
        let tools_req = "{\"jsonrpc\":\"2.0\",\"id\":2,\"method\":\"tools/list\",\"params\":{}}\n";
        let _ = stdin.write_all(init_req.as_bytes());
        let _ = stdin.write_all(initialized_notif.as_bytes());
        let _ = stdin.write_all(tools_req.as_bytes());
        let _ = stdin.flush();
    }

    let stdout = child.stdout.take();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        if let Some(out) = stdout {
            let reader = BufReader::new(out);
            for line in reader.lines().map_while(|l| l.ok()) {
                if !line.trim().is_empty() && tx.send(line).is_err() {
                    break;
                }
            }
        }
    });

    let mut init_ok = false;
    let mut tools = Vec::new();
    let mut first_line = String::new();
    let deadline = Instant::now() + Duration::from_secs(3);

    while Instant::now() < deadline {
        let remaining = deadline.saturating_duration_since(Instant::now());
        let Ok(line) = rx.recv_timeout(remaining) else {
            break;
        };
        if first_line.is_empty() {
            first_line = line.clone();
        }
        if let Ok(val) = serde_json::from_str::<serde_json::Value>(&line) {
            let id = val.get("id").and_then(|v| v.as_i64());
            if id == Some(1) && (val.get("result").is_some() || val.get("error").is_some()) {
                init_ok = val.get("result").is_some();
                if !init_ok {
                    break;
                }
            } else if id == Some(2) {
                if let Some(arr) = val
                    .get("result")
                    .and_then(|r| r.get("tools"))
                    .and_then(|t| t.as_array())
                {
                    for t in arr {
                        if let Some(t_name) = t.get("name").and_then(|v| v.as_str()) {
                            tools.push(McpToolInfo {
                                name: t_name.to_string(),
                                description: t
                                    .get("description")
                                    .and_then(|v| v.as_str())
                                    .map(str::to_string),
                                input_schema: t.get("inputSchema").cloned(),
                            });
                        }
                    }
                }
                break;
            }
        }
    }

    let _ = child.kill();
    let _ = child.wait();

    let detail = if init_ok {
        if tools.is_empty() {
            "MCP initialize handshake succeeded".to_string()
        } else {
            format!("MCP handshake OK ({} tools discovered)", tools.len())
        }
    } else if first_line.is_empty() {
        "timed out waiting for MCP initialize response (3s)".to_string()
    } else {
        format!("unexpected response: {}", first_line.trim())
    };

    ProbeResult {
        name: name.to_string(),
        ok: init_ok,
        latency_ms: start.elapsed().as_millis() as u64,
        detail,
        tools,
    }
}

fn probe_http(name: &str, url: &str, start: Instant) -> ProbeResult {
    let (is_https, scheme_port, rest) = if let Some(r) = url.strip_prefix("https://") {
        (true, 443u16, r)
    } else if let Some(r) = url.strip_prefix("http://") {
        (false, 80u16, r)
    } else {
        return ProbeResult {
            name: name.to_string(),
            ok: false,
            latency_ms: 0,
            detail: format!("unsupported URL scheme: {url}"),
            tools: Vec::new(),
        };
    };

    let (host_port, path_part) = match rest.find('/') {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, "/"),
    };
    let addr_str = if host_port.contains(':') {
        host_port.to_string()
    } else {
        format!("{host_port}:{scheme_port}")
    };

    let Ok(mut addrs) = addr_str.to_socket_addrs() else {
        return ProbeResult {
            name: name.to_string(),
            ok: false,
            latency_ms: start.elapsed().as_millis() as u64,
            detail: format!("could not resolve host '{addr_str}'"),
            tools: Vec::new(),
        };
    };

    let Some(addr) = addrs.next() else {
        return ProbeResult {
            name: name.to_string(),
            ok: false,
            latency_ms: start.elapsed().as_millis() as u64,
            detail: format!("no addresses for '{addr_str}'"),
            tools: Vec::new(),
        };
    };

    match TcpStream::connect_timeout(&addr, Duration::from_secs(3)) {
        Ok(mut stream) => {
            if is_https {
                return ProbeResult {
                    name: name.to_string(),
                    ok: true,
                    latency_ms: start.elapsed().as_millis() as u64,
                    detail: format!("HTTPS endpoint {addr_str} reachable"),
                    tools: Vec::new(),
                };
            }

            let _ = stream.set_read_timeout(Some(Duration::from_secs(3)));
            let body = "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"tools/list\",\"params\":{}}";
            let req = format!(
                "POST {path_part} HTTP/1.1\r\nHost: {host_port}\r\nContent-Type: application/json\r\nAccept: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                body.len()
            );
            let mut tools = Vec::new();
            let mut detail = format!("HTTP endpoint {addr_str} reachable");
            if stream.write_all(req.as_bytes()).is_ok() {
                let mut raw_resp = String::new();
                if stream.read_to_string(&mut raw_resp).is_ok() {
                    if let Some((_, json_part)) = raw_resp.split_once("\r\n\r\n") {
                        if let Ok(val) = serde_json::from_str::<serde_json::Value>(json_part.trim()) {
                            if let Some(arr) = val
                                .get("result")
                                .and_then(|r| r.get("tools"))
                                .and_then(|t| t.as_array())
                            {
                                for t in arr {
                                    if let Some(t_name) = t.get("name").and_then(|v| v.as_str()) {
                                        tools.push(McpToolInfo {
                                            name: t_name.to_string(),
                                            description: t
                                                .get("description")
                                                .and_then(|v| v.as_str())
                                                .map(str::to_string),
                                            input_schema: t.get("inputSchema").cloned(),
                                        });
                                    }
                                }
                                detail = format!("HTTP MCP OK ({} tools discovered)", tools.len());
                            }
                        }
                    }
                }
            }

            ProbeResult {
                name: name.to_string(),
                ok: true,
                latency_ms: start.elapsed().as_millis() as u64,
                detail,
                tools,
            }
        }
        Err(e) => ProbeResult {
            name: name.to_string(),
            ok: false,
            latency_ms: start.elapsed().as_millis() as u64,
            detail: format!("connection to {addr_str} failed: {e}"),
            tools: Vec::new(),
        },
    }
}
