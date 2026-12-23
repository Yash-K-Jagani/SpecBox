use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{Result, SpecBoxError};
use crate::sdks::detect_workspace_sdks;
use crate::store::Store;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "kebab-case")]
pub enum HookEvent {
    PreToolCall,
    PostToolCall,
    GuardrailDeny,
    PostSync,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HookRule {
    pub id: String,
    pub event: HookEvent,
    pub command: String,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
struct HookStore {
    #[serde(default)]
    hooks: Vec<HookRule>,
}

fn hooks_path(store: &Store) -> PathBuf {
    store.root().join("hooks.toml")
}

pub fn load_hooks(store: &Store) -> Result<Vec<HookRule>> {
    let path = hooks_path(store);
    if !path.exists() {
        return Ok(Vec::new());
    }
    let raw = fs::read_to_string(path)?;
    let parsed: HookStore = toml::from_str(&raw)?;
    Ok(parsed.hooks)
}

pub fn save_hook(store: &Store, hook: HookRule) -> Result<()> {
    let mut hooks = load_hooks(store)?;
    if let Some(existing) = hooks.iter_mut().find(|h| h.id == hook.id) {
        *existing = hook;
    } else {
        hooks.push(hook);
    }
    fs::write(hooks_path(store), toml::to_string_pretty(&HookStore { hooks })?)?;
    Ok(())
}

pub fn remove_hook(store: &Store, id: &str) -> Result<()> {
    let mut hooks = load_hooks(store)?;
    let before = hooks.len();
    hooks.retain(|h| h.id != id);
    if hooks.len() == before {
        return Err(SpecBoxError::NotFound(format!("hook '{id}'")));
    }
    fs::write(hooks_path(store), toml::to_string_pretty(&HookStore { hooks })?)?;
    Ok(())
}

pub fn run_hooks(store: &Store, event: HookEvent, env_vars: &[(&str, &str)]) -> Result<Vec<String>> {
    let hooks = load_hooks(store)?;
    let mut outputs = Vec::new();
    for h in hooks.into_iter().filter(|h| h.enabled && h.event == event) {
        let mut cmd = if cfg!(windows) {
            let mut c = crate::process_util::hidden_command("cmd");
            c.args(["/C", &h.command]);
            c
        } else {
            let mut c = crate::process_util::hidden_command("sh");
            c.args(["-c", &h.command]);
            c
        };
        for &(k, v) in env_vars {
            cmd.env(k, v);
        }
        if let Ok(out) = cmd.output() {
            let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
            outputs.push(if text.is_empty() {
                format!("{}: exit={}", h.id, out.status.success())
            } else {
                format!("{}: {text}", h.id)
            });
        }
    }
    Ok(outputs)
}

/// Detects the dominant programming language / stack of `project_dir` and switches
/// the active SpecBox profile if a matching profile exists.
pub fn auto_switch_profile(store: &Store, project_dir: &Path) -> Result<Option<String>> {
    let profiles = store.list_profiles()?;
    let sdks = detect_workspace_sdks(project_dir);
    let mut candidates: Vec<String> = Vec::new();

    if project_dir.join("Cargo.toml").exists() {
        candidates.push("rust".to_string());
    }
    if project_dir.join("package.json").exists() {
        candidates.push("typescript".to_string());
        candidates.push("frontend".to_string());
    }
    if project_dir.join("pyproject.toml").exists() || project_dir.join("requirements.txt").exists() {
        candidates.push("python".to_string());
    }
    if project_dir.join("go.mod").exists() {
        candidates.push("go".to_string());
    }
    for s in sdks {
        candidates.push(s.language.label().to_ascii_lowercase());
    }

    for cand in candidates {
        if let Some(p) = profiles.iter().find(|p| p.name.eq_ignore_ascii_case(&cand)) {
            let mut cfg = store.load_config()?;
            if cfg.active_profile != p.name {
                cfg.active_profile = p.name.clone();
                store.save_config(&cfg)?;
            }
            return Ok(Some(p.name.clone()));
        }
    }

    Ok(None)
}
