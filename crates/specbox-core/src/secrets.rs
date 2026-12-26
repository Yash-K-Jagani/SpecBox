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
        if let Ok(out) = crate::process_util::hidden_command("op")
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
        if let Ok(out) = crate::process_util::hidden_command("bw")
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

const SHA256_K: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5,
    0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da,
    0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85,
    0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3,
    0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

pub(crate) fn sha256(data: &[u8]) -> [u8; 32] {
    let mut h: [u32; 8] = [
        0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a,
        0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19,
    ];
    let mut msg = data.to_vec();
    let bit_len = (data.len() as u64).wrapping_mul(8);
    msg.push(0x80);
    while msg.len() % 64 != 56 {
        msg.push(0);
    }
    msg.extend_from_slice(&bit_len.to_be_bytes());

    for chunk in msg.as_chunks::<64>().0 {
        let mut w = [0u32; 64];
        for i in 0..16 {
            w[i] = u32::from_be_bytes([chunk[4 * i], chunk[4 * i + 1], chunk[4 * i + 2], chunk[4 * i + 3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let [mut a, mut b, mut c, mut d, mut e, mut f, mut g, mut hh] = h;
        for i in 0..64 {
            let s1 = e.rotate_right(6) ^ e.rotate_right(11) ^ e.rotate_right(25);
            let ch = (e & f) ^ ((!e) & g);
            let temp1 = hh.wrapping_add(s1).wrapping_add(ch).wrapping_add(SHA256_K[i]).wrapping_add(w[i]);
            let s0 = a.rotate_right(2) ^ a.rotate_right(13) ^ a.rotate_right(22);
            let maj = (a & b) ^ (a & c) ^ (b & c);
            let temp2 = s0.wrapping_add(maj);
            hh = g;
            g = f;
            f = e;
            e = d.wrapping_add(temp1);
            d = c;
            c = b;
            b = a;
            a = temp1.wrapping_add(temp2);
        }
        for (slot, val) in h.iter_mut().zip([a, b, c, d, e, f, g, hh]) {
            *slot = slot.wrapping_add(val);
        }
    }
    let mut out = [0u8; 32];
    for (i, word) in h.iter().enumerate() {
        out[4 * i..4 * i + 4].copy_from_slice(&word.to_be_bytes());
    }
    out
}

fn derive_key(passphrase: &str, salt: &[u8]) -> [u8; 32] {
    let mut buf = Vec::with_capacity(passphrase.len() + salt.len());
    buf.extend_from_slice(passphrase.as_bytes());
    buf.extend_from_slice(salt);
    let mut key = sha256(&buf);
    for round in 0u32..4096 {
        let mut rbuf = Vec::with_capacity(36);
        rbuf.extend_from_slice(&key);
        rbuf.extend_from_slice(&round.to_be_bytes());
        key = sha256(&rbuf);
    }
    key
}

fn keystream_xor(data: &[u8], passphrase: &str, salt: &[u8]) -> Vec<u8> {
    let key = derive_key(passphrase, salt);
    let mut out = Vec::with_capacity(data.len());
    for (block_idx, chunk) in data.chunks(32).enumerate() {
        let mut ctr = Vec::with_capacity(32 + salt.len() + 8);
        ctr.extend_from_slice(&key);
        ctr.extend_from_slice(salt);
        ctr.extend_from_slice(&(block_idx as u64).to_be_bytes());
        let mask = sha256(&ctr);
        for (i, &b) in chunk.iter().enumerate() {
            out.push(b ^ mask[i]);
        }
    }
    out
}

fn compute_tag(passphrase: &str, salt: &[u8], ciphertext: &[u8]) -> String {
    let key = derive_key(passphrase, salt);
    let mut msg = Vec::with_capacity(32 + salt.len() + ciphertext.len());
    msg.extend_from_slice(&key);
    msg.extend_from_slice(salt);
    msg.extend_from_slice(ciphertext);
    to_hex(&sha256(&msg))
}

pub(crate) fn to_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn from_hex(s: &str) -> Result<Vec<u8>> {
    if !s.len().is_multiple_of(2) {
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
