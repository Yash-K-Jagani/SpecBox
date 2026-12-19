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

fn keystream_xor(data: &[u8], passphrase: &str, salt: &[u8]) -> Vec<u8> {
    let mut state: u64 = 0xcbf29ce484222325;
    for &b in passphrase.as_bytes().iter().chain(salt.iter()) {
        state ^= b as u64;
        state = state.wrapping_mul(0x100000001b3);
    }
    data.iter()
        .enumerate()
        .map(|(i, &b)| {
            state ^= (i as u64).wrapping_mul(0x9e3779b97f4a7c15);
            state = state.rotate_left(13).wrapping_mul(0xbf58476d1ce4e5b9);
            b ^ ((state >> 24) as u8)
        })
        .collect()
}

fn compute_tag(passphrase: &str, salt: &[u8], ciphertext: &[u8]) -> String {
    let mut h: u64 = 0x84222325cbf29ce4;
    for &b in passphrase
        .as_bytes()
        .iter()
        .chain(salt.iter())
        .chain(ciphertext.iter())
    {
        h ^= b as u64;
        h = h.wrapping_mul(0x100000001b3).rotate_left(7);
    }
    format!("{h:016x}")
}

fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn from_hex(s: &str) -> Result<Vec<u8>> {
    if s.len() % 2 != 0 {
        return Err(SpecBoxError::InvalidConfig("invalid hex length".into()));
    }
    (0..s.len())
        .step_by(2)
        .map(|i| {
            u8::from_str_radix(&s[i..i + 2], 16)
                .map_err(|e| SpecBoxError::InvalidConfig(format!("invalid hex: {e}")))
        })
        .collect()
}

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct EncryptedVaultFile {
    version: u8,
    salt: String,
    tag: String,
    ciphertext: String,
}

/// Exports all OS-keyring secrets into a passphrase-encrypted `.specbox.secrets.enc` JSON file.
pub fn export_encrypted_vault(
    store: &Store,
    passphrase: &str,
    out_path: &std::path::Path,
) -> Result<usize> {
    if passphrase.len() < 4 {
        return Err(SpecBoxError::InvalidConfig(
            "Passphrase must be at least 4 characters".into(),
        ));
    }
    let keys = list_secret_keys(store)?;
    let mut map = BTreeMap::new();
    for k in &keys {
        if let Ok(v) = get_secret(k) {
            map.insert(k.clone(), v);
        }
    }
    let plain = serde_json::to_vec(&map)?;
    let salt_val = chrono::Utc::now().timestamp_nanos_opt().unwrap_or(12345).to_le_bytes();
    let cipher = keystream_xor(&plain, passphrase, &salt_val);
    let tag = compute_tag(passphrase, &salt_val, &cipher);
    let vault = EncryptedVaultFile {
        version: 1,
        salt: to_hex(&salt_val),
        tag,
        ciphertext: to_hex(&cipher),
    };
    fs::write(out_path, serde_json::to_string_pretty(&vault)?)?;
    Ok(map.len())
}

/// Decrypts a `.specbox.secrets.enc` file with `passphrase` and imports secrets into the OS keyring.
pub fn import_encrypted_vault(
    store: &Store,
    passphrase: &str,
    in_path: &std::path::Path,
) -> Result<usize> {
    let raw = fs::read_to_string(in_path)?;
    let vault: EncryptedVaultFile = serde_json::from_str(&raw)?;
    let salt = from_hex(&vault.salt)?;
    let cipher = from_hex(&vault.ciphertext)?;
    if compute_tag(passphrase, &salt, &cipher) != vault.tag {
        return Err(SpecBoxError::InvalidConfig(
            "Wrong passphrase or corrupted vault file".into(),
        ));
    }
    let plain = keystream_xor(&cipher, passphrase, &salt);
    let map: BTreeMap<String, String> = serde_json::from_slice(&plain)
        .map_err(|_| SpecBoxError::InvalidConfig("Failed to decrypt vault payload".into()))?;
    let count = map.len();
    for (k, v) in map {
        set_secret(store, &k, &v)?;
    }
    Ok(count)
}
