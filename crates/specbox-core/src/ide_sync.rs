use serde::Serialize;
use std::fs;
use std::path::Path;

use crate::error::Result;
use crate::process_util::hidden_command;

#[derive(Debug, Clone, Serialize)]
pub struct IdeExtensionReport {
    pub editor: String,
    pub available: bool,
    pub extensions: Vec<String>,
}

/// Lists installed extensions for VS Code, Cursor, and Windsurf in parallel.
pub fn detect_ide_extensions() -> Vec<IdeExtensionReport> {
    let editors = [("VS Code", "code"), ("Cursor", "cursor"), ("Windsurf", "windsurf")];
    std::thread::scope(|s| {
        let handles: Vec<_> = editors
            .iter()
            .map(|&(name, bin)| {
                s.spawn(move || {
                    let cmd_bin = if cfg!(windows) {
                        format!("{bin}.cmd")
                    } else {
                        bin.to_string()
                    };
                    match hidden_command(&cmd_bin).arg("--list-extensions").output() {
                        Ok(o) if o.status.success() => {
                            let exts: Vec<String> = String::from_utf8_lossy(&o.stdout)
                                .lines()
                                .map(|l| l.trim().to_string())
                                .filter(|l| !l.is_empty())
                                .collect();
                            IdeExtensionReport {
                                editor: name.to_string(),
                                available: true,
                                extensions: exts,
                            }
                        }
                        _ => IdeExtensionReport {
                            editor: name.to_string(),
                            available: false,
                            extensions: Vec::new(),
                        },
                    }
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    })
}

/// Ensures recommended AI/SpecBox safety patterns exist in `<project_dir>/.gitignore`.
pub fn ensure_ai_gitignore(project_dir: &Path) -> Result<usize> {
    let path = project_dir.join(".gitignore");
    let existing = fs::read_to_string(&path).unwrap_or_default();
    let patterns = [
        ".env",
        ".env.local",
        ".worktrees/",
        ".specbox.local.toml",
    ];
    let mut additions = Vec::new();
    for p in patterns {
        if !existing.lines().any(|l| l.trim() == p) {
            additions.push(p);
        }
    }
    if !additions.is_empty() {
        let mut next = existing;
        if !next.is_empty() && !next.ends_with('\n') {
            next.push('\n');
        }
        next.push_str("\n# AI & SpecBox local files\n");
        for p in &additions {
            next.push_str(p);
            next.push('\n');
        }
        fs::write(&path, next)?;
    }
    Ok(additions.len())
}
