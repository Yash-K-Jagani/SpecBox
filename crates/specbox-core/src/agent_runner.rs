use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::process::Command;
use std::time::Instant;

use crate::error::Result;
use crate::probe::load_tools_cache;
use crate::proxy::call_mcp_tool;
use crate::secrets::get_secret;
use crate::store::Store;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AgentRunRequest {
    /// `ollama`, `openai`, `anthropic`, `gemini`, or `custom`
    pub provider: String,
    pub model: String,
    pub endpoint: Option<String>,
    pub api_key_secret: Option<String>,
    pub prompt: String,
    #[serde(default = "default_true")]
    pub include_profile_context: bool,
    #[serde(default = "default_turns")]
    pub max_turns: usize,
}

fn default_true() -> bool {
    true
}
fn default_turns() -> usize {
    4
}

#[derive(Debug, Clone, Serialize)]
pub struct AgentRunResult {
    pub ok: bool,
    pub provider: String,
    pub model: String,
    pub response: String,
    pub tool_calls_made: Vec<String>,
    pub duration_ms: u64,
}

fn curl_post_json(url: &str, headers: &[(&str, String)], body: &Value) -> std::result::Result<Value, String> {
    let payload = serde_json::to_string(body).map_err(|e| e.to_string())?;
    let mut cmd = Command::new("curl");
    cmd.args(["-sS", "--max-time", "45", "-X", "POST", "-H", "Content-Type: application/json"]);
    for (k, v) in headers {
        cmd.arg("-H").arg(format!("{k}: {v}"));
    }
    cmd.args(["-d", &payload, url]);
    let out = cmd.output().map_err(|e| format!("curl failed: {e}"))?;
    let raw = String::from_utf8_lossy(&out.stdout).to_string();
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(if err.is_empty() { raw } else { err });
    }
    serde_json::from_str(&raw).map_err(|e| format!("Invalid JSON response ({e}): {raw}"))
}

fn build_system_prompt(store: &Store, include_context: bool) -> String {
    if !include_context {
        return "You are a helpful AI assistant inside SpecBox.".to_string();
    }
    let mut parts = vec!["You are an AI assistant running inside SpecBox.".to_string()];
    if let Ok(bundle) = store.resolve_bundle(None) {
        if !bundle.rules.is_empty() {
            parts.push("## Active Rules".to_string());
            for r in bundle.rules.iter().take(6) {
                parts.push(format!("### {}\n{}", r.name, r.content));
            }
        }
        if !bundle.skills.is_empty() {
            let names: Vec<String> = bundle.skills.iter().map(|s| s.name.clone()).collect();
            parts.push(format!("## Available Skills\n{}", names.join(", ")));
        }
    }
    parts.join("\n\n")
}

fn openai_tool_defs(store: &Store) -> Vec<Value> {
    let mut tools = Vec::new();
    let Ok(cfg) = store.load_config() else {
        return tools;
    };
    let Ok(bundle) = store.resolve_bundle(None) else {
        return tools;
    };
    let Ok(cache) = load_tools_cache(store) else {
        return tools;
    };
    for mcp in bundle.mcps.keys() {
        if let Some(probe) = cache.get(mcp) {
            for t in &probe.tools {
                if cfg.disabled_tools.contains(&format!("{mcp}:{}", t.name)) {
                    continue;
                }
                tools.push(json!({
                    "type": "function",
                    "function": {
                        "name": format!("{mcp}__{}", t.name),
                        "description": t.description.clone().unwrap_or_default(),
                        "parameters": t.input_schema.clone().unwrap_or_else(|| json!({"type":"object","properties":{}}))
                    }
                }));
            }
        }
    }
    tools
}

/// Runs a live prompt against Ollama, OpenAI, Anthropic, or Gemini with active SpecBox rules
/// and multi-turn MCP tool execution.
pub fn run_agent_prompt(store: &Store, req: &AgentRunRequest) -> Result<AgentRunResult> {
    let start = Instant::now();
    let system_prompt = build_system_prompt(store, req.include_profile_context);
    let api_key = req
        .api_key_secret
        .as_deref()
        .filter(|s| !s.is_empty())
        .and_then(|k| get_secret(k).ok().or_else(|| std::env::var(k).ok()));

    let mut tool_calls_made = Vec::new();
    let provider_lc = req.provider.trim().to_ascii_lowercase();

    if provider_lc == "anthropic" {
        let Some(key) = api_key else {
            return Ok(AgentRunResult {
                ok: false,
                provider: req.provider.clone(),
                model: req.model.clone(),
                response: "Missing Anthropic API key (select a Secret key or env var name).".into(),
                tool_calls_made,
                duration_ms: start.elapsed().as_millis() as u64,
            });
        };
        let url = req
            .endpoint
            .as_deref()
            .filter(|s| !s.is_empty())
            .unwrap_or("https://api.anthropic.com/v1/messages");
        let body = json!({
            "model": req.model,
            "max_tokens": 1024,
            "system": system_prompt,
            "messages": [{"role": "user", "content": req.prompt}]
        });
        return match curl_post_json(
            url,
            &[("x-api-key", key), ("anthropic-version", "2023-06-01".into())],
            &body,
        ) {
            Ok(val) => {
                let text = val["content"]
                    .as_array()
                    .and_then(|arr| arr.iter().find_map(|c| c.get("text").and_then(|t| t.as_str())))
                    .map(str::to_string)
                    .unwrap_or_else(|| serde_json::to_string_pretty(&val).unwrap_or_default());
                Ok(AgentRunResult {
                    ok: val.get("error").is_none(),
                    provider: req.provider.clone(),
                    model: req.model.clone(),
                    response: text,
                    tool_calls_made,
                    duration_ms: start.elapsed().as_millis() as u64,
                })
            }
            Err(e) => Ok(AgentRunResult {
                ok: false,
                provider: req.provider.clone(),
                model: req.model.clone(),
                response: e,
                tool_calls_made,
                duration_ms: start.elapsed().as_millis() as u64,
            }),
        };
    }

    if provider_lc == "gemini" {
        let Some(key) = api_key else {
            return Ok(AgentRunResult {
                ok: false,
                provider: req.provider.clone(),
                model: req.model.clone(),
                response: "Missing Gemini API key (select a Secret key or env var name).".into(),
                tool_calls_made,
                duration_ms: start.elapsed().as_millis() as u64,
            });
        };
        let url = format!(
            "https://generativelanguage.googleapis.com/v1beta/models/{}:generateContent?key={}",
            req.model, key
        );
        let body = json!({
            "systemInstruction": { "parts": [{ "text": system_prompt }] },
            "contents": [{ "parts": [{ "text": req.prompt }] }]
        });
        return match curl_post_json(&url, &[], &body) {
            Ok(val) => {
                let text = val["candidates"][0]["content"]["parts"][0]["text"]
                    .as_str()
                    .map(str::to_string)
                    .unwrap_or_else(|| serde_json::to_string_pretty(&val).unwrap_or_default());
                Ok(AgentRunResult {
                    ok: val.get("error").is_none(),
                    provider: req.provider.clone(),
                    model: req.model.clone(),
                    response: text,
                    tool_calls_made,
                    duration_ms: start.elapsed().as_millis() as u64,
                })
            }
            Err(e) => Ok(AgentRunResult {
                ok: false,
                provider: req.provider.clone(),
                model: req.model.clone(),
                response: e,
                tool_calls_made,
                duration_ms: start.elapsed().as_millis() as u64,
            }),
        };
    }

    // Ollama, OpenAI, or OpenAI-compatible custom endpoint (supports multi-turn tool calling!)
    let url = req.endpoint.as_deref().filter(|s| !s.is_empty()).unwrap_or(
        if provider_lc == "ollama" {
            "http://127.0.0.1:11434/v1/chat/completions"
        } else {
            "https://api.openai.com/v1/chat/completions"
        },
    );
    let mut headers = Vec::new();
    if let Some(k) = api_key {
        headers.push(("Authorization", format!("Bearer {k}")));
    }
    let tools = openai_tool_defs(store);
    let mut messages = vec![
        json!({"role": "system", "content": system_prompt}),
        json!({"role": "user", "content": req.prompt}),
    ];

    let max_turns = req.max_turns.clamp(1, 6);
    for _ in 0..max_turns {
        let mut body = json!({
            "model": req.model,
            "messages": messages,
        });
        if !tools.is_empty() {
            body["tools"] = json!(tools);
        }
        let val = match curl_post_json(url, &headers, &body) {
            Ok(v) => v,
            Err(e) => {
                return Ok(AgentRunResult {
                    ok: false,
                    provider: req.provider.clone(),
                    model: req.model.clone(),
                    response: e,
                    tool_calls_made,
                    duration_ms: start.elapsed().as_millis() as u64,
                });
            }
        };

        if let Some(err) = val.get("error") {
            return Ok(AgentRunResult {
                ok: false,
                provider: req.provider.clone(),
                model: req.model.clone(),
                response: serde_json::to_string_pretty(err).unwrap_or_default(),
                tool_calls_made,
                duration_ms: start.elapsed().as_millis() as u64,
            });
        }

        let msg = &val["choices"][0]["message"];
        if let Some(calls) = msg.get("tool_calls").and_then(|v| v.as_array()).filter(|a| !a.is_empty()) {
            messages.push(msg.clone());
            for tc in calls {
                let tc_id = tc.get("id").and_then(|v| v.as_str()).unwrap_or("call_1");
                let fname = tc["function"]["name"].as_str().unwrap_or("");
                let args_str = tc["function"]["arguments"].as_str().unwrap_or("{}");
                let parsed_args: Value = serde_json::from_str(args_str).unwrap_or_else(|_| json!({}));
                tool_calls_made.push(fname.to_string());
                let output = if let Some((mcp, tool)) = fname.split_once("__") {
                    call_mcp_tool(store, mcp, tool, parsed_args, "agent-runner")
                        .map(|r| r.raw_text)
                        .unwrap_or_else(|e| e.to_string())
                } else {
                    format!("Unknown tool '{fname}'")
                };
                messages.push(json!({
                    "role": "tool",
                    "tool_call_id": tc_id,
                    "content": output
                }));
            }
            continue;
        }

        let text = msg
            .get("content")
            .and_then(|v| v.as_str())
            .map(str::to_string)
            .unwrap_or_else(|| serde_json::to_string_pretty(&val).unwrap_or_default());
        return Ok(AgentRunResult {
            ok: true,
            provider: req.provider.clone(),
            model: req.model.clone(),
            response: text,
            tool_calls_made,
            duration_ms: start.elapsed().as_millis() as u64,
        });
    }

    Ok(AgentRunResult {
        ok: true,
        provider: req.provider.clone(),
        model: req.model.clone(),
        response: "Reached max tool-calling turns.".to_string(),
        tool_calls_made,
        duration_ms: start.elapsed().as_millis() as u64,
    })
}

#[derive(Debug, Clone, Serialize)]
pub struct ArenaResult {
    pub a: AgentRunResult,
    pub b: AgentRunResult,
}

/// Runs two model/provider requests concurrently on the same SpecBox context for side-by-side comparison.
pub fn run_agent_arena(
    store: &Store,
    req_a: &AgentRunRequest,
    req_b: &AgentRunRequest,
) -> Result<ArenaResult> {
    let (res_a, res_b) = std::thread::scope(|s| {
        let ha = s.spawn(|| run_agent_prompt(store, req_a));
        let hb = s.spawn(|| run_agent_prompt(store, req_b));
        (ha.join().unwrap(), hb.join().unwrap())
    });
    Ok(ArenaResult {
        a: res_a?,
        b: res_b?,
    })
}
