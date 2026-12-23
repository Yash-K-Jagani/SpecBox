use serde::Serialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::io::{self, BufRead, BufReader, Write};
use std::path::Path;
use std::process::Stdio;
use std::sync::mpsc;
use std::time::{Duration, Instant};

use crate::error::{Result, SpecBoxError};
use crate::guardrails::{
    append_audit_log, evaluate_tool_policy, load_guardrails, make_audit_entry,
    redact_sensitive_output, ToolPolicyAction,
};
use crate::hooks::{run_hooks, HookEvent};
use crate::mcp_server::{handle_builtin_tool_call, tool_definitions as builtin_tool_definitions};
use crate::probe::load_tools_cache;
use crate::secrets::resolve_mcp_secrets;
use crate::store::Store;
use crate::workflows::{load_workflows, run_workflow_by_id};

#[derive(Debug, Clone, Serialize)]
pub struct ToolCallResult {
    pub ok: bool,
    pub mcp: String,
    pub tool: String,
    pub duration_ms: u64,
    pub content: Value,
    pub raw_text: String,
    pub stderr: String,
    pub policy_status: String,
}

/// Executes a live `tools/call` against a configured MCP server (stdio JSON-RPC),
/// resolving OS keyring secrets at runtime, enforcing guardrails, redacting sensitive output,
/// and recording the call in `audit.jsonl`.
pub fn call_mcp_tool(
    store: &Store,
    mcp_name: &str,
    tool_name: &str,
    arguments: Value,
    source: &str,
) -> Result<ToolCallResult> {
    let start = Instant::now();
    let decision = evaluate_tool_policy(store, mcp_name, tool_name, &arguments)?;
    if decision.action == ToolPolicyAction::Deny {
        let _ = append_audit_log(
            store,
            &make_audit_entry(source, mcp_name, tool_name, "denied", 0, &decision.reason),
        );
        let _ = run_hooks(
            store,
            HookEvent::GuardrailDeny,
            &[("SPECBOX_MCP", mcp_name), ("SPECBOX_TOOL", tool_name)],
        );
        return Ok(ToolCallResult {
            ok: false,
            mcp: mcp_name.to_string(),
            tool: tool_name.to_string(),
            duration_ms: 0,
            content: json!({ "error": decision.reason }),
            raw_text: decision.reason,
            stderr: String::new(),
            policy_status: "denied".to_string(),
        });
    }

    let mcps = store.load_mcps()?;
    let raw_srv = mcps
        .servers
        .get(mcp_name)
        .ok_or_else(|| SpecBoxError::NotFound(format!("MCP server '{mcp_name}'")))?;
    let srv = resolve_mcp_secrets(raw_srv);

    let Some(cmd) = &srv.command else {
        if let Some(url) = &srv.url {
            return call_http_mcp_tool(
                store,
                mcp_name,
                tool_name,
                arguments,
                url,
                &srv.headers,
                source,
                start,
                decision.action,
            );
        }
        let msg = "MCP server has no command or url configured".to_string();
        let _ = append_audit_log(
            store,
            &make_audit_entry(source, mcp_name, tool_name, "error", 0, &msg),
        );
        return Ok(ToolCallResult {
            ok: false,
            mcp: mcp_name.to_string(),
            tool: tool_name.to_string(),
            duration_ms: start.elapsed().as_millis() as u64,
            content: json!({ "error": msg }),
            raw_text: msg,
            stderr: String::new(),
            policy_status: "allowed".to_string(),
        });
    };

    let mut child = crate::process_util::hidden_command(cmd)
        .args(&srv.args)
        .envs(&srv.env)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| SpecBoxError::Io(io::Error::new(io::ErrorKind::Other, format!("spawn `{cmd}`: {e}"))))?;

    if let Some(mut stdin) = child.stdin.take() {
        let init_req = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2024-11-05",
                "capabilities": {},
                "clientInfo": { "name": "specbox-proxy", "version": "0.5.0" }
            }
        });
        let initialized = json!({
            "jsonrpc": "2.0",
            "method": "notifications/initialized"
        });
        let call_req = json!({
            "jsonrpc": "2.0",
            "id": 2,
            "method": "tools/call",
            "params": {
                "name": tool_name,
                "arguments": if arguments.is_null() { json!({}) } else { arguments.clone() }
            }
        });
        let _ = writeln!(stdin, "{init_req}");
        let _ = writeln!(stdin, "{initialized}");
        let _ = writeln!(stdin, "{call_req}");
        let _ = stdin.flush();
    }

    let stdout = child.stdout.take();
    let stderr = child.stderr.take();

    let (tx, rx) = mpsc::channel();
    std::thread::spawn(move || {
        if let Some(out) = stdout {
            for line in BufReader::new(out).lines().map_while(|l| l.ok()) {
                if !line.trim().is_empty() && tx.send(line).is_err() {
                    break;
                }
            }
        }
    });

    let err_handle = std::thread::spawn(move || -> String {
        let mut buf = String::new();
        if let Some(mut err) = stderr {
            use std::io::Read;
            let _ = err.read_to_string(&mut buf);
        }
        buf
    });

    let mut result_val: Option<Value> = None;
    let mut error_val: Option<Value> = None;
    let deadline = Instant::now() + Duration::from_secs(12);

    while Instant::now() < deadline {
        let rem = deadline.saturating_duration_since(Instant::now());
        let Ok(line) = rx.recv_timeout(rem) else {
            break;
        };
        if let Ok(val) = serde_json::from_str::<Value>(&line) {
            if val.get("id").and_then(|v| v.as_i64()) == Some(2) {
                if let Some(res) = val.get("result") {
                    result_val = Some(res.clone());
                } else if let Some(err) = val.get("error") {
                    error_val = Some(err.clone());
                }
                break;
            }
        }
    }

    let _ = child.kill();
    let _ = child.wait();
    let stderr_text = err_handle.join().unwrap_or_default();
    let duration_ms = start.elapsed().as_millis() as u64;

    let gr = load_guardrails(store)?;
    let redact = |s: String| -> String {
        if gr.redact_secrets {
            redact_sensitive_output(store, &s)
        } else {
            s
        }
    };

    let (ok, content, raw_text, status) = if let Some(res) = result_val {
        let is_err = res.get("isError").and_then(|v| v.as_bool()).unwrap_or(false);
        let text = redact(serde_json::to_string_pretty(&res).unwrap_or_default());
        (!is_err, res, text, if is_err { "tool-error" } else { "ok" })
    } else if let Some(err) = error_val {
        let text = redact(serde_json::to_string_pretty(&err).unwrap_or_default());
        (false, err, text, "rpc-error")
    } else {
        let msg = "Timed out waiting for tools/call response (12s)".to_string();
        (false, json!({ "error": msg }), msg, "timeout")
    };

    let _ = append_audit_log(
        store,
        &make_audit_entry(
            source,
            mcp_name,
            tool_name,
            status,
            duration_ms,
            raw_text.chars().take(180).collect::<String>(),
        ),
    );

    Ok(ToolCallResult {
        ok,
        mcp: mcp_name.to_string(),
        tool: tool_name.to_string(),
        duration_ms,
        content,
        raw_text,
        stderr: redact(stderr_text),
        policy_status: match decision.action {
            ToolPolicyAction::Allow => "allowed",
            ToolPolicyAction::Confirm => "confirmed",
            ToolPolicyAction::Deny => "denied",
        }
        .to_string(),
    })
}

struct WarmWorker {
    child: std::process::Child,
    stdin: std::process::ChildStdin,
    rx: mpsc::Receiver<String>,
    next_id: i64,
}

impl WarmWorker {
    fn spawn_and_init(cmd: &str, args: &[String], env: &BTreeMap<String, String>) -> Result<Self> {
        let mut child = crate::process_util::hidden_command(cmd)
            .args(args)
            .envs(env)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|e| SpecBoxError::Io(io::Error::new(io::ErrorKind::Other, format!("spawn `{cmd}`: {e}"))))?;

        let mut stdin = child
            .stdin
            .take()
            .ok_or_else(|| SpecBoxError::InvalidConfig("failed to take child stdin".into()))?;
        let stdout = child.stdout.take();
        let (tx, rx) = mpsc::channel();
        std::thread::spawn(move || {
            if let Some(out) = stdout {
                for line in BufReader::new(out).lines().map_while(|l| l.ok()) {
                    if !line.trim().is_empty() && tx.send(line).is_err() {
                        break;
                    }
                }
            }
        });

        let init_req = json!({
            "jsonrpc": "2.0",
            "id": 1,
            "method": "initialize",
            "params": {
                "protocolVersion": "2024-11-05",
                "capabilities": {},
                "clientInfo": { "name": "specbox-proxy-warm", "version": "0.5.0" }
            }
        });
        let initialized = json!({
            "jsonrpc": "2.0",
            "method": "notifications/initialized"
        });
        writeln!(stdin, "{init_req}")?;
        writeln!(stdin, "{initialized}")?;
        stdin.flush()?;

        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline {
            let rem = deadline.saturating_duration_since(Instant::now());
            let Ok(line) = rx.recv_timeout(rem) else {
                break;
            };
            if let Ok(val) = serde_json::from_str::<Value>(&line) {
                if val.get("id").and_then(|v| v.as_i64()) == Some(1) {
                    break;
                }
            }
        }

        Ok(Self {
            child,
            stdin,
            rx,
            next_id: 2,
        })
    }

    fn is_alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    fn call_tool(&mut self, tool_name: &str, arguments: &Value) -> Result<(bool, Value, String, String)> {
        let req_id = self.next_id;
        self.next_id += 1;
        let call_req = json!({
            "jsonrpc": "2.0",
            "id": req_id,
            "method": "tools/call",
            "params": {
                "name": tool_name,
                "arguments": if arguments.is_null() { json!({}) } else { arguments.clone() }
            }
        });
        writeln!(self.stdin, "{call_req}")?;
        self.stdin.flush()?;

        let deadline = Instant::now() + Duration::from_secs(12);
        while Instant::now() < deadline {
            let rem = deadline.saturating_duration_since(Instant::now());
            let Ok(line) = self.rx.recv_timeout(rem) else {
                break;
            };
            if let Ok(val) = serde_json::from_str::<Value>(&line) {
                if val.get("id").and_then(|v| v.as_i64()) == Some(req_id) {
                    if let Some(res) = val.get("result") {
                        let is_err = res.get("isError").and_then(|v| v.as_bool()).unwrap_or(false);
                        let raw = serde_json::to_string_pretty(res).unwrap_or_default();
                        return Ok((!is_err, res.clone(), raw, if is_err { "tool-error" } else { "ok" }.to_string()));
                    } else if let Some(err) = val.get("error") {
                        let raw = serde_json::to_string_pretty(err).unwrap_or_default();
                        return Ok((false, err.clone(), raw, "rpc-error".to_string()));
                    }
                }
            }
        }
        Ok((false, json!({"error": "timeout"}), "Timed out waiting for tools/call (12s)".to_string(), "timeout".to_string()))
    }
}

impl Drop for WarmWorker {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn call_via_warm_pool(
    pool: &mut BTreeMap<String, WarmWorker>,
    store: &Store,
    mcp_name: &str,
    tool_name: &str,
    arguments: Value,
) -> Result<ToolCallResult> {
    let start = Instant::now();
    let decision = evaluate_tool_policy(store, mcp_name, tool_name, &arguments)?;
    if decision.action == ToolPolicyAction::Deny {
        let _ = append_audit_log(
            store,
            &make_audit_entry("proxy", mcp_name, tool_name, "denied", 0, &decision.reason),
        );
        let _ = run_hooks(
            store,
            HookEvent::GuardrailDeny,
            &[("SPECBOX_MCP", mcp_name), ("SPECBOX_TOOL", tool_name)],
        );
        return Ok(ToolCallResult {
            ok: false,
            mcp: mcp_name.to_string(),
            tool: tool_name.to_string(),
            duration_ms: 0,
            content: json!({ "error": decision.reason }),
            raw_text: decision.reason,
            stderr: String::new(),
            policy_status: "denied".to_string(),
        });
    }

    let mcps = store.load_mcps()?;
    let raw_srv = mcps
        .servers
        .get(mcp_name)
        .ok_or_else(|| SpecBoxError::NotFound(format!("MCP server '{mcp_name}'")))?;
    let srv = resolve_mcp_secrets(raw_srv);
    if srv.command.is_none() {
        return call_mcp_tool(store, mcp_name, tool_name, arguments, "proxy");
    }
    let cmd = srv.command.as_deref().unwrap_or("");
    let needs_spawn = match pool.get_mut(mcp_name) {
        Some(w) => !w.is_alive(),
        None => true,
    };
    if needs_spawn {
        pool.insert(
            mcp_name.to_string(),
            WarmWorker::spawn_and_init(cmd, &srv.args, &srv.env)?,
        );
    }

    let worker = pool.get_mut(mcp_name).unwrap();
    let (ok, content, raw, status) = worker.call_tool(tool_name, &arguments)?;
    let duration_ms = start.elapsed().as_millis() as u64;
    let gr = load_guardrails(store)?;
    let raw_text = if gr.redact_secrets {
        redact_sensitive_output(store, &raw)
    } else {
        raw
    };
    let _ = append_audit_log(
        store,
        &make_audit_entry(
            "proxy",
            mcp_name,
            tool_name,
            &status,
            duration_ms,
            raw_text.chars().take(180).collect::<String>(),
        ),
    );
    Ok(ToolCallResult {
        ok,
        mcp: mcp_name.to_string(),
        tool: tool_name.to_string(),
        duration_ms,
        content,
        raw_text,
        stderr: String::new(),
        policy_status: "allowed".to_string(),
    })
}

/// Runs SpecBox as a Unified MCP Gateway (`specbox proxy`) over stdio JSON-RPC 2.0.
/// Keeps a warm stdio worker pool for fast repeated tool calls, aggregates SpecBox built-in
/// introspection tools + enabled MCP tools + workflows, and enforces guardrails & audit logging.
pub fn serve_mcp_proxy(store: &Store, home_dir: &Path, project_dir: Option<&Path>) -> Result<()> {
    let stdin = io::stdin();
    let mut stdout = io::stdout();
    let mut warm_pool: BTreeMap<String, WarmWorker> = BTreeMap::new();

    for line in stdin.lock().lines() {
        let line = line?;
        if line.trim().is_empty() {
            continue;
        }
        let Ok(req) = serde_json::from_str::<Value>(&line) else {
            continue;
        };
        let id = req.get("id").cloned();
        let method = req.get("method").and_then(|m| m.as_str()).unwrap_or("");
        if id.is_none() {
            continue;
        }

        let resp = match method {
            "initialize" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": {
                    "protocolVersion": "2024-11-05",
                    "capabilities": { "tools": {} },
                    "serverInfo": { "name": "specbox-proxy", "version": "0.5.0" }
                }
            }),
            "tools/list" => {
                let tools = aggregate_proxy_tools(store, project_dir)?;
                json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "result": { "tools": tools }
                })
            }
            "tools/call" => {
                let params = req.get("params").cloned().unwrap_or(Value::Null);
                let tool_name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
                let args = params.get("arguments").cloned().unwrap_or(Value::Null);

                if tool_name.starts_with("specbox_") {
                    match handle_builtin_tool_call(store, home_dir, tool_name, &args) {
                        Ok(payload) => json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "result": {
                                "content": [{
                                    "type": "text",
                                    "text": serde_json::to_string_pretty(&payload).unwrap_or_default()
                                }]
                            }
                        }),
                        Err(e) => json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "result": {
                                "isError": true,
                                "content": [{ "type": "text", "text": e.to_string() }]
                            }
                        }),
                    }
                } else if let Some(wf_id) = tool_name.strip_prefix("workflow__") {
                    match run_workflow_by_id(store, wf_id) {
                        Ok(res) => json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "result": {
                                "isError": !res.ok,
                                "content": [{ "type": "text", "text": res.final_output }]
                            }
                        }),
                        Err(e) => json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "result": {
                                "isError": true,
                                "content": [{ "type": "text", "text": e.to_string() }]
                            }
                        }),
                    }
                } else if let Some((mcp, tool)) = tool_name.split_once("__") {
                    match call_via_warm_pool(&mut warm_pool, store, mcp, tool, args) {
                        Ok(res) => json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "result": {
                                "isError": !res.ok,
                                "content": [{ "type": "text", "text": res.raw_text }]
                            }
                        }),
                        Err(e) => json!({
                            "jsonrpc": "2.0",
                            "id": id,
                            "result": {
                                "isError": true,
                                "content": [{ "type": "text", "text": e.to_string() }]
                            }
                        }),
                    }
                } else {
                    json!({
                        "jsonrpc": "2.0",
                        "id": id,
                        "result": {
                            "isError": true,
                            "content": [{ "type": "text", "text": format!("Unknown proxy tool '{tool_name}'. Expected 'specbox_*' or '<mcp>__<tool>'.") }]
                        }
                    })
                }
            }
            _ => json!({
                "jsonrpc": "2.0",
                "id": id,
                "error": { "code": -32601, "message": format!("method not found: {method}") }
            }),
        };

        writeln!(stdout, "{}", serde_json::to_string(&resp)?)?;
        stdout.flush()?;
    }

    Ok(())
}

fn aggregate_proxy_tools(store: &Store, project_dir: Option<&Path>) -> Result<Vec<Value>> {
    let mut all = Vec::new();
    if let Some(arr) = builtin_tool_definitions().as_array() {
        all.extend(arr.clone());
    }

    let bundle = store.resolve_bundle(project_dir)?;
    let cache = load_tools_cache(store)?;
    let enabled_mcps: BTreeMap<String, _> = bundle.mcps;

    for (mcp_name, _) in enabled_mcps {
        if let Some(probe) = cache.get(&mcp_name) {
            for t in &probe.tools {
                let decision = evaluate_tool_policy(store, &mcp_name, &t.name, &Value::Null)?;
                if decision.action == ToolPolicyAction::Deny {
                    continue;
                }
                all.push(json!({
                    "name": format!("{mcp_name}__{}", t.name),
                    "description": format!(
                        "[{}] {}",
                        mcp_name,
                        t.description.as_deref().unwrap_or("")
                    ),
                    "inputSchema": t.input_schema.clone().unwrap_or_else(|| json!({
                        "type": "object",
                        "properties": {}
                    })),
                }));
            }
        }
    }

    if let Ok(workflows) = load_workflows(store) {
        for wf in workflows {
            all.push(json!({
                "name": format!("workflow__{}", wf.id),
                "description": format!("[Workflow: {}] {}", wf.name, wf.description),
                "inputSchema": { "type": "object", "properties": {} },
            }));
        }
    }

    Ok(all)
}

#[allow(clippy::too_many_arguments)]
fn call_http_mcp_tool(
    store: &Store,
    mcp_name: &str,
    tool_name: &str,
    arguments: Value,
    url: &str,
    headers: &BTreeMap<String, String>,
    source: &str,
    start: Instant,
    policy_action: ToolPolicyAction,
) -> Result<ToolCallResult> {
    let payload = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "tools/call",
        "params": {
            "name": tool_name,
            "arguments": if arguments.is_null() { json!({}) } else { arguments }
        }
    });
    let body = serde_json::to_string(&payload)?;
    let mut cmd = crate::process_util::hidden_command("curl");
    cmd.args([
        "-sS",
        "--max-time",
        "15",
        "-X",
        "POST",
        "-H",
        "Content-Type: application/json",
        "-H",
        "Accept: application/json, text/event-stream",
    ]);
    for (k, v) in headers {
        cmd.arg("-H").arg(format!("{k}: {v}"));
    }
    cmd.args(["-d", &body, url]);

    let out = cmd.output();
    let duration_ms = start.elapsed().as_millis() as u64;
    let gr = load_guardrails(store)?;
    let redact = |s: String| -> String {
        if gr.redact_secrets {
            redact_sensitive_output(store, &s)
        } else {
            s
        }
    };

    let (ok, content, raw_text, stderr_text, status) = match out {
        Ok(o) if o.status.success() => {
            let text = String::from_utf8_lossy(&o.stdout).to_string();
            let err_s = String::from_utf8_lossy(&o.stderr).to_string();
            let parsed = text
                .lines()
                .filter_map(|l| l.strip_prefix("data:").or(Some(l)))
                .filter_map(|chunk| serde_json::from_str::<Value>(chunk.trim()).ok())
                .find(|v| v.get("result").is_some() || v.get("error").is_some());
            if let Some(val) = parsed {
                if let Some(res) = val.get("result") {
                    let is_err = res.get("isError").and_then(|v| v.as_bool()).unwrap_or(false);
                    let pretty = redact(serde_json::to_string_pretty(res).unwrap_or_default());
                    (!is_err, res.clone(), pretty, redact(err_s), if is_err { "tool-error" } else { "ok" })
                } else {
                    let err = val.get("error").cloned().unwrap_or(Value::Null);
                    let pretty = redact(serde_json::to_string_pretty(&err).unwrap_or_default());
                    (false, err, pretty, redact(err_s), "rpc-error")
                }
            } else {
                let r = redact(text);
                (true, json!({ "raw": r }), r, redact(err_s), "ok")
            }
        }
        Ok(o) => {
            let err = redact(String::from_utf8_lossy(&o.stderr).trim().to_string());
            (false, json!({ "error": err }), err.clone(), err, "http-error")
        }
        Err(e) => {
            let msg = format!("curl failed: {e}");
            (false, json!({ "error": msg }), msg.clone(), msg, "error")
        }
    };

    let _ = append_audit_log(
        store,
        &make_audit_entry(
            source,
            mcp_name,
            tool_name,
            status,
            duration_ms,
            raw_text.chars().take(180).collect::<String>(),
        ),
    );

    Ok(ToolCallResult {
        ok,
        mcp: mcp_name.to_string(),
        tool: tool_name.to_string(),
        duration_ms,
        content,
        raw_text,
        stderr: stderr_text,
        policy_status: match policy_action {
            ToolPolicyAction::Allow => "allowed",
            ToolPolicyAction::Confirm => "confirmed",
            ToolPolicyAction::Deny => "denied",
        }
        .to_string(),
    })
}
