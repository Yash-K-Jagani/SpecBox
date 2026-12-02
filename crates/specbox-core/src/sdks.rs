use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{Result, SpecBoxError};
use crate::store::Store;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum SdkLanguage {
    #[default]
    TypeScript,
    Python,
    Rust,
    Go,
    Other,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SdkEntry {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub language: SdkLanguage,
    pub package: String,
    pub version: Option<String>,
    pub docs_url: Option<String>,
    pub env_key: Option<String>,
    pub notes: Option<String>,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SdkStore {
    #[serde(default)]
    pub sdks: Vec<SdkEntry>,
}

fn sdks_path(store: &Store) -> PathBuf {
    store.root().join("sdks.toml")
}

pub fn load_sdks(store: &Store) -> Result<SdkStore> {
    let path = sdks_path(store);
    if !path.exists() {
        return Ok(SdkStore::default());
    }
    let raw = fs::read_to_string(path)?;
    Ok(toml::from_str(&raw)?)
}

pub fn save_sdks(store: &Store, data: &SdkStore) -> Result<()> {
    let raw = toml::to_string_pretty(data)?;
    fs::write(sdks_path(store), raw)?;
    Ok(())
}

pub fn upsert_sdk(store: &Store, sdk: SdkEntry) -> Result<()> {
    let mut data = load_sdks(store)?;
    if let Some(existing) = data.sdks.iter_mut().find(|s| s.id == sdk.id) {
        *existing = sdk;
    } else {
        data.sdks.push(sdk);
    }
    save_sdks(store, &data)
}

pub fn remove_sdk(store: &Store, id: &str) -> Result<()> {
    let mut data = load_sdks(store)?;
    let before = data.sdks.len();
    data.sdks.retain(|s| s.id != id);
    if data.sdks.len() == before {
        return Err(SpecBoxError::NotFound(format!("SDK '{id}'")));
    }
    save_sdks(store, &data)
}

/// Scans a project directory (`package.json`, `Cargo.toml`, `pyproject.toml`, `requirements.txt`)
/// for known AI/MCP SDK dependencies.
pub fn detect_workspace_sdks(project_dir: &Path) -> Vec<SdkEntry> {
    let mut found = Vec::new();

    if let Ok(raw) = fs::read_to_string(project_dir.join("package.json")) {
        let known_js = [
            ("@modelcontextprotocol/sdk", "MCP TypeScript SDK", None),
            ("openai", "OpenAI JS/TS SDK", Some("OPENAI_API_KEY")),
            ("@anthropic-ai/sdk", "Anthropic TypeScript SDK", Some("ANTHROPIC_API_KEY")),
            ("@google/genai", "Google GenAI SDK", Some("GEMINI_API_KEY")),
            ("ai", "Vercel AI SDK", None),
        ];
        for (pkg, name, env_key) in known_js {
            if raw.contains(pkg) {
                found.push(SdkEntry {
                    id: pkg.replace(['@', '/'], "-").trim_matches('-').to_string(),
                    name: name.to_string(),
                    language: SdkLanguage::TypeScript,
                    package: pkg.to_string(),
                    version: None,
                    docs_url: None,
                    env_key: env_key.map(str::to_string),
                    notes: Some("Detected in package.json".to_string()),
                    enabled: true,
                });
            }
        }
    }

    if let Ok(raw) = fs::read_to_string(project_dir.join("Cargo.toml")) {
        for (pkg, name) in [("rmcp", "Rust MCP SDK"), ("async-openai", "Rust OpenAI SDK")] {
            if raw.contains(pkg) {
                found.push(SdkEntry {
                    id: format!("rust-{pkg}"),
                    name: name.to_string(),
                    language: SdkLanguage::Rust,
                    package: pkg.to_string(),
                    version: None,
                    docs_url: None,
                    env_key: None,
                    notes: Some("Detected in Cargo.toml".to_string()),
                    enabled: true,
                });
            }
        }
    }

    let py_raw = fs::read_to_string(project_dir.join("pyproject.toml"))
        .ok()
        .or_else(|| fs::read_to_string(project_dir.join("requirements.txt")).ok());
    if let Some(raw) = py_raw {
        for (pkg, name, env_key) in [
            ("mcp", "MCP Python SDK", None),
            ("openai", "OpenAI Python SDK", Some("OPENAI_API_KEY")),
            ("anthropic", "Anthropic Python SDK", Some("ANTHROPIC_API_KEY")),
            ("google-genai", "Google GenAI Python SDK", Some("GEMINI_API_KEY")),
        ] {
            if raw.contains(pkg) {
                found.push(SdkEntry {
                    id: format!("py-{pkg}"),
                    name: name.to_string(),
                    language: SdkLanguage::Python,
                    package: pkg.to_string(),
                    version: None,
                    docs_url: None,
                    env_key: env_key.map(str::to_string),
                    notes: Some("Detected in Python project".to_string()),
                    enabled: true,
                });
            }
        }
    }

    found
}
