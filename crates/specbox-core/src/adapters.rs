use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{Result, SpecBoxError};
use crate::models::{CustomTarget, GlobalConfig, McpConfigFormat, McpServer, TargetId};

pub const BLOCK_START: &str = "<!-- specbox:start -->";
pub const BLOCK_END: &str = "<!-- specbox:end -->";

/// Resolved filesystem paths and format for a target client (built-in or custom).
#[derive(Debug, Clone)]
pub struct TargetSpec {
    pub slug: String,
    pub display_name: String,
    pub mcp_config_path: PathBuf,
    pub mcp_format: McpConfigFormat,
    pub skills_dir: Option<PathBuf>,
    pub instructions_file: Option<PathBuf>,
}

impl TargetSpec {
    /// Resolves paths for a built-in `TargetId` using `home_dir` and `GlobalConfig` overrides.
    pub fn resolve(id: TargetId, home_dir: &Path, cfg: &GlobalConfig) -> Result<Self> {
        let mut spec = default_spec(id, home_dir)?;
        if let Some(ov) = cfg.target_overrides.get(&id) {
            if let Some(p) = &ov.mcp_config {
                spec.mcp_config_path = p.clone();
            }
            if let Some(p) = &ov.skills_dir {
                spec.skills_dir = Some(p.clone());
            }
            if let Some(p) = &ov.instructions_file {
                spec.instructions_file = Some(p.clone());
            }
        }
        Ok(spec)
    }

    pub fn from_custom(custom: &CustomTarget) -> Self {
        Self {
            slug: custom.id.clone(),
            display_name: custom.display_name.clone(),
            mcp_config_path: custom.mcp_config_path.clone(),
            mcp_format: custom.mcp_format,
            skills_dir: custom.skills_dir.clone(),
            instructions_file: custom.instructions_file.clone(),
        }
    }

    pub fn resolve_default(id: TargetId, cfg: &GlobalConfig) -> Result<Self> {
        let home = directories::BaseDirs::new()
            .map(|d| d.home_dir().to_path_buf())
            .ok_or(SpecBoxError::NoHomeDir)?;
        Self::resolve(id, &home, cfg)
    }

    /// Returns true if the target appears to be installed/present on this machine.
    pub fn is_detected(&self) -> bool {
        if self.mcp_config_path.exists() {
            return true;
        }
        if let Some(parent) = self.mcp_config_path.parent() {
            if parent.exists() && parent != home_fallback(parent) {
                return true;
            }
        }
        self.skills_dir.as_ref().map_or(false, |d| d.exists())
    }
}

fn home_fallback(p: &Path) -> &Path {
    // Avoid treating `~/` itself (e.g. for `~/.claude.json`) as "detected" just because `~` exists.
    directories::BaseDirs::new()
        .map(|d| d.home_dir() == p)
        .unwrap_or(false)
        .then_some(p)
        .unwrap_or_else(|| Path::new(""))
}

fn default_spec(id: TargetId, home: &Path) -> Result<TargetSpec> {
    let slug = id.as_str().to_string();
    let display_name = id.display_name().to_string();
    let spec = match id {
        TargetId::Antigravity => TargetSpec {
            slug,
            display_name,
            mcp_config_path: home.join(".gemini").join("antigravity").join("mcp_config.json"),
            mcp_format: McpConfigFormat::StandardJson,
            skills_dir: Some(home.join(".gemini").join("antigravity").join("skills")),
            instructions_file: Some(home.join(".gemini").join("GEMINI.md")),
        },
        TargetId::ClaudeCode => TargetSpec {
            slug,
            display_name,
            mcp_config_path: home.join(".claude.json"),
            mcp_format: McpConfigFormat::StandardJson,
            skills_dir: Some(home.join(".claude").join("skills")),
            instructions_file: Some(home.join(".claude").join("CLAUDE.md")),
        },
        TargetId::ClaudeDesktop => {
            let config_dir = claude_desktop_dir(home);
            TargetSpec {
                slug,
                display_name,
                mcp_config_path: config_dir.join("claude_desktop_config.json"),
                mcp_format: McpConfigFormat::StandardJson,
                skills_dir: None,
                instructions_file: None,
            }
        }
        TargetId::Cursor => TargetSpec {
            slug,
            display_name,
            mcp_config_path: home.join(".cursor").join("mcp.json"),
            mcp_format: McpConfigFormat::StandardJson,
            skills_dir: Some(home.join(".cursor").join("skills")),
            instructions_file: Some(home.join(".cursor").join("rules").join("specbox.mdc")),
        },
        TargetId::OpenCode => TargetSpec {
            slug,
            display_name,
            mcp_config_path: home.join(".config").join("opencode").join("opencode.json"),
            mcp_format: McpConfigFormat::OpenCodeJson,
            skills_dir: Some(home.join(".config").join("opencode").join("skills")),
            instructions_file: Some(home.join(".config").join("opencode").join("AGENTS.md")),
        },
        TargetId::Codex => TargetSpec {
            slug,
            display_name,
            mcp_config_path: home.join(".codex").join("config.toml"),
            mcp_format: McpConfigFormat::CodexToml,
            skills_dir: Some(home.join(".codex").join("skills")),
            instructions_file: Some(home.join(".codex").join("AGENTS.md")),
        },
        TargetId::Windsurf => TargetSpec {
            slug,
            display_name,
            mcp_config_path: home.join(".codeium").join("windsurf").join("mcp_config.json"),
            mcp_format: McpConfigFormat::StandardJson,
            skills_dir: Some(home.join(".codeium").join("windsurf").join("skills")),
            instructions_file: Some(
                home.join(".codeium")
                    .join("windsurf")
                    .join("memories")
                    .join("global_rules.md"),
            ),
        },
        TargetId::GeminiCli => TargetSpec {
            slug,
            display_name,
            mcp_config_path: home.join(".gemini").join("settings.json"),
            mcp_format: McpConfigFormat::StandardJson,
            skills_dir: Some(home.join(".gemini").join("skills")),
            instructions_file: Some(home.join(".gemini").join("GEMINI.md")),
        },
        TargetId::VsCode => TargetSpec {
            slug,
            display_name,
            mcp_config_path: vscode_user_dir(home).join("mcp.json"),
            mcp_format: McpConfigFormat::VsCodeJson,
            skills_dir: None,
            instructions_file: None,
        },
        TargetId::Cline => TargetSpec {
            slug,
            display_name,
            mcp_config_path: vscode_user_dir(home)
                .join("globalStorage")
                .join("saoudrizwan.claude-dev")
                .join("settings")
                .join("cline_mcp_settings.json"),
            mcp_format: McpConfigFormat::StandardJson,
            skills_dir: None,
            instructions_file: None,
        },
    };
    Ok(spec)
}

fn is_real_home(home: &Path) -> bool {
    directories::BaseDirs::new()
        .map(|d| d.home_dir() == home)
        .unwrap_or(false)
}

fn vscode_user_dir(home: &Path) -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if is_real_home(home) {
            if let Ok(appdata) = std::env::var("APPDATA") {
                return PathBuf::from(appdata).join("Code").join("User");
            }
        }
        home.join("AppData").join("Roaming").join("Code").join("User")
    }
    #[cfg(target_os = "macos")]
    {
        home.join("Library").join("Application Support").join("Code").join("User")
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        home.join(".config").join("Code").join("User")
    }
}

fn claude_desktop_dir(home: &Path) -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        if is_real_home(home) {
            if let Ok(appdata) = std::env::var("APPDATA") {
                return PathBuf::from(appdata).join("Claude");
            }
        }
        home.join("AppData").join("Roaming").join("Claude")
    }
    #[cfg(target_os = "macos")]
    {
        home.join("Library").join("Application Support").join("Claude")
    }
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    {
        home.join(".config").join("Claude")
    }
}

/// Reads MCP servers currently configured in `spec.mcp_config_path`.
pub fn read_target_mcps(spec: &TargetSpec) -> Result<BTreeMap<String, McpServer>> {
    if !spec.mcp_config_path.exists() {
        return Ok(BTreeMap::new());
    }
    let raw = fs::read_to_string(&spec.mcp_config_path)?;
    if raw.trim().is_empty() {
        return Ok(BTreeMap::new());
    }

    match spec.mcp_format {
        McpConfigFormat::StandardJson => {
            let root: Value = serde_json::from_str(&raw)?;
            let mut out = BTreeMap::new();
            if let Some(servers) = root.get("mcpServers").and_then(|v| v.as_object()) {
                for (name, val) in servers {
                    if let Some(srv) = parse_standard_json_mcp(val) {
                        out.insert(name.clone(), srv);
                    }
                }
            }
            Ok(out)
        }
        McpConfigFormat::OpenCodeJson => {
            let root: Value = serde_json::from_str(&raw)?;
            let mut out = BTreeMap::new();
            if let Some(servers) = root.get("mcp").and_then(|v| v.as_object()) {
                for (name, val) in servers {
                    if let Some(srv) = parse_opencode_json_mcp(val) {
                        out.insert(name.clone(), srv);
                    }
                }
            }
            Ok(out)
        }
        McpConfigFormat::CodexToml => {
            let root: toml::Value = toml::from_str(&raw)?;
            let mut out = BTreeMap::new();
            if let Some(servers) = root.get("mcp_servers").and_then(|v| v.as_table()) {
                for (name, val) in servers {
                    if let Some(srv) = parse_codex_toml_mcp(val) {
                        out.insert(name.clone(), srv);
                    }
                }
            }
            Ok(out)
        }
        McpConfigFormat::VsCodeJson => {
            let root: Value = serde_json::from_str(&raw)?;
            let mut out = BTreeMap::new();
            if let Some(servers) = root.get("servers").and_then(|v| v.as_object()) {
                for (name, val) in servers {
                    if let Some(srv) = parse_standard_json_mcp(val) {
                        out.insert(name.clone(), srv);
                    }
                }
            }
            Ok(out)
        }
    }
}

/// Computes `(before, after, changed)` for `spec.mcp_config_path` without writing to disk.
pub fn preview_target_mcps(
    spec: &TargetSpec,
    desired: &BTreeMap<String, McpServer>,
    previously_managed: &[String],
) -> Result<(String, String, bool)> {
    let existing_raw = if spec.mcp_config_path.exists() {
        fs::read_to_string(&spec.mcp_config_path)?
    } else {
        String::new()
    };

    let updated_raw = match spec.mcp_format {
        McpConfigFormat::StandardJson => {
            merge_json_mcps(&existing_raw, "mcpServers", desired, previously_managed, to_standard_json_mcp)?
        }
        McpConfigFormat::OpenCodeJson => {
            merge_json_mcps(&existing_raw, "mcp", desired, previously_managed, to_opencode_json_mcp)?
        }
        McpConfigFormat::CodexToml => {
            merge_codex_toml_mcps(&existing_raw, desired, previously_managed)?
        }
        McpConfigFormat::VsCodeJson => {
            merge_json_mcps(&existing_raw, "servers", desired, previously_managed, to_vscode_json_mcp)?
        }
    };

    let changed = updated_raw != existing_raw;
    Ok((existing_raw, updated_raw, changed))
}

/// Writes precomputed `after` content to `path` if `changed` is true and `!dry_run`.
pub fn write_if_changed(path: &Path, after: &str, changed: bool, dry_run: bool) -> Result<bool> {
    if !changed {
        return Ok(false);
    }
    if !dry_run {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, after)?;
    }
    Ok(true)
}

/// Merges `desired` MCPs into `spec.mcp_config_path`, removing any `previously_managed` keys
/// that are no longer in `desired`, while preserving all unmanaged user entries.
pub fn write_target_mcps(
    spec: &TargetSpec,
    desired: &BTreeMap<String, McpServer>,
    previously_managed: &[String],
    dry_run: bool,
) -> Result<bool> {
    let (_before, updated_raw, changed) = preview_target_mcps(spec, desired, previously_managed)?;
    if !changed {
        return Ok(false);
    }

    if !dry_run {
        if let Some(parent) = spec.mcp_config_path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&spec.mcp_config_path, updated_raw)?;
    }
    Ok(true)
}

/// Computes `(before, after, changed)` for a managed markdown block without writing to disk.
pub fn preview_managed_markdown_block(path: &Path, block_body: &str) -> Result<(String, String, bool)> {
    let existing = if path.exists() {
        fs::read_to_string(path)?
    } else {
        String::new()
    };

    let new_block = if block_body.trim().is_empty() {
        String::new()
    } else {
        format!("{BLOCK_START}\n{}\n{BLOCK_END}", block_body.trim())
    };

    let updated = replace_or_append_block(&existing, &new_block);
    let changed = updated != existing;
    Ok((existing, updated, changed))
}

/// Updates the managed `<!-- specbox:start --> ... <!-- specbox:end -->` block in `path`.
pub fn write_managed_markdown_block(path: &Path, block_body: &str, dry_run: bool) -> Result<bool> {
    let (_before, updated, changed) = preview_managed_markdown_block(path, block_body)?;
    if !changed {
        return Ok(false);
    }

    if !dry_run {
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(path, updated)?;
    }
    Ok(true)
}

fn replace_or_append_block(existing: &str, new_block: &str) -> String {
    if let (Some(start), Some(end)) = (existing.find(BLOCK_START), existing.find(BLOCK_END)) {
        if start < end {
            let after_end = end + BLOCK_END.len();
            let before = existing[..start].trim_end();
            let after = existing[after_end..].trim_start();
            let mut parts = Vec::new();
            if !before.is_empty() {
                parts.push(before.to_string());
            }
            if !new_block.is_empty() {
                parts.push(new_block.to_string());
            }
            if !after.is_empty() {
                parts.push(after.to_string());
            }
            let joined = parts.join("\n\n");
            return if joined.is_empty() {
                String::new()
            } else {
                format!("{joined}\n")
            };
        }
    }

    if new_block.is_empty() {
        return existing.to_string();
    }
    if existing.trim().is_empty() {
        format!("{new_block}\n")
    } else {
        format!("{}\n\n{new_block}\n", existing.trim_end())
    }
}

fn merge_json_mcps<F>(
    existing_raw: &str,
    top_key: &str,
    desired: &BTreeMap<String, McpServer>,
    previously_managed: &[String],
    convert: F,
) -> Result<String>
where
    F: Fn(&McpServer) -> Value,
{
    let mut root: Map<String, Value> = if existing_raw.trim().is_empty() {
        Map::new()
    } else {
        serde_json::from_str(existing_raw)?
    };

    let mut servers = root
        .get(top_key)
        .and_then(|v| v.as_object())
        .cloned()
        .unwrap_or_default();

    for old in previously_managed {
        if !desired.contains_key(old) {
            servers.remove(old);
        }
    }
    for (name, srv) in desired {
        servers.insert(name.clone(), convert(srv));
    }

    root.insert(top_key.to_string(), Value::Object(servers));
    let mut formatted = serde_json::to_string_pretty(&Value::Object(root))?;
    formatted.push('\n');
    Ok(formatted)
}

fn merge_codex_toml_mcps(
    existing_raw: &str,
    desired: &BTreeMap<String, McpServer>,
    previously_managed: &[String],
) -> Result<String> {
    let mut root: toml::map::Map<String, toml::Value> = if existing_raw.trim().is_empty() {
        toml::map::Map::new()
    } else {
        toml::from_str(existing_raw)?
    };

    let mut servers = root
        .get("mcp_servers")
        .and_then(|v| v.as_table())
        .cloned()
        .unwrap_or_default();

    for old in previously_managed {
        if !desired.contains_key(old) {
            servers.remove(old);
        }
    }
    for (name, srv) in desired {
        servers.insert(name.clone(), to_codex_toml_mcp(srv));
    }

    root.insert("mcp_servers".to_string(), toml::Value::Table(servers));
    Ok(toml::to_string_pretty(&toml::Value::Table(root))?)
}

fn to_standard_json_mcp(srv: &McpServer) -> Value {
    let mut obj = Map::new();
    if let Some(url) = &srv.url {
        obj.insert("url".into(), Value::String(url.clone()));
        if !srv.headers.is_empty() {
            obj.insert("headers".into(), string_map_to_json(&srv.headers));
        }
    } else if let Some(cmd) = &srv.command {
        obj.insert("command".into(), Value::String(cmd.clone()));
        obj.insert(
            "args".into(),
            Value::Array(srv.args.iter().cloned().map(Value::String).collect()),
        );
        if !srv.env.is_empty() {
            obj.insert("env".into(), string_map_to_json(&srv.env));
        }
    }
    Value::Object(obj)
}

fn to_vscode_json_mcp(srv: &McpServer) -> Value {
    let mut obj = match to_standard_json_mcp(srv) {
        Value::Object(m) => m,
        _ => Map::new(),
    };
    obj.insert(
        "type".into(),
        Value::String(if srv.url.is_some() { "http" } else { "stdio" }.into()),
    );
    Value::Object(obj)
}

fn to_opencode_json_mcp(srv: &McpServer) -> Value {
    let mut obj = Map::new();
    obj.insert("enabled".into(), Value::Bool(true));
    if let Some(url) = &srv.url {
        obj.insert("type".into(), Value::String("remote".into()));
        obj.insert("url".into(), Value::String(url.clone()));
        if !srv.headers.is_empty() {
            obj.insert("headers".into(), string_map_to_json(&srv.headers));
        }
    } else if let Some(cmd) = &srv.command {
        obj.insert("type".into(), Value::String("local".into()));
        let mut command_arr = vec![Value::String(cmd.clone())];
        command_arr.extend(srv.args.iter().cloned().map(Value::String));
        obj.insert("command".into(), Value::Array(command_arr));
        if !srv.env.is_empty() {
            obj.insert("environment".into(), string_map_to_json(&srv.env));
        }
    }
    Value::Object(obj)
}

fn to_codex_toml_mcp(srv: &McpServer) -> toml::Value {
    let mut tbl = toml::map::Map::new();
    if let Some(url) = &srv.url {
        tbl.insert("url".into(), toml::Value::String(url.clone()));
    } else if let Some(cmd) = &srv.command {
        tbl.insert("command".into(), toml::Value::String(cmd.clone()));
        if !srv.args.is_empty() {
            tbl.insert(
                "args".into(),
                toml::Value::Array(srv.args.iter().cloned().map(toml::Value::String).collect()),
            );
        }
        if !srv.env.is_empty() {
            let mut env_tbl = toml::map::Map::new();
            for (k, v) in &srv.env {
                env_tbl.insert(k.clone(), toml::Value::String(v.clone()));
            }
            tbl.insert("env".into(), toml::Value::Table(env_tbl));
        }
    }
    toml::Value::Table(tbl)
}

fn parse_standard_json_mcp(val: &Value) -> Option<McpServer> {
    let obj = val.as_object()?;
    let url = obj.get("url").and_then(|v| v.as_str()).map(str::to_string);
    let command = obj.get("command").and_then(|v| v.as_str()).map(str::to_string);
    if url.is_none() && command.is_none() {
        return None;
    }
    let args = obj
        .get("args")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let env = json_to_string_map(obj.get("env"));
    let headers = json_to_string_map(obj.get("headers"));
    Some(McpServer {
        enabled: true,
        description: None,
        command,
        args,
        env,
        url,
        headers,
        targets: None,
    })
}

fn parse_opencode_json_mcp(val: &Value) -> Option<McpServer> {
    let obj = val.as_object()?;
    let enabled = obj.get("enabled").and_then(|v| v.as_bool()).unwrap_or(true);
    let url = obj.get("url").and_then(|v| v.as_str()).map(str::to_string);
    let mut command = None;
    let mut args = Vec::new();
    if let Some(arr) = obj.get("command").and_then(|v| v.as_array()) {
        let mut strs = arr.iter().filter_map(|v| v.as_str().map(str::to_string));
        command = strs.next();
        args = strs.collect();
    }
    if url.is_none() && command.is_none() {
        return None;
    }
    let env = json_to_string_map(obj.get("environment"));
    let headers = json_to_string_map(obj.get("headers"));
    Some(McpServer {
        enabled,
        description: None,
        command,
        args,
        env,
        url,
        headers,
        targets: None,
    })
}

fn parse_codex_toml_mcp(val: &toml::Value) -> Option<McpServer> {
    let tbl = val.as_table()?;
    let url = tbl.get("url").and_then(|v| v.as_str()).map(str::to_string);
    let command = tbl.get("command").and_then(|v| v.as_str()).map(str::to_string);
    if url.is_none() && command.is_none() {
        return None;
    }
    let args = tbl
        .get("args")
        .and_then(|v| v.as_array())
        .map(|arr| {
            arr.iter()
                .filter_map(|v| v.as_str().map(str::to_string))
                .collect()
        })
        .unwrap_or_default();
    let mut env = BTreeMap::new();
    if let Some(env_tbl) = tbl.get("env").and_then(|v| v.as_table()) {
        for (k, v) in env_tbl {
            if let Some(s) = v.as_str() {
                env.insert(k.clone(), s.to_string());
            }
        }
    }
    Some(McpServer {
        enabled: true,
        description: None,
        command,
        args,
        env,
        url,
        headers: BTreeMap::new(),
        targets: None,
    })
}

fn string_map_to_json(map: &BTreeMap<String, String>) -> Value {
    let mut obj = Map::new();
    for (k, v) in map {
        obj.insert(k.clone(), Value::String(v.clone()));
    }
    Value::Object(obj)
}

fn json_to_string_map(val: Option<&Value>) -> BTreeMap<String, String> {
    let mut out = BTreeMap::new();
    if let Some(obj) = val.and_then(|v| v.as_object()) {
        for (k, v) in obj {
            if let Some(s) = v.as_str() {
                out.insert(k.clone(), s.to_string());
            }
        }
    }
    out
}
