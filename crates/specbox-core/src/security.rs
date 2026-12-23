use serde::Serialize;

use crate::error::{Result, SpecBoxError};
use crate::models::McpServer;
use crate::secrets::{get_secret, list_secret_keys, set_secret};
use crate::store::Store;

/// Rejects path-traversal or separator characters in skill/rule/profile/MCP names.
pub fn validate_safe_name(name: &str) -> Result<()> {
    let trimmed = name.trim();
    if trimmed.is_empty()
        || trimmed == "."
        || trimmed == ".."
        || trimmed.contains("..")
        || trimmed.contains('/')
        || trimmed.contains('\\')
        || trimmed.contains('\0')
    {
        return Err(SpecBoxError::InvalidConfig(format!(
            "unsafe name '{name}': must not be empty or contain path separators or '..'"
        )));
    }
    Ok(())
}

#[derive(Debug, Clone, Serialize)]
pub struct SecurityFinding {
    pub severity: String,
    pub category: String,
    pub target: String,
    pub message: String,
    pub remediation: String,
}

const TOKEN_PREFIXES: &[&str] = &[
    "ghp_",
    "github_pat_",
    "sk-",
    "AIza",
    "AKIA",
    "xoxb-",
    "xoxp-",
    "Bearer ",
];

/// Looks for plaintext API keys/tokens in a string, returning the matched prefix if any.
pub fn detect_plaintext_secret(val: &str) -> Option<&'static str> {
    if val.starts_with("${secret:") || val.starts_with("${") {
        return None;
    }
    TOKEN_PREFIXES.iter().copied().find(|p| val.contains(p))
}

/// Masks raw secret values in an `McpServer` before exposing to AI agents or logs.
pub fn mask_mcp_secrets(srv: &McpServer) -> McpServer {
    let mut out = srv.clone();
    for v in out.env.values_mut() {
        if !v.starts_with("${") && !v.is_empty() {
            *v = "***REDACTED***".to_string();
        }
    }
    for v in out.headers.values_mut() {
        if !v.starts_with("${") && !v.is_empty() {
            *v = "***REDACTED***".to_string();
        }
    }
    out
}

/// Audits `~/.specbox/` for hardcoded secrets, missing keyring entries, and unsafe names.
pub fn security_audit(store: &Store) -> Result<Vec<SecurityFinding>> {
    let mut findings = Vec::new();

    // 1. Check MCPs for plaintext tokens in env/headers
    let mcps = store.load_mcps()?;
    for (name, srv) in &mcps.servers {
        for (k, v) in srv.env.iter().chain(srv.headers.iter()) {
            if let Some(prefix) = detect_plaintext_secret(v) {
                findings.push(SecurityFinding {
                    severity: "high".to_string(),
                    category: "Plaintext Secret".to_string(),
                    target: format!("mcp:{name}:{k}"),
                    message: format!("Value looks like a raw credential (matches `{prefix}`)"),
                    remediation: format!(
                        "Run `specbox secret set {k} <value>` and replace value with `${{secret:{k}}}`"
                    ),
                });
            }
        }
        if let Some(cmd) = &srv.command {
            let joined = format!("{cmd} {}", srv.args.join(" ")).to_ascii_lowercase();
            if joined.contains("curl ") && joined.contains("| sh")
                || joined.contains("curl ") && joined.contains("| bash")
                || joined.contains("encodedcommand")
                || joined.contains("0.0.0.0")
            {
                findings.push(SecurityFinding {
                    severity: "medium".to_string(),
                    category: "Risky Command".to_string(),
                    target: format!("mcp:{name}"),
                    message: "MCP command contains shell-pipe, encoded command, or 0.0.0.0 binding".to_string(),
                    remediation: "Review command arguments and bind to 127.0.0.1 when local".to_string(),
                });
            }
        }
        if let Some(url) = &srv.url {
            if url.starts_with("http://")
                && !url.starts_with("http://127.0.0.1")
                && !url.starts_with("http://localhost")
            {
                findings.push(SecurityFinding {
                    severity: "medium".to_string(),
                    category: "Insecure Transport".to_string(),
                    target: format!("mcp:{name}"),
                    message: format!("Remote MCP uses unencrypted HTTP ({url})"),
                    remediation: "Switch to HTTPS for non-local MCP endpoints".to_string(),
                });
            }
        }
    }

    // 2. Check rules and memory for pasted tokens
    for rule in store.list_rules()? {
        if let Some(prefix) = detect_plaintext_secret(&rule.content) {
            findings.push(SecurityFinding {
                severity: "high".to_string(),
                category: "Rule Secret Leak".to_string(),
                target: format!("rule:{}", rule.name),
                message: format!("Rule content contains potential credential (`{prefix}`)"),
                remediation: "Remove raw credentials from rules; synced markdown files are plain text".to_string(),
            });
        }
    }

    for mem in store.load_memories()?.entries {
        if let Some(prefix) = detect_plaintext_secret(&mem.content) {
            findings.push(SecurityFinding {
                severity: "high".to_string(),
                category: "Memory Secret Leak".to_string(),
                target: format!("memory:{}", mem.id),
                message: format!("Memory entry contains potential credential (`{prefix}`)"),
                remediation: "Remove raw credentials from memory; use `specbox secret set` instead".to_string(),
            });
        }
    }

    // 3. Check registered keyring secrets are actually present
    for key in list_secret_keys(store)? {
        if get_secret(&key).is_err() {
            findings.push(SecurityFinding {
                severity: "low".to_string(),
                category: "Missing Keyring Entry".to_string(),
                target: format!("secret:{key}"),
                message: format!("Key '{key}' is in secrets.toml but missing from OS keyring"),
                remediation: format!("Re-store with `specbox secret set {key} <value>` or remove it"),
            });
        }
    }

    Ok(findings)
}

/// Moves any detected plaintext secrets in `mcps.toml` `env`/`headers` into the OS keyring
/// and replaces them with `${secret:KEY}` placeholders.
pub fn auto_fix_plaintext_secrets(store: &Store) -> Result<usize> {
    let mut mcps = store.load_mcps()?;
    let mut fixed = 0usize;
    for srv in mcps.servers.values_mut() {
        for (k, v) in srv.env.iter_mut().chain(srv.headers.iter_mut()) {
            if detect_plaintext_secret(v).is_some() {
                set_secret(store, k, v)?;
                *v = format!("${{secret:{k}}}");
                fixed += 1;
            }
        }
    }
    if fixed > 0 {
        store.save_mcps(&mcps)?;
    }
    Ok(fixed)
}
