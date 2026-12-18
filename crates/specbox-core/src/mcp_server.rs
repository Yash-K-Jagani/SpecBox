use serde::Serialize;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::io::{self, BufRead, Write};
use std::path::Path;

use crate::environments::{detect_environments, load_environments, EnvDiscoveryReport, SandboxEnv};
use crate::error::Result;
use crate::models::{McpServer, MemoryEntry, RuleEntry, SkillEntry};
use crate::probe::{load_tools_cache, ProbeResult};
use crate::sdks::{load_sdks, SdkEntry};
use crate::security::mask_mcp_secrets;
use crate::store::Store;
use crate::sync::{inspect_agents, AgentStatus};

#[derive(Debug, Serialize)]
pub struct SpecBoxContext {
    pub active_profile: String,
    pub workspaces: Vec<String>,
    pub agents: Vec<AgentStatus>,
    pub mcps: BTreeMap<String, McpServer>,
    pub cached_tools: BTreeMap<String, ProbeResult>,
    pub skills: Vec<SkillEntry>,
    pub rules: Vec<RuleEntry>,
    pub memories: Vec<MemoryEntry>,
    pub sandboxes: Vec<SandboxEnv>,
    pub detected_environments: EnvDiscoveryReport,
    pub sdks: Vec<SdkEntry>,
}

/// Builds a complete machine-readable snapshot of the user's AI stack for agents or scripts.
pub fn build_full_context(
    store: &Store,
    home_dir: &Path,
    project_dir: Option<&Path>,
) -> Result<SpecBoxContext> {
    let cfg = store.load_config()?;
    let bundle = store.resolve_bundle(project_dir)?;
    let agents = inspect_agents(store, home_dir)?;
    let mcps: BTreeMap<String, McpServer> = store
        .load_mcps()?
        .servers
        .into_iter()
        .map(|(k, v)| (k, mask_mcp_secrets(&v)))
        .collect();
    let cached_tools = load_tools_cache(store)?;
    let sandboxes = load_environments(store)?.sandboxes;
    let detected_environments = detect_environments();
    let sdks = load_sdks(store)?.sdks;

    Ok(SpecBoxContext {
        active_profile: bundle.profile_name,
        workspaces: cfg
            .workspaces
            .into_iter()
            .map(|p| p.display().to_string())
            .collect(),
        agents,
        mcps,
        cached_tools,
        skills: bundle.skills,
        rules: bundle.rules,
        memories: bundle.memories,
        sandboxes,
        detected_environments,
        sdks,
    })
}

/// Runs SpecBox as a stdio JSON-RPC 2.0 MCP server so AI agents can introspect
/// available tools, agents, skills, MCPs, memories, and dev environments.
pub fn serve_mcp_stdio(store: &Store, home_dir: &Path) -> Result<()> {
    let stdin = io::stdin();
    let mut stdout = io::stdout();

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

        // Notifications have no `id` and expect no response.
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
                    "serverInfo": { "name": "specbox", "version": "0.1.0" }
                }
            }),
            "tools/list" => json!({
                "jsonrpc": "2.0",
                "id": id,
                "result": { "tools": tool_definitions() }
            }),
            "tools/call" => {
                let params = req.get("params").cloned().unwrap_or(Value::Null);
                let tool_name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
                let args = params.get("arguments").cloned().unwrap_or(Value::Null);
                match handle_tool_call(store, home_dir, tool_name, &args) {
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

pub(crate) fn tool_definitions() -> Value {
    json!([
        {
            "name": "specbox_overview",
            "description": "Get SpecBox active profile, workspaces, and counts of MCPs, skills, rules, memories, and sandboxes.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "specbox_list_agents",
            "description": "List all configured and detected AI agents (Antigravity, Claude Code, Cursor, OpenCode, Codex, Windsurf, Gemini CLI, VS Code, Cline, custom).",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "specbox_list_mcps",
            "description": "List all MCP servers configured in SpecBox, their transport, enabled state, and target agents.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "specbox_list_tools",
            "description": "List all discovered tools (from tools/list cache) across the user's MCP servers.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "specbox_list_skills",
            "description": "List all SpecBox skills (SKILL.md), optionally filtering by name.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "name": { "type": "string", "description": "Optional skill name to fetch full SKILL.md content" }
                }
            }
        },
        {
            "name": "specbox_list_rules",
            "description": "List all shared AI rules and instructions managed by SpecBox.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "specbox_list_memory",
            "description": "Search or list persistent AI memory entries stored in SpecBox.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "query": { "type": "string", "description": "Optional keyword filter" }
                }
            }
        },
        {
            "name": "specbox_list_environments",
            "description": "List managed sandboxes (Docker, WSL, Worktree, Local) and detected development runtimes.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "specbox_list_sdks",
            "description": "List AI and MCP SDKs configured or detected in SpecBox.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "specbox_list_languages",
            "description": "List supported programming languages, detected local language runtimes/compilers, and configured AI/MCP SDKs per language.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "language": { "type": "string", "description": "Optional language filter (e.g. python, rust, go, java, csharp, cpp, ruby, php, swift, kotlin, dart, elixir)" }
                }
            }
        }
    ])
}

pub(crate) fn handle_builtin_tool_call(
    store: &Store,
    home_dir: &Path,
    name: &str,
    args: &Value,
) -> Result<Value> {
    handle_tool_call(store, home_dir, name, args)
}

fn handle_tool_call(store: &Store, home_dir: &Path, name: &str, args: &Value) -> Result<Value> {
    match name {
        "specbox_overview" => {
            let cfg = store.load_config()?;
            let bundle = store.resolve_bundle(None)?;
            let envs = load_environments(store)?;
            Ok(json!({
                "active_profile": bundle.profile_name,
                "workspaces": cfg.workspaces,
                "mcp_count": bundle.mcps.len(),
                "skill_count": bundle.skills.len(),
                "rule_count": bundle.rules.len(),
                "memory_count": bundle.memories.len(),
                "sandbox_count": envs.sandboxes.len(),
            }))
        }
        "specbox_list_agents" => Ok(serde_json::to_value(inspect_agents(store, home_dir)?)?),
        "specbox_list_mcps" => {
            let masked: BTreeMap<String, McpServer> = store
                .load_mcps()?
                .servers
                .into_iter()
                .map(|(k, v)| (k, mask_mcp_secrets(&v)))
                .collect();
            Ok(serde_json::to_value(masked)?)
        }
        "specbox_list_tools" => {
            let cfg = store.load_config()?;
            let mut cache = load_tools_cache(store)?;
            for (mcp_name, probe) in cache.iter_mut() {
                probe.tools.retain(|t| {
                    !cfg.disabled_tools.contains(&format!("{mcp_name}:{}", t.name))
                });
            }
            Ok(serde_json::to_value(cache)?)
        }
        "specbox_list_skills" => {
            if let Some(skill_name) = args.get("name").and_then(|v| v.as_str()) {
                let content = store.read_skill_content(skill_name)?;
                Ok(json!({ "name": skill_name, "content": content }))
            } else {
                Ok(serde_json::to_value(store.list_skills()?)?)
            }
        }
        "specbox_list_rules" => Ok(serde_json::to_value(store.list_rules()?)?),
        "specbox_list_memory" => {
            let q = args
                .get("query")
                .and_then(|v| v.as_str())
                .map(|s| s.to_ascii_lowercase());
            let entries: Vec<_> = store
                .load_memories()?
                .entries
                .into_iter()
                .filter(|m| {
                    q.as_ref().map_or(true, |needle| {
                        m.title.to_ascii_lowercase().contains(needle)
                            || m.content.to_ascii_lowercase().contains(needle)
                            || m.tags.iter().any(|t| t.to_ascii_lowercase().contains(needle))
                    })
                })
                .collect();
            Ok(serde_json::to_value(entries)?)
        }
        "specbox_list_environments" => Ok(json!({
            "sandboxes": load_environments(store)?.sandboxes,
            "detected": detect_environments(),
        })),
        "specbox_list_sdks" => Ok(serde_json::to_value(load_sdks(store)?.sdks)?),
        "specbox_list_languages" => {
            let filter = args
                .get("language")
                .and_then(|v| v.as_str())
                .map(crate::sdks::SdkLanguage::from_str_lossy);
            let sdks = load_sdks(store)?.sdks;
            let filtered_sdks: Vec<_> = sdks
                .into_iter()
                .filter(|s| filter.map_or(true, |lang| s.language == lang))
                .collect();
            let detected = detect_environments();
            let available_runtimes: Vec<_> = detected
                .runtimes
                .into_iter()
                .filter(|r| r.available)
                .collect();
            Ok(json!({
                "supported_languages": [
                    "type-script", "java-script", "python", "rust", "go",
                    "java", "c-sharp", "cpp", "ruby", "php", "swift",
                    "kotlin", "dart", "elixir", "other"
                ],
                "available_runtimes": available_runtimes,
                "sdks": filtered_sdks,
            }))
        }
        other => Err(crate::error::SpecBoxError::NotFound(format!(
            "unknown tool '{other}'"
        ))),
    }
}
