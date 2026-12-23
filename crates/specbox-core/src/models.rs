use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fmt;
use std::path::PathBuf;
use std::str::FromStr;

use crate::error::{Result, SpecBoxError};

/// Supported AI client targets.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[serde(rename_all = "kebab-case")]
pub enum TargetId {
    Antigravity,
    ClaudeCode,
    ClaudeDesktop,
    Cursor,
    #[serde(alias = "opencode")]
    OpenCode,
    Codex,
    Windsurf,
    GeminiCli,
    #[serde(alias = "vscode")]
    VsCode,
    Cline,
}

impl TargetId {
    /// Returns all supported targets in canonical order.
    pub fn all() -> &'static [TargetId] {
        &[
            TargetId::Antigravity,
            TargetId::ClaudeCode,
            TargetId::ClaudeDesktop,
            TargetId::Cursor,
            TargetId::OpenCode,
            TargetId::Codex,
            TargetId::Windsurf,
            TargetId::GeminiCli,
            TargetId::VsCode,
            TargetId::Cline,
        ]
    }

    /// Returns the canonical CLI slug for this target.
    pub fn as_str(&self) -> &'static str {
        match self {
            TargetId::Antigravity => "antigravity",
            TargetId::ClaudeCode => "claude-code",
            TargetId::ClaudeDesktop => "claude-desktop",
            TargetId::Cursor => "cursor",
            TargetId::OpenCode => "opencode",
            TargetId::Codex => "codex",
            TargetId::Windsurf => "windsurf",
            TargetId::GeminiCli => "gemini-cli",
            TargetId::VsCode => "vscode",
            TargetId::Cline => "cline",
        }
    }

    /// Human-readable display name.
    pub fn display_name(&self) -> &'static str {
        match self {
            TargetId::Antigravity => "Antigravity",
            TargetId::ClaudeCode => "Claude Code",
            TargetId::ClaudeDesktop => "Claude Desktop",
            TargetId::Cursor => "Cursor",
            TargetId::OpenCode => "OpenCode CLI",
            TargetId::Codex => "Codex",
            TargetId::Windsurf => "Windsurf",
            TargetId::GeminiCli => "Gemini CLI",
            TargetId::VsCode => "VS Code",
            TargetId::Cline => "Cline",
        }
    }
}

impl fmt::Display for TargetId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for TargetId {
    type Err = SpecBoxError;

    fn from_str(s: &str) -> Result<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "antigravity" | "agy" => Ok(TargetId::Antigravity),
            "claude-code" | "claude_code" | "claudecode" => Ok(TargetId::ClaudeCode),
            "claude-desktop" | "claude_desktop" | "claudedesktop" => Ok(TargetId::ClaudeDesktop),
            "cursor" => Ok(TargetId::Cursor),
            "opencode" | "open-code" | "opencode-cli" => Ok(TargetId::OpenCode),
            "codex" => Ok(TargetId::Codex),
            "windsurf" => Ok(TargetId::Windsurf),
            "gemini" | "gemini-cli" | "geminicli" => Ok(TargetId::GeminiCli),
            "vscode" | "vs-code" | "code" => Ok(TargetId::VsCode),
            "cline" => Ok(TargetId::Cline),
            other => Err(SpecBoxError::InvalidConfig(format!(
                "unknown target '{other}'. Valid targets: antigravity, claude-code, claude-desktop, cursor, opencode, codex, windsurf, gemini-cli, vscode, cline"
            ))),
        }
    }
}

/// How skill directories are materialized in target clients.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum SkillSyncMode {
    /// Try symlink/junction first, fall back to copying if permissions restrict symlinks.
    #[default]
    SymlinkOrCopy,
    /// Always copy skill directories.
    Copy,
}

/// Format used by a target client for its MCP server configuration.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum McpConfigFormat {
    /// JSON file with top-level `"mcpServers"`
    #[default]
    StandardJson,
    /// OpenCode JSON file with top-level `"mcp"`
    OpenCodeJson,
    /// Codex TOML file with `[mcp_servers.<name>]`
    CodexToml,
    /// VS Code JSON file with top-level `"servers"`
    VsCodeJson,
}

/// User-defined custom AI agent adapter in `specbox.toml`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CustomTarget {
    pub id: String,
    pub display_name: String,
    pub mcp_config_path: PathBuf,
    #[serde(default)]
    pub mcp_format: McpConfigFormat,
    pub skills_dir: Option<PathBuf>,
    pub instructions_file: Option<PathBuf>,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

/// Global SpecBox configuration (`~/.specbox/specbox.toml`).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GlobalConfig {
    #[serde(default = "default_profile_name")]
    pub active_profile: String,
    #[serde(default = "default_targets")]
    pub targets: Vec<TargetId>,
    #[serde(default)]
    pub skill_sync_mode: SkillSyncMode,
    /// Optional per-target config path overrides.
    #[serde(default)]
    pub target_overrides: BTreeMap<TargetId, TargetPathOverride>,
    /// User-defined custom agent adapters.
    #[serde(default)]
    pub custom_targets: Vec<CustomTarget>,
    /// Pinned project workspace directories.
    #[serde(default)]
    pub workspaces: Vec<PathBuf>,
    /// Optional per-skill target restrictions (if absent, applies to all enabled targets).
    #[serde(default)]
    pub skill_targets: BTreeMap<String, Vec<TargetId>>,
    /// Optional per-rule target restrictions (if absent, applies to all enabled targets).
    #[serde(default)]
    pub rule_targets: BTreeMap<String, Vec<TargetId>>,
    /// Disabled individual MCP tools in `"mcp_name:tool_name"` format.
    #[serde(default)]
    pub disabled_tools: Vec<String>,
    /// Optional unified central folder for all skills (defaults to `~/.specbox/skills`).
    #[serde(default)]
    pub central_skills_dir: Option<PathBuf>,
}

impl Default for GlobalConfig {
    fn default() -> Self {
        Self {
            active_profile: default_profile_name(),
            targets: default_targets(),
            skill_sync_mode: SkillSyncMode::default(),
            target_overrides: BTreeMap::new(),
            custom_targets: Vec::new(),
            workspaces: Vec::new(),
            skill_targets: BTreeMap::new(),
            rule_targets: BTreeMap::new(),
            disabled_tools: Vec::new(),
            central_skills_dir: None,
        }
    }
}

fn default_profile_name() -> String {
    "default".to_string()
}

fn default_targets() -> Vec<TargetId> {
    TargetId::all().to_vec()
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TargetPathOverride {
    pub mcp_config: Option<PathBuf>,
    pub skills_dir: Option<PathBuf>,
    pub instructions_file: Option<PathBuf>,
}

/// Optional project-level override (`.specbox.toml` in a repository root).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectConfig {
    pub profile: Option<String>,
    #[serde(default)]
    pub mcps: Vec<String>,
    #[serde(default)]
    pub skills: Vec<String>,
    #[serde(default)]
    pub rules: Vec<String>,
}

/// Canonical MCP server definition.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct McpServer {
    #[serde(default = "default_true")]
    pub enabled: bool,
    pub description: Option<String>,
    /// Stdio command (mutually exclusive with `url`).
    pub command: Option<String>,
    #[serde(default)]
    pub args: Vec<String>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    /// Remote HTTP/SSE endpoint URL (mutually exclusive with `command`).
    pub url: Option<String>,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    /// Optional subset of targets; if `None`, applies to all enabled targets.
    pub targets: Option<Vec<TargetId>>,
}

impl McpServer {
    pub fn is_http(&self) -> bool {
        self.url.is_some()
    }

    pub fn validate(&self, name: &str) -> Result<()> {
        match (&self.command, &self.url) {
            (Some(_), Some(_)) => Err(SpecBoxError::InvalidConfig(format!(
                "MCP '{name}' cannot specify both `command` and `url`"
            ))),
            (None, None) => Err(SpecBoxError::InvalidConfig(format!(
                "MCP '{name}' must specify either `command` or `url`"
            ))),
            _ => Ok(()),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct McpRegistry {
    #[serde(default)]
    pub servers: BTreeMap<String, McpServer>,
}

/// Metadata for a skill stored under `~/.specbox/skills/<name>/`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SkillEntry {
    pub name: String,
    pub description: Option<String>,
    pub path: PathBuf,
    pub enabled: bool,
}

/// Reusable instruction/rule stored under `~/.specbox/rules/<name>.md`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuleEntry {
    pub name: String,
    pub content: String,
    pub enabled: bool,
}

/// Scope of a memory entry.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum MemoryScope {
    #[default]
    Global,
    Project,
}

/// Persistent AI memory entry stored in `~/.specbox/memory.toml`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryEntry {
    pub id: String,
    pub title: String,
    pub content: String,
    #[serde(default)]
    pub scope: MemoryScope,
    /// Optional project path if `scope == Project`.
    pub project: Option<String>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default = "default_true")]
    pub enabled: bool,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct MemoryStore {
    #[serde(default)]
    pub entries: Vec<MemoryEntry>,
}

/// Named configuration profile (`~/.specbox/profiles/<name>.toml`).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct Profile {
    pub name: String,
    pub description: Option<String>,
    /// If `None`, all enabled MCPs are included. If `Some`, only listed MCPs.
    pub mcps: Option<Vec<String>>,
    /// If `None`, all enabled skills are included.
    pub skills: Option<Vec<String>>,
    /// If `None`, all enabled rules are included.
    pub rules: Option<Vec<String>>,
    /// If `None`, all enabled memories are included; if `Some`, filter by tag.
    pub memory_tags: Option<Vec<String>>,
}

/// Resolved items ready to sync to target clients.
#[derive(Debug, Clone)]
pub struct ResolvedBundle {
    pub profile_name: String,
    pub mcps: BTreeMap<String, McpServer>,
    pub skills: Vec<SkillEntry>,
    pub rules: Vec<RuleEntry>,
    pub memories: Vec<MemoryEntry>,
}

/// Tracks what SpecBox has written to target clients so disabled/removed items can be cleaned up.
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SyncState {
    /// Managed MCP server names per target.
    #[serde(default)]
    pub managed_mcps: BTreeMap<TargetId, Vec<String>>,
    /// Managed skill folder names per target.
    #[serde(default)]
    pub managed_skills: BTreeMap<TargetId, Vec<String>>,
    /// FNV-1a 64-bit hashes of synced target files for drift detection.
    #[serde(default)]
    pub file_hashes: BTreeMap<String, u64>,
    pub last_sync: Option<DateTime<Utc>>,
}

fn default_true() -> bool {
    true
}
