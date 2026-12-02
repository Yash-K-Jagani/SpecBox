use serde::Serialize;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpStream, ToSocketAddrs};
use std::process::{Command, Stdio};
use std::sync::mpsc;
use std::time::{Duration, Instant};

use crate::models::McpServer;
use crate::secrets::resolve_mcp_secrets;

#[derive(Debug, Clone, Serialize)]
pub struct ProbeResult {
    pub name: String,
    pub ok: bool,
    pub latency_ms: u64,
    pub detail: String,
}

/// Probes an MCP server by sending a JSON-RPC `initialize` request (stdio)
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
        };
    };

    let mut child = match Command::new(cmd)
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
            };
        }
    };

    if let Some(mut stdin) = child.stdin.take() {
        let init_req = "{\"jsonrpc\":\"2.0\",\"id\":1,\"method\":\"initialize\",\"params\":{\"protocolVersion\":\"2024-11-05\",\"capabilities\":{},\"clientInfo\":{\"name\":\"specbox\",\"version\":\"0.1.0\"}}}\n";
        let _ = stdin.write_all(init_req.as_bytes());
        let _ = stdin.flush();
    }

    let stdout = child.stdout.take();
    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        if let Some(out) = stdout {
            let mut reader = BufReader::new(out);
            let mut line = String::new();
            if reader.read_line(&mut line).is_ok() && !line.trim().is_empty() {
                let _ = tx.send(line);
            }
        }
    });

    let res = match rx.recv_timeout(Duration::from_secs(3)) {
        Ok(line) => {
            let valid = serde_json::from_str::<serde_json::Value>(&line)
                .map(|v| v.get("result").is_some() || v.get("error").is_some())
                .unwrap_or(false);
            ProbeResult {
                name: name.to_string(),
                ok: valid,
                latency_ms: start.elapsed().as_millis() as u64,
                detail: if valid {
                    "MCP initialize handshake succeeded".to_string()
                } else {
                    format!("unexpected response: {}", line.trim())
                },
            }
        }
        Err(_) => ProbeResult {
            name: name.to_string(),
            ok: false,
            latency_ms: start.elapsed().as_millis() as u64,
            detail: "timed out waiting for MCP initialize response (3s)".to_string(),
        },
    };

    let _ = child.kill();
    let _ = child.wait();
    res
}

fn probe_http(name: &str, url: &str, start: Instant) -> ProbeResult {
    let (scheme_port, rest) = if let Some(r) = url.strip_prefix("https://") {
        (443u16, r)
    } else if let Some(r) = url.strip_prefix("http://") {
        (80u16, r)
    } else {
        return ProbeResult {
            name: name.to_string(),
            ok: false,
            latency_ms: 0,
            detail: format!("unsupported URL scheme: {url}"),
        };
    };

    let host_port = rest.split('/').next().unwrap_or("");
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
        };
    };

    let Some(addr) = addrs.next() else {
        return ProbeResult {
            name: name.to_string(),
            ok: false,
            latency_ms: start.elapsed().as_millis() as u64,
            detail: format!("no addresses for '{addr_str}'"),
        };
    };

    match TcpStream::connect_timeout(&addr, Duration::from_secs(3)) {
        Ok(_) => ProbeResult {
            name: name.to_string(),
            ok: true,
            latency_ms: start.elapsed().as_millis() as u64,
            detail: format!("endpoint {addr_str} reachable"),
        },
        Err(e) => ProbeResult {
            name: name.to_string(),
            ok: false,
            latency_ms: start.elapsed().as_millis() as u64,
            detail: format!("connection to {addr_str} failed: {e}"),
        },
    }
}
