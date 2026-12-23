use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::environments::{load_environments, upsert_sandbox, SandboxEnv};
use crate::error::{Result, SpecBoxError};
use crate::models::{McpServer, MemoryEntry, Profile, RuleEntry};
use crate::sdks::{load_sdks, upsert_sdk, SdkEntry};
use crate::security::mask_mcp_secrets;
use crate::store::Store;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PortableBundle {
    pub version: String,
    pub mcps: BTreeMap<String, McpServer>,
    pub skills: BTreeMap<String, String>,
    pub rules: Vec<RuleEntry>,
    pub memories: Vec<MemoryEntry>,
    pub profiles: Vec<Profile>,
    pub sandboxes: Vec<SandboxEnv>,
    pub sdks: Vec<SdkEntry>,
}

/// Exports the entire SpecBox configuration (with raw MCP secrets redacted) as a portable JSON bundle.
pub fn export_bundle(store: &Store) -> Result<PortableBundle> {
    let mcps = store
        .load_mcps()?
        .servers
        .into_iter()
        .map(|(k, v)| (k, mask_mcp_secrets(&v)))
        .collect();
    let mut skills = BTreeMap::new();
    for s in store.list_skills()? {
        if let Ok(content) = store.read_skill_content(&s.name) {
            skills.insert(s.name, content);
        }
    }
    Ok(PortableBundle {
        version: env!("CARGO_PKG_VERSION").to_string(),
        mcps,
        skills,
        rules: store.list_rules()?,
        memories: store.load_memories()?.entries,
        profiles: store.list_profiles()?,
        sandboxes: load_environments(store)?.sandboxes,
        sdks: load_sdks(store)?.sdks,
    })
}

/// Imports items from a `PortableBundle` into `store` (merging non-destructively).
pub fn import_bundle(store: &Store, bundle: PortableBundle) -> Result<usize> {
    let mut count = 0usize;
    for (name, srv) in bundle.mcps {
        store.upsert_mcp(&name, srv)?;
        count += 1;
    }
    for (name, content) in bundle.skills {
        if store.skills_dir().join(&name).exists() {
            store.write_skill_content(&name, &content)?;
        } else {
            store.create_skill_template(&name, None)?;
            store.write_skill_content(&name, &content)?;
        }
        count += 1;
    }
    for r in bundle.rules {
        store.upsert_rule(&r.name, &r.content)?;
        count += 1;
    }
    let existing_mem = store.load_memories()?.entries;
    for m in bundle.memories {
        if !existing_mem.iter().any(|e| e.title == m.title && e.content == m.content) {
            store.add_memory(m.title, m.content, m.scope, m.project, m.tags)?;
            count += 1;
        }
    }
    for p in bundle.profiles {
        store.save_profile(&p)?;
        count += 1;
    }
    for sb in bundle.sandboxes {
        upsert_sandbox(store, sb)?;
        count += 1;
    }
    for sdk in bundle.sdks {
        upsert_sdk(store, sdk)?;
        count += 1;
    }
    Ok(count)
}

#[derive(Debug, Clone, Serialize)]
pub struct BackupStatus {
    pub initialized: bool,
    pub remote_url: Option<String>,
    pub dirty_files: usize,
}

pub fn backup_status(store: &Store) -> Result<BackupStatus> {
    let root = store.root();
    if !root.join(".git").exists() {
        return Ok(BackupStatus {
            initialized: false,
            remote_url: None,
            dirty_files: 0,
        });
    }
    let remote_url = run_git(root, &["remote", "get-url", "origin"])
        .ok()
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());
    let dirty_files = run_git(root, &["status", "--porcelain"])
        .map(|s| s.lines().filter(|l| !l.trim().is_empty()).count())
        .unwrap_or(0);
    Ok(BackupStatus {
        initialized: true,
        remote_url,
        dirty_files,
    })
}

fn run_git(cwd: &Path, args: &[&str]) -> Result<String> {
    let out = crate::process_util::hidden_command("git").current_dir(cwd).args(args).output()?;
    if !out.status.success() {
        let stderr = String::from_utf8_lossy(&out.stderr);
        let stdout = String::from_utf8_lossy(&out.stdout);
        return Err(SpecBoxError::InvalidConfig(format!(
            "git {} failed: {} {}",
            args.join(" "),
            stdout.trim(),
            stderr.trim()
        )));
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

/// Initializes `~/.specbox/` as a Git repository with `.gitignore` and `origin` remote.
pub fn backup_init(store: &Store, remote_url: &str) -> Result<()> {
    let root = store.root();
    let gitignore = root.join(".gitignore");
    if !gitignore.exists() {
        fs::write(&gitignore, "state.json\n")?;
    }
    if !root.join(".git").exists() {
        run_git(root, &["init"])?;
    }
    let remotes = run_git(root, &["remote"])?;
    if remotes.lines().any(|r| r.trim() == "origin") {
        run_git(root, &["remote", "set-url", "origin", remote_url])?;
    } else {
        run_git(root, &["remote", "add", "origin", remote_url])?;
    }
    Ok(())
}

/// Commits local changes in `~/.specbox/` and pushes to `origin`.
pub fn backup_push(store: &Store, message: Option<&str>) -> Result<String> {
    let root = store.root();
    if !root.join(".git").exists() {
        return Err(SpecBoxError::InvalidConfig(
            "backup not initialized. Run `specbox backup init <remote-url>` first".into(),
        ));
    }
    run_git(root, &["add", "-A"])?;
    let status = run_git(root, &["status", "--porcelain"])?;
    if !status.trim().is_empty() {
        let msg = message.unwrap_or("specbox: sync backup");
        run_git(root, &["commit", "-m", msg])?;
    }
    run_git(root, &["push", "-u", "origin", "HEAD"])
}

/// Pulls latest changes from `origin` into `~/.specbox/`.
pub fn backup_pull(store: &Store) -> Result<String> {
    let root = store.root();
    if !root.join(".git").exists() {
        return Err(SpecBoxError::InvalidConfig(
            "backup not initialized. Run `specbox backup init <remote-url>` first".into(),
        ));
    }
    run_git(root, &["pull", "--rebase"])
}

/// Installs a skill directory from a Git repository URL (with optional subpath).
pub fn install_skill_from_git(
    store: &Store,
    repo_url: &str,
    subpath: Option<&str>,
    name: Option<&str>,
) -> Result<(String, PathBuf)> {
    let tmp = tempfile::tempdir()?;
    let clone_dir = tmp.path().join("repo");
    let clone_str = clone_dir.to_string_lossy().to_string();

    let out = crate::process_util::hidden_command("git")
        .args(["clone", "--depth", "1", repo_url, &clone_str])
        .output()?;
    if !out.status.success() {
        return Err(SpecBoxError::InvalidConfig(format!(
            "git clone failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        )));
    }

    let skill_src = match subpath {
        Some(sub) => clone_dir.join(sub),
        None => clone_dir.clone(),
    };
    if !skill_src.join("SKILL.md").exists() {
        return Err(SpecBoxError::InvalidConfig(format!(
            "no SKILL.md found at {}",
            skill_src.display()
        )));
    }

    let derived_name = name
        .map(str::to_string)
        .or_else(|| {
            subpath
                .and_then(|s| Path::new(s).file_name())
                .and_then(|n| n.to_str())
                .map(str::to_string)
        })
        .or_else(|| {
            repo_url
                .trim_end_matches('/')
                .trim_end_matches(".git")
                .rsplit('/')
                .next()
                .map(str::to_string)
        })
        .unwrap_or_else(|| "imported-skill".to_string());

    // Remove .git before copying so we don't copy repository history into ~/.specbox/skills/
    let git_dir = skill_src.join(".git");
    if git_dir.exists() {
        let _ = fs::remove_dir_all(git_dir);
    }

    let dest = store.add_skill_from_dir(&derived_name, &skill_src)?;
    Ok((derived_name, dest))
}

/// Downloads and installs a skill (`SKILL.md`) via `npx` (e.g. `owner/repo` via `npx -y skills add`
/// or an npm package via `npm pack` + extraction) into the central SpecBox skills folder.
pub fn install_skill_from_npx(
    store: &Store,
    package: &str,
    name: Option<&str>,
) -> Result<(String, PathBuf)> {
    let pkg = package.trim();
    if pkg.is_empty() {
        return Err(SpecBoxError::InvalidConfig("Package name cannot be empty".into()));
    }

    let tmp = tempfile::TempDir::new()?;
    let work_dir = tmp.path();

    // 1. Try `npx -y skills add <pkg> -y` when it looks like a GitHub/skills slug (`owner/repo`)
    //    or try `npm pack` + `tar -xf` for npm packages, falling back to `npx -y <pkg>`.
    let is_owner_repo = pkg.contains('/') && !pkg.starts_with('@') && !pkg.contains(' ');
    if is_owner_repo {
        let _ = crate::process_util::hidden_command(if cfg!(windows) { "npx.cmd" } else { "npx" })
            .current_dir(work_dir)
            .args(["-y", "skills", "add", pkg, "-y"])
            .output();
    } else {
        let npm_bin = if cfg!(windows) { "npm.cmd" } else { "npm" };
        let pack_out = crate::process_util::hidden_command(npm_bin)
            .current_dir(work_dir)
            .args(["pack", pkg])
            .output();
        if let Ok(o) = pack_out {
            if o.status.success() {
                let tgz = String::from_utf8_lossy(&o.stdout)
                    .lines()
                    .last()
                    .unwrap_or("")
                    .trim()
                    .to_string();
                if !tgz.is_empty() {
                    let _ = crate::process_util::hidden_command("tar")
                        .current_dir(work_dir)
                        .args(["-xzf", &tgz])
                        .output();
                }
            }
        }
        if !find_skill_dirs(work_dir).is_empty() {
            // already extracted
        } else {
            let npx_bin = if cfg!(windows) { "npx.cmd" } else { "npx" };
            let _ = crate::process_util::hidden_command(npx_bin)
                .current_dir(work_dir)
                .args(["-y", pkg])
                .output();
        }
    }

    let skill_dirs = find_skill_dirs(work_dir);
    let skill_src = skill_dirs.into_iter().next().ok_or_else(|| {
        SpecBoxError::InvalidConfig(format!(
            "No SKILL.md found after running npx/npm for '{pkg}'"
        ))
    })?;

    let derived_name = name
        .map(str::to_string)
        .or_else(|| {
            skill_src
                .file_name()
                .and_then(|n| n.to_str())
                .filter(|n| *n != "package")
                .map(str::to_string)
        })
        .unwrap_or_else(|| {
            pkg.rsplit('/')
                .next()
                .unwrap_or("npx-skill")
                .trim_start_matches('@')
                .to_string()
        });

    let dest = store.add_skill_from_dir(&derived_name, &skill_src)?;
    Ok((derived_name, dest))
}

fn find_skill_dirs(root: &Path) -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    for entry in walkdir::WalkDir::new(root).max_depth(5).into_iter().flatten() {
        if entry.file_name() == "SKILL.md" {
            if let Some(parent) = entry.path().parent() {
                dirs.push(parent.to_path_buf());
            }
        }
    }
    dirs
}

/// Shareable single-profile starter pack (`.specbox-pack.json`) containing only the
/// MCPs, Skills, and Rules referenced by one profile (with secrets masked).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StarterPack {
    pub version: String,
    pub profile: Profile,
    pub mcps: BTreeMap<String, McpServer>,
    pub skills: BTreeMap<String, String>,
    pub rules: Vec<RuleEntry>,
}

pub fn export_starter_pack(store: &Store, profile_name: &str) -> Result<StarterPack> {
    let profiles = store.list_profiles()?;
    let profile = profiles
        .into_iter()
        .find(|p| p.name == profile_name)
        .ok_or_else(|| SpecBoxError::NotFound(format!("profile '{profile_name}'")))?;

    let all_mcps = store.load_mcps()?.servers;
    let mcps: BTreeMap<String, McpServer> = all_mcps
        .into_iter()
        .filter(|(name, _)| profile.mcps.as_ref().map_or(true, |list| list.contains(name)))
        .map(|(k, v)| (k, mask_mcp_secrets(&v)))
        .collect();

    let mut skills = BTreeMap::new();
    for s in store.list_skills()? {
        if profile.skills.as_ref().map_or(true, |list| list.contains(&s.name)) {
            if let Ok(content) = store.read_skill_content(&s.name) {
                skills.insert(s.name, content);
            }
        }
    }

    let rules: Vec<RuleEntry> = store
        .list_rules()?
        .into_iter()
        .filter(|r| profile.rules.as_ref().map_or(true, |list| list.contains(&r.name)))
        .collect();

    Ok(StarterPack {
        version: env!("CARGO_PKG_VERSION").to_string(),
        profile,
        mcps,
        skills,
        rules,
    })
}

pub fn import_starter_pack(store: &Store, pack: StarterPack) -> Result<usize> {
    let mut count = 0usize;
    for (name, srv) in pack.mcps {
        store.upsert_mcp(&name, srv)?;
        count += 1;
    }
    for (name, content) in pack.skills {
        if store.skills_dir().join(&name).exists() {
            store.write_skill_content(&name, &content)?;
        } else {
            store.create_skill_template(&name, None)?;
            store.write_skill_content(&name, &content)?;
        }
        count += 1;
    }
    for r in pack.rules {
        store.upsert_rule(&r.name, &r.content)?;
        count += 1;
    }
    store.save_profile(&pack.profile)?;
    count += 1;
    Ok(count)
}
