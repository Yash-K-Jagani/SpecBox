use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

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

fn find_on_path(bin: &str) -> Option<String> {
    let path_var = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path_var) {
        #[cfg(windows)]
        {
            for ext in ["exe", "cmd", "bat"] {
                let with_ext = dir.join(format!("{bin}.{ext}"));
                if with_ext.is_file() {
                    return Some(with_ext.display().to_string());
                }
            }
        }
        let candidate = dir.join(bin);
        if candidate.is_file() {
            return Some(candidate.display().to_string());
        }
    }
    None
}

fn env_cache() -> &'static std::sync::Mutex<Option<(std::time::Instant, EnvDiscoveryReport)>> {
    static CACHE: std::sync::OnceLock<
        std::sync::Mutex<Option<(std::time::Instant, EnvDiscoveryReport)>>,
    > = std::sync::OnceLock::new();
    CACHE.get_or_init(|| std::sync::Mutex::new(None))
}

/// Returns cached runtime & sandbox discovery (30s TTL) for instant warm calls.
pub fn detect_environments() -> EnvDiscoveryReport {
    if let Ok(guard) = env_cache().lock() {
        if let Some((ts, rep)) = guard.as_ref() {
            if ts.elapsed().as_secs() < 30 {
                return rep.clone();
            }
        }
    }
    let rep = detect_environments_fresh();
    if let Ok(mut guard) = env_cache().lock() {
        *guard = Some((std::time::Instant::now(), rep.clone()));
    }
    rep
}

/// Probes installed dev runtimes & programming language toolchains
/// and discovers local Docker containers / WSL distros (fast PATH pre-check + Windows `.cmd` support).
pub fn detect_environments_fresh() -> EnvDiscoveryReport {
    let checks = [
        ("git", &["--version"][..]),
        ("node", &["--version"][..]),
        ("npm", &["--version"][..]),
        ("npx", &["--version"][..]),
        ("pnpm", &["--version"][..]),
        ("bun", &["--version"][..]),
        ("deno", &["--version"][..]),
        ("python", &["--version"][..]),
        ("uv", &["--version"][..]),
        ("uvx", &["--version"][..]),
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

    let mut runtimes: Vec<DetectedRuntime> = Vec::new();
    let mut discovered_sandboxes = Vec::new();

    std::thread::scope(|scope| {
        let handles: Vec<_> = checks
            .iter()
            .map(|&(bin, args)| {
                scope.spawn(move || {
                    let Some(resolved) = find_on_path(bin) else {
                        return DetectedRuntime {
                            name: bin.to_string(),
                            available: false,
                            version: None,
                        };
                    };
                    let out = crate::process_util::hidden_command(&resolved).args(args).output();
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

        let docker_handle = scope.spawn(|| {
            let mut found = Vec::new();
            if let Ok(out) = crate::process_util::hidden_command("docker")
                .args(["ps", "-a", "--format", "{{.Names}}\t{{.Image}}\t{{.Status}}"])
                .output()
            {
                if out.status.success() {
                    for line in String::from_utf8_lossy(&out.stdout).lines() {
                        let parts: Vec<&str> = line.split('\t').collect();
                        if parts.len() >= 2 && !parts[0].trim().is_empty() {
                            let cname = parts[0].trim();
                            found.push(SandboxEnv {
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
            found
        });

        let wsl_handle = scope.spawn(|| {
            let mut found = Vec::new();
            #[cfg(target_os = "windows")]
            if let Ok(out) = crate::process_util::hidden_command("wsl").args(["-l", "-q"]).output() {
                if out.status.success() {
                    let raw = decode_wsl_output(&out.stdout);
                    for line in raw.lines() {
                        let distro = line.trim().trim_matches('\0');
                        if !distro.is_empty() {
                            found.push(SandboxEnv {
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
            found
        });

        runtimes = handles.into_iter().map(|h| h.join().unwrap()).collect();
        discovered_sandboxes.extend(docker_handle.join().unwrap());
        discovered_sandboxes.extend(wsl_handle.join().unwrap());
    });
    runtimes.sort_by(|a, b| a.name.cmp(&b.name));

    EnvDiscoveryReport {
        runtimes,
        discovered_sandboxes,
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct SandboxActionResult {
    pub ok: bool,
    pub action: String,
    pub output: String,
}

fn run_cmd_capture(bin: &str, args: &[&str], cwd: Option<&str>) -> SandboxActionResult {
    let mut cmd = crate::process_util::hidden_command(bin);
    cmd.args(args);
    if let Some(dir) = cwd.filter(|d| !d.trim().is_empty()) {
        cmd.current_dir(dir);
    }
    match cmd.output() {
        Ok(o) => {
            let stdout = String::from_utf8_lossy(&o.stdout).trim().to_string();
            let stderr = String::from_utf8_lossy(&o.stderr).trim().to_string();
            let combined = match (stdout.is_empty(), stderr.is_empty()) {
                (false, false) => format!("{stdout}\n{stderr}"),
                (false, true) => stdout,
                (true, false) => stderr,
                (true, true) => if o.status.success() { "ok".into() } else { "failed".into() },
            };
            SandboxActionResult {
                ok: o.status.success(),
                action: format!("{bin} {}", args.join(" ")),
                output: combined,
            }
        }
        Err(e) => SandboxActionResult {
            ok: false,
            action: format!("{bin} {}", args.join(" ")),
            output: format!("Failed to execute `{bin}`: {e}"),
        },
    }
}

/// Executes a live lifecycle action (`status`, `start`, `stop`, `remove`, `exec`)
/// on a configured SpecBox sandbox (Docker, Git Worktree, WSL, or Local).
pub fn run_sandbox_action(
    store: &Store,
    id: &str,
    action: &str,
    command_arg: Option<&str>,
) -> Result<SandboxActionResult> {
    let envs = load_environments(store)?;
    let sb = envs
        .sandboxes
        .into_iter()
        .find(|s| s.id == id)
        .ok_or_else(|| SpecBoxError::NotFound(format!("sandbox '{id}'")))?;

    let container_name = format!("specbox-{}", sb.id.replace(|c: char| !c.is_ascii_alphanumeric() && c != '-' && c != '_', "-"));
    let target = sb.target.as_deref().unwrap_or("ubuntu:24.04");
    let path = sb.path.as_deref();

    let res = match (sb.kind, action) {
        (EnvKind::Docker | EnvKind::Devcontainer, "status") => {
            run_cmd_capture("docker", &["ps", "-a", "--filter", &format!("name={container_name}"), "--format", "{{.Names}}: {{.Status}}"], None)
        }
        (EnvKind::Docker | EnvKind::Devcontainer, "start") => {
            let start_existing = run_cmd_capture("docker", &["start", &container_name], None);
            if start_existing.ok {
                start_existing
            } else {
                let mut args = vec!["run", "-dit", "--name", &container_name];
                let mount_arg;
                if let Some(p) = path.filter(|p| !p.trim().is_empty()) {
                    mount_arg = format!("{p}:/workspace");
                    args.push("-v");
                    args.push(&mount_arg);
                    args.push("-w");
                    args.push("/workspace");
                }
                args.push(target);
                run_cmd_capture("docker", &args, None)
            }
        }
        (EnvKind::Docker | EnvKind::Devcontainer, "stop") => {
            run_cmd_capture("docker", &["stop", &container_name], None)
        }
        (EnvKind::Docker | EnvKind::Devcontainer, "remove") => {
            run_cmd_capture("docker", &["rm", "-f", &container_name], None)
        }
        (EnvKind::Docker | EnvKind::Devcontainer, "exec") => {
            let c = command_arg.unwrap_or("uname -a");
            run_cmd_capture("docker", &["exec", &container_name, "sh", "-c", c], None)
        }
        (EnvKind::Worktree, "status") => {
            run_cmd_capture("git", &["worktree", "list"], path)
        }
        (EnvKind::Worktree, "start") => {
            let wt_path = path.unwrap_or(".worktrees/sandbox");
            run_cmd_capture("git", &["worktree", "add", wt_path], None)
        }
        (EnvKind::Worktree, "remove") => {
            let wt_path = path.unwrap_or(".worktrees/sandbox");
            run_cmd_capture("git", &["worktree", "remove", wt_path, "--force"], None)
        }
        (EnvKind::Wsl, "status") => {
            run_cmd_capture("wsl", &["-l", "-v"], None)
        }
        (EnvKind::Wsl, "exec" | "start") => {
            let c = command_arg.unwrap_or("uname -a");
            run_cmd_capture("wsl", &["-d", target, "--", "sh", "-c", c], None)
        }
        (_, "exec") => {
            let c = command_arg.unwrap_or("echo SpecBox sandbox ready");
            if cfg!(windows) {
                run_cmd_capture("cmd", &["/C", c], path)
            } else {
                run_cmd_capture("sh", &["-c", c], path)
            }
        }
        _ => SandboxActionResult {
            ok: false,
            action: action.to_string(),
            output: format!("Unsupported action '{action}' for sandbox kind '{:?}'", sb.kind),
        },
    };

    Ok(res)
}

#[cfg(target_os = "windows")]
fn decode_wsl_output(bytes: &[u8]) -> String {
    if bytes.len() >= 2 && bytes[1] == 0 {
        let u16s: Vec<u16> = bytes
            .as_chunks::<2>().0.iter()
            .map(|c| u16::from_le_bytes([c[0], c[1]]))
            .collect();
        String::from_utf16_lossy(&u16s)
    } else {
        String::from_utf8_lossy(bytes).to_string()
    }
}
