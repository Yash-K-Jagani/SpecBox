use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;
use std::process::Command;

use crate::error::{Result, SpecBoxError};
use crate::store::Store;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum EnvKind {
    #[default]
    Local,
    Docker,
    Wsl,
    Worktree,
    Devcontainer,
    Custom,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SandboxEnv {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub kind: EnvKind,
    pub path: Option<String>,
    /// Container image, WSL distro, or runtime version
    pub target: Option<String>,
    pub notes: Option<String>,
    #[serde(default)]
    pub env: BTreeMap<String, String>,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct EnvironmentStore {
    #[serde(default)]
    pub sandboxes: Vec<SandboxEnv>,
}

#[derive(Debug, Clone, Serialize)]
pub struct DetectedRuntime {
    pub name: String,
    pub available: bool,
    pub version: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct EnvDiscoveryReport {
    pub runtimes: Vec<DetectedRuntime>,
    pub discovered_sandboxes: Vec<SandboxEnv>,
}

fn env_path(store: &Store) -> PathBuf {
    store.root().join("environments.toml")
}

pub fn load_environments(store: &Store) -> Result<EnvironmentStore> {
    let path = env_path(store);
    if !path.exists() {
        return Ok(EnvironmentStore::default());
    }
    let raw = fs::read_to_string(path)?;
    Ok(toml::from_str(&raw)?)
}

pub fn save_environments(store: &Store, data: &EnvironmentStore) -> Result<()> {
    let raw = toml::to_string_pretty(data)?;
    fs::write(env_path(store), raw)?;
    Ok(())
}

pub fn upsert_sandbox(store: &Store, sandbox: SandboxEnv) -> Result<()> {
    let mut data = load_environments(store)?;
    if let Some(existing) = data.sandboxes.iter_mut().find(|s| s.id == sandbox.id) {
        *existing = sandbox;
    } else {
        data.sandboxes.push(sandbox);
    }
    save_environments(store, &data)
}

pub fn remove_sandbox(store: &Store, id: &str) -> Result<()> {
    let mut data = load_environments(store)?;
    let before = data.sandboxes.len();
    data.sandboxes.retain(|s| s.id != id);
    if data.sandboxes.len() == before {
        return Err(SpecBoxError::NotFound(format!("sandbox '{id}'")));
    }
    save_environments(store, &data)
}

/// Detects installed dev runtimes & programming language toolchains
/// and discovers local Docker containers / WSL distros.
pub fn detect_environments() -> EnvDiscoveryReport {
    let checks = [
        ("git", &["--version"][..]),
        ("node", &["--version"][..]),
        ("npm", &["--version"][..]),
        ("bun", &["--version"][..]),
        ("deno", &["--version"][..]),
        ("python", &["--version"][..]),
        ("uv", &["--version"][..]),
        ("rustc", &["--version"][..]),
        ("cargo", &["--version"][..]),
        ("go", &["version"][..]),
        ("java", &["--version"][..]),
        ("mvn", &["--version"][..]),
        ("gradle", &["--version"][..]),
        ("dotnet", &["--version"][..]),
        ("gcc", &["--version"][..]),
        ("clang", &["--version"][..]),
        ("cmake", &["--version"][..]),
        ("ruby", &["--version"][..]),
        ("php", &["--version"][..]),
        ("swift", &["--version"][..]),
        ("kotlinc", &["-version"][..]),
        ("dart", &["--version"][..]),
        ("elixir", &["--version"][..]),
        ("zig", &["version"][..]),
        ("docker", &["--version"][..]),
        ("wsl", &["--version"][..]),
    ];

    let mut runtimes: Vec<DetectedRuntime> = std::thread::scope(|scope| {
        let handles: Vec<_> = checks
            .iter()
            .map(|&(bin, args)| {
                scope.spawn(move || {
                    let out = Command::new(bin).args(args).output();
                    match out {
                        Ok(o) if o.status.success() => {
                            let ver = String::from_utf8_lossy(&o.stdout)
                                .lines()
                                .next()
                                .unwrap_or("")
                                .trim()
                                .to_string();
                            DetectedRuntime {
                                name: bin.to_string(),
                                available: true,
                                version: if ver.is_empty() { None } else { Some(ver) },
                            }
                        }
                        _ => DetectedRuntime {
                            name: bin.to_string(),
                            available: false,
                            version: None,
                        },
                    }
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    runtimes.sort_by(|a, b| a.name.cmp(&b.name));

    let mut discovered_sandboxes = Vec::new();

    // Discover Docker containers if docker is available
    if let Ok(out) = Command::new("docker")
        .args(["ps", "-a", "--format", "{{.Names}}\t{{.Image}}\t{{.Status}}"])
        .output()
    {
        if out.status.success() {
            for line in String::from_utf8_lossy(&out.stdout).lines() {
                let parts: Vec<&str> = line.split('\t').collect();
                if parts.len() >= 2 && !parts[0].trim().is_empty() {
                    let cname = parts[0].trim();
                    discovered_sandboxes.push(SandboxEnv {
                        id: format!("docker-{cname}"),
                        name: cname.to_string(),
                        kind: EnvKind::Docker,
                        path: None,
                        target: Some(parts[1].trim().to_string()),
                        notes: parts.get(2).map(|s| s.trim().to_string()),
                        env: BTreeMap::new(),
                        enabled: true,
                    });
                }
            }
        }
    }

    // Discover WSL distros on Windows
    #[cfg(target_os = "windows")]
    if let Ok(out) = Command::new("wsl").args(["-l", "-q"]).output() {
        if out.status.success() {
            // wsl -l -q outputs UTF-16LE on Windows
            let raw = decode_wsl_output(&out.stdout);
            for line in raw.lines() {
                let distro = line.trim().trim_matches('\0');
                if !distro.is_empty() {
                    discovered_sandboxes.push(SandboxEnv {
                        id: format!("wsl-{}", distro.to_ascii_lowercase()),
                        name: distro.to_string(),
                        kind: EnvKind::Wsl,
                        path: None,
                        target: Some(distro.to_string()),
                        notes: Some("WSL2 distribution".to_string()),
                        env: BTreeMap::new(),
                        enabled: true,
                    });
                }
            }
        }
    }

    EnvDiscoveryReport {
        runtimes,
        discovered_sandboxes,
    }
}

#[cfg(target_os = "windows")]
fn decode_wsl_output(bytes: &[u8]) -> String {
    if bytes.len() >= 2 && bytes[1] == 0 {
        let u16s: Vec<u16> = bytes
            .chunks_exact(2)
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        String::from_utf16_lossy(&u16s)
    } else {
        String::from_utf8_lossy(bytes).to_string()
    }
}
