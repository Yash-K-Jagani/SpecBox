use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use crate::error::{Result, SpecBoxError};
use crate::models::McpServer;
use crate::store::Store;

const SERVICE_NAME: &str = "specbox";

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct SecretIndex {
    #[serde(default)]
    keys: Vec<String>,
}

fn index_path(store: &Store) -> PathBuf {
    store.root().join("secrets.toml")
}

fn load_index(store: &Store) -> Result<SecretIndex> {
    let path = index_path(store);
    if !path.exists() {
        return Ok(SecretIndex::default());
    }
    let raw = fs::read_to_string(path)?;
    Ok(toml::from_str(&raw)?)
}

fn save_index(store: &Store, idx: &SecretIndex) -> Result<()> {
    let raw = toml::to_string_pretty(idx)?;
    fs::write(index_path(store), raw)?;
    Ok(())
}

/// Stores a secret value in the OS keyring and records its key name in `~/.specbox/secrets.toml`.
pub fn set_secret(store: &Store, key: &str, value: &str) -> Result<()> {
    let entry = keyring::Entry::new(SERVICE_NAME, key)
        .map_err(|e| SpecBoxError::InvalidConfig(format!("keyring error: {e}")))?;
    entry
        .set_password(value)
        .map_err(|e| SpecBoxError::InvalidConfig(format!("failed to store secret '{key}': {e}")))?;

    let mut idx = load_index(store)?;
    if !idx.keys.iter().any(|k| k == key) {
        idx.keys.push(key.to_string());
        idx.keys.sort();
        save_index(store, &idx)?;
    }
    Ok(())
}

/// Retrieves a secret value from the OS keyring.
pub fn get_secret(key: &str) -> Result<String> {
    let entry = keyring::Entry::new(SERVICE_NAME, key)
        .map_err(|e| SpecBoxError::InvalidConfig(format!("keyring error: {e}")))?;
    entry
        .get_password()
        .map_err(|_| SpecBoxError::NotFound(format!("secret '{key}'")))
}

/// Lists all registered secret key names (values are never stored in `secrets.toml`).
pub fn list_secret_keys(store: &Store) -> Result<Vec<String>> {
    Ok(load_index(store)?.keys)
}

/// Deletes a secret from the OS keyring and removes its key from `secrets.toml`.
pub fn remove_secret(store: &Store, key: &str) -> Result<()> {
    let entry = keyring::Entry::new(SERVICE_NAME, key)
        .map_err(|e| SpecBoxError::InvalidConfig(format!("keyring error: {e}")))?;
    let _ = entry.delete_credential();

    let mut idx = load_index(store)?;
    let before = idx.keys.len();
    idx.keys.retain(|k| k != key);
    if idx.keys.len() == before {
        return Err(SpecBoxError::NotFound(format!("secret '{key}'")));
    }
    save_index(store, &idx)
}

/// Resolves `${secret:KEY}` placeholders in MCP `env` and `headers` using the OS keyring.
/// Non-matching values or missing secrets are left as-is.
pub fn resolve_mcp_secrets(srv: &McpServer) -> McpServer {
    let mut out = srv.clone();
    out.env = resolve_map(&srv.env);
    out.headers = resolve_map(&srv.headers);
    out
}

fn resolve_map(map: &BTreeMap<String, String>) -> BTreeMap<String, String> {
    map.iter()
        .map(|(k, v)| (k.clone(), resolve_value(v)))
        .collect()
}

fn resolve_value(val: &str) -> String {
    if let Some(key) = val.strip_prefix("${secret:").and_then(|r| r.strip_suffix('}')) {
        if let Ok(secret) = get_secret(key) {
            return secret;
        }
    } else if let Some(var) = val.strip_prefix("${env:").and_then(|r| r.strip_suffix('}')) {
        if let Ok(v) = std::env::var(var) {
            return v;
        }
    } else if let Some(op_ref) = val.strip_prefix("${op:").and_then(|r| r.strip_suffix('}')) {
        if let Ok(out) = std::process::Command::new("op")
            .args(["read", &format!("op://{op_ref}")])
            .output()
        {
            if out.status.success() {
                let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !s.is_empty() {
                    return s;
                }
            }
        }
    } else if let Some(bw_item) = val.strip_prefix("${bw:").and_then(|r| r.strip_suffix('}')) {
        if let Ok(out) = std::process::Command::new("bw")
            .args(["get", "password", bw_item])
            .output()
        {
            if out.status.success() {
                let s = String::from_utf8_lossy(&out.stdout).trim().to_string();
                if !s.is_empty() {
                    return s;
                }
            }
        }
    } else if let Some(file_path) = val.strip_prefix("${file:").and_then(|r| r.strip_suffix('}')) {
        if let Ok(raw) = fs::read_to_string(file_path) {
            return raw.trim().to_string();
        }
    }
    val.to_string()
}
