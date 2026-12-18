use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::error::{Result, SpecBoxError};
use crate::guardrails::{load_guardrails, save_guardrails, GuardrailsConfig};
use crate::models::{McpServer, RuleEntry};
use crate::sdks::{load_sdks, upsert_sdk, SdkEntry};
use crate::security::mask_mcp_secrets;
use crate::store::Store;

#[derive(Debug, Clone, Serialize)]
pub struct RemoteRegistryItem {
    pub id: String,
    pub name: String,
    pub kind: String,
    pub description: String,
    pub package: String,
    pub command: String,
    pub args: Vec<String>,
    pub url: Option<String>,
    pub source: String,
}

fn curl_json(url: &str) -> Result<Value> {
    let out = Command::new("curl")
        .args([
            "-fsSL",
            "--max-time",
            "8",
            "-A",
            "SpecBox/0.5.0",
            url,
        ])
        .output()
        .map_err(|e| SpecBoxError::InvalidConfig(format!("curl unavailable: {e}")))?;

    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr).trim().to_string();
        return Err(SpecBoxError::InvalidConfig(if err.is_empty() {
            format!("Registry request failed for {url}")
        } else {
            err
        }));
    }

    let val: Value = serde_json::from_slice(&out.stdout)
        .map_err(|e| SpecBoxError::InvalidConfig(format!("Invalid registry JSON: {e}")))?;
    Ok(val)
}

fn url_encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' => {
                (b as char).to_string()
            }
            b' ' => "+".to_string(),
            _ => format!("%{:02X}", b),
        })
        .collect()
}

/// Searches live public registries (`npm`, `crates`, `github`) for MCP servers and AI SDKs.
pub fn search_remote_registry(query: &str, kind: &str) -> Result<Vec<RemoteRegistryItem>> {
    let q = query.trim();
    if q.is_empty() {
        return Ok(Vec::new());
    }
    let enc = url_encode(q);

    match kind {
        "crates" => {
            let url = format!("https://crates.io/api/v1/crates?q={enc}&per_page=10");
            let val = curl_json(&url)?;
            let mut items = Vec::new();
            if let Some(arr) = val.get("crates").and_then(|v| v.as_array()) {
                for c in arr {
                    let name = c.get("name").and_then(|v| v.as_str()).unwrap_or_default();
                    let desc = c.get("description").and_then(|v| v.as_str()).unwrap_or("");
                    items.push(RemoteRegistryItem {
                        id: format!("crate-{name}"),
                        name: name.to_string(),
                        kind: "crate".to_string(),
                        description: desc.trim().to_string(),
                        package: name.to_string(),
                        command: "cargo".to_string(),
                        args: vec!["run".into(), "--package".into(), name.to_string()],
                        url: c.get("repository").and_then(|v| v.as_str()).map(str::to_string),
                        source: "crates.io".to_string(),
                    });
                }
            }
            Ok(items)
        }
        "github" => {
            let url = format!("https://api.github.com/search/repositories?q={enc}+mcp&per_page=10");
            let val = curl_json(&url)?;
            let mut items = Vec::new();
            if let Some(arr) = val.get("items").and_then(|v| v.as_array()) {
                for r in arr {
                    let full = r.get("full_name").and_then(|v| v.as_str()).unwrap_or_default();
                    let name = r.get("name").and_then(|v| v.as_str()).unwrap_or(full);
                    let desc = r.get("description").and_then(|v| v.as_str()).unwrap_or("");
                    items.push(RemoteRegistryItem {
                        id: format!("gh-{}", full.replace('/', "-")),
                        name: name.to_string(),
                        kind: "github".to_string(),
                        description: desc.trim().to_string(),
                        package: full.to_string(),
                        command: "npx".to_string(),
                        args: vec!["-y".into(), format!("github:{full}")],
                        url: r.get("html_url").and_then(|v| v.as_str()).map(str::to_string),
                        source: "github".to_string(),
                    });
                }
            }
            Ok(items)
        }
        _ => {
            let url = format!("https://registry.npmjs.org/-/v1/search?text={enc}&size=12");
            let val = curl_json(&url)?;
            let mut items = Vec::new();
            if let Some(arr) = val.get("objects").and_then(|v| v.as_array()) {
                for obj in arr {
                    let pkg = &obj["package"];
                    let name = pkg.get("name").and_then(|v| v.as_str()).unwrap_or_default();
                    let desc = pkg.get("description").and_then(|v| v.as_str()).unwrap_or("");
                    let short = name.rsplit('/').next().unwrap_or(name).to_string();
                    items.push(RemoteRegistryItem {
                        id: format!("npm-{}", name.replace(['@', '/'], "-").trim_matches('-')),
                        name: short,
                        kind: "mcp".to_string(),
                        description: desc.trim().to_string(),
                        package: name.to_string(),
                        command: "npx".to_string(),
                        args: vec!["-y".into(), name.to_string()],
                        url: pkg["links"]["npm"].as_str().map(str::to_string),
                        source: "npm".to_string(),
                    });
                }
            }
            Ok(items)
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct TeamManifest {
    #[serde(default)]
    pub mcps: BTreeMap<String, McpServer>,
    #[serde(default)]
    pub rules: Vec<RuleEntry>,
    #[serde(default)]
    pub sdks: Vec<SdkEntry>,
    #[serde(default)]
    pub guardrails: GuardrailsConfig,
}

fn team_manifest_path(project_dir: &Path) -> PathBuf {
    project_dir.join(".specbox.toml")
}

/// Exports a sanitized, git-safe `.specbox.toml` team manifest into `project_dir`.
pub fn export_team_manifest(store: &Store, project_dir: &Path) -> Result<PathBuf> {
    let mcps = store
        .load_mcps()?
        .servers
        .into_iter()
        .map(|(k, v)| (k, mask_mcp_secrets(&v)))
        .collect();
    let manifest = TeamManifest {
        mcps,
        rules: store.list_rules()?,
        sdks: load_sdks(store)?.sdks,
        guardrails: load_guardrails(store)?,
    };
    let path = team_manifest_path(project_dir);
    fs::write(&path, toml::to_string_pretty(&manifest)?)?;
    Ok(path)
}

/// Imports a `.specbox.toml` team manifest from `project_dir` into the local SpecBox store.
pub fn import_team_manifest(store: &Store, project_dir: &Path) -> Result<usize> {
    let path = team_manifest_path(project_dir);
    if !path.exists() {
        return Err(SpecBoxError::NotFound(format!(
            "Team manifest '{}'",
            path.display()
        )));
    }
    let raw = fs::read_to_string(&path)?;
    let manifest: TeamManifest = toml::from_str(&raw)?;
    let mut count = 0usize;
    for (name, srv) in manifest.mcps {
        store.upsert_mcp(&name, srv)?;
        count += 1;
    }
    for rule in manifest.rules {
        store.upsert_rule(&rule.name, &rule.content)?;
        count += 1;
    }
    for sdk in manifest.sdks {
        upsert_sdk(store, sdk)?;
        count += 1;
    }
    save_guardrails(store, &manifest.guardrails)?;
    Ok(count)
}
