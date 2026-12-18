use chrono::Utc;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::PathBuf;

use crate::error::Result;
use crate::secrets::{get_secret, list_secret_keys};
use crate::store::Store;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum ToolPolicyAction {
    #[default]
    Allow,
    Confirm,
    Deny,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolPolicyRule {
    /// Pattern like `*`, `postgres:*`, `filesystem:delete_*`, or `github:create_issue`
    pub pattern: String,
    pub action: ToolPolicyAction,
    pub reason: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GuardrailsConfig {
    #[serde(default)]
    pub default_action: ToolPolicyAction,
    #[serde(default = "default_true")]
    pub redact_secrets: bool,
    #[serde(default)]
    pub blocked_arg_patterns: Vec<String>,
    #[serde(default)]
    pub rules: Vec<ToolPolicyRule>,
}

fn default_true() -> bool {
    true
}

impl Default for GuardrailsConfig {
    fn default() -> Self {
        Self {
            default_action: ToolPolicyAction::Allow,
            redact_secrets: true,
            blocked_arg_patterns: vec![
                "../".to_string(),
                "..\\".to_string(),
                "rm -rf /".to_string(),
            ],
            rules: Vec::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolicyDecision {
    pub action: ToolPolicyAction,
    pub reason: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuditEntry {
    pub timestamp: String,
    pub source: String,
    pub mcp: String,
    pub tool: String,
    pub status: String,
    pub duration_ms: u64,
    pub detail: String,
}

fn guardrails_path(store: &Store) -> PathBuf {
    store.root().join("guardrails.toml")
}

fn audit_path(store: &Store) -> PathBuf {
    store.root().join("audit.jsonl")
}

pub fn load_guardrails(store: &Store) -> Result<GuardrailsConfig> {
    let path = guardrails_path(store);
    if !path.exists() {
        return Ok(GuardrailsConfig::default());
    }
    let raw = fs::read_to_string(path)?;
    Ok(toml::from_str(&raw)?)
}

pub fn save_guardrails(store: &Store, cfg: &GuardrailsConfig) -> Result<()> {
    let raw = toml::to_string_pretty(cfg)?;
    fs::write(guardrails_path(store), raw)?;
    Ok(())
}

fn glob_match(pattern: &str, text: &str) -> bool {
    if pattern == "*" {
        return true;
    }
    if let Some(prefix) = pattern.strip_suffix('*') {
        return text.starts_with(prefix);
    }
    if let Some(suffix) = pattern.strip_prefix('*') {
        return text.ends_with(suffix);
    }
    pattern == text
}

pub fn evaluate_tool_policy(
    store: &Store,
    mcp: &str,
    tool: &str,
    args: &Value,
) -> Result<PolicyDecision> {
    let cfg = store.load_config()?;
    let full = format!("{mcp}:{tool}");
    if cfg.disabled_tools.iter().any(|t| t == &full) {
        return Ok(PolicyDecision {
            action: ToolPolicyAction::Deny,
            reason: format!("Tool '{full}' is disabled in SpecBox"),
        });
    }

    let gr = load_guardrails(store)?;
    let args_str = serde_json::to_string(args).unwrap_or_default();
    for pat in &gr.blocked_arg_patterns {
        if !pat.is_empty() && args_str.contains(pat) {
            return Ok(PolicyDecision {
                action: ToolPolicyAction::Deny,
                reason: format!("Arguments matched blocked pattern '{pat}'"),
            });
        }
    }

    for rule in &gr.rules {
        if glob_match(&rule.pattern, &full) || glob_match(&rule.pattern, tool) {
            return Ok(PolicyDecision {
                action: rule.action,
                reason: rule
                    .reason
                    .clone()
                    .unwrap_or_else(|| format!("Matched policy rule '{}'", rule.pattern)),
            });
        }
    }

    Ok(PolicyDecision {
        action: gr.default_action,
        reason: "Default guardrail policy".to_string(),
    })
}

pub fn redact_sensitive_output(store: &Store, text: &str) -> String {
    let mut out = text.to_string();
    if let Ok(keys) = list_secret_keys(store) {
        for k in keys {
            if let Ok(val) = get_secret(&k) {
                if val.len() >= 6 {
                    out = out.replace(&val, &format!("[REDACTED:{k}]"));
                }
            }
        }
    }
    for prefix in ["sk-proj-", "sk-ant-", "ghp_", "github_pat_", "AIza"] {
        while let Some(idx) = out.find(prefix) {
            let end = out[idx..]
                .find(|c: char| c.is_whitespace() || c == '"' || c == '\'' || c == ',')
                .map(|rel| idx + rel)
                .unwrap_or(out.len());
            if end > idx + prefix.len() {
                out.replace_range(idx..end, "[REDACTED_TOKEN]");
            } else {
                break;
            }
        }
    }
    out
}

pub fn append_audit_log(store: &Store, entry: &AuditEntry) -> Result<()> {
    let mut file = OpenOptions::new()
        .create(true)
        .append(true)
        .open(audit_path(store))?;
    let line = serde_json::to_string(entry)?;
    writeln!(file, "{line}")?;
    Ok(())
}

pub fn load_audit_log(store: &Store, limit: usize) -> Result<Vec<AuditEntry>> {
    let path = audit_path(store);
    if !path.exists() {
        return Ok(Vec::new());
    }
    let raw = fs::read_to_string(path)?;
    let mut items: Vec<AuditEntry> = raw
        .lines()
        .filter(|l| !l.trim().is_empty())
        .filter_map(|l| serde_json::from_str::<AuditEntry>(l).ok())
        .collect();
    items.reverse();
    if limit > 0 && items.len() > limit {
        items.truncate(limit);
    }
    Ok(items)
}

pub fn make_audit_entry(
    source: &str,
    mcp: &str,
    tool: &str,
    status: &str,
    duration_ms: u64,
    detail: impl Into<String>,
) -> AuditEntry {
    AuditEntry {
        timestamp: Utc::now().to_rfc3339(),
        source: source.to_string(),
        mcp: mcp.to_string(),
        tool: tool.to_string(),
        status: status.to_string(),
        duration_ms,
        detail: detail.into(),
    }
}
