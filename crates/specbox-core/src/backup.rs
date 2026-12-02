use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::error::{Result, SpecBoxError};
use crate::store::Store;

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
    let out = Command::new("git").current_dir(cwd).args(args).output()?;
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

    let out = Command::new("git")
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
