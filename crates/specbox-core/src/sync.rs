use chrono::Utc;
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use crate::adapters::{
    preview_managed_markdown_block, preview_target_mcps, read_target_mcps,
    write_managed_markdown_block, write_target_mcps, TargetSpec,
};
use crate::error::Result;
use crate::models::{
    McpServer, ResolvedBundle, SkillSyncMode, TargetId,
};
use crate::secrets::{get_secret, resolve_mcp_secrets};
use crate::store::{copy_dir_recursive, Store};

#[derive(Debug, Clone)]
pub struct TargetSyncSummary {
    pub target: TargetId,
    pub mcp_changed: bool,
    pub mcp_count: usize,
    pub skills_synced: usize,
    pub skills_removed: usize,
    pub instructions_changed: bool,
}

#[derive(Debug, Clone)]
pub struct SyncReport {
    pub profile_name: String,
    pub dry_run: bool,
    pub targets: Vec<TargetSyncSummary>,
}

#[derive(Debug, Clone)]
pub struct ImportReport {
    pub imported_mcps: Vec<(String, TargetId)>,
    pub imported_skills: Vec<(String, TargetId)>,
    pub skipped_existing: usize,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct FileDiff {
    pub target: String,
    pub kind: String,
    pub path: String,
    pub before: String,
    pub after: String,
    pub changed: bool,
}

#[derive(Debug, Clone, serde::Serialize)]
pub struct AgentStatus {
    pub id: TargetId,
    pub slug: String,
    pub display_name: String,
    pub enabled: bool,
    pub detected: bool,
    pub cli_installed: Option<bool>,
    pub mcp_config_path: String,
    pub skills_dir: Option<String>,
    pub instructions_file: Option<String>,
    pub current_mcp_count: usize,
}

#[derive(Debug, Clone)]
pub struct DoctorCheck {
    pub category: String,
    pub name: String,
    pub ok: bool,
    pub detail: String,
}

/// Syncs the resolved bundle from `store` to all enabled (or filtered) target clients.
pub fn sync_all(
    store: &Store,
    home_dir: &Path,
    project_dir: Option<&Path>,
    dry_run: bool,
    targets_filter: Option<&[TargetId]>,
) -> Result<SyncReport> {
    let cfg = store.load_config()?;
    let mut state = store.load_state()?;
    let bundle = store.resolve_bundle(project_dir)?;
    let markdown_block = render_instructions_block(&bundle);

    let targets: Vec<TargetId> = match targets_filter {
        Some(filter) if !filter.is_empty() => filter.to_vec(),
        _ => cfg.targets.clone(),
    };

    let mut summaries = Vec::new();

    for target_id in targets {
        let spec = TargetSpec::resolve(target_id, home_dir, &cfg)?;

        // 1. MCPs
        let desired_mcps: BTreeMap<String, McpServer> = bundle
            .mcps
            .iter()
            .filter(|(_, srv)| {
                srv.targets
                    .as_ref()
                    .map_or(true, |list| list.contains(&target_id))
            })
            .map(|(k, v)| (k.clone(), resolve_mcp_secrets(v)))
            .collect();

        let prev_mcps = state
            .managed_mcps
            .get(&target_id)
            .cloned()
            .unwrap_or_default();
        let mcp_changed = write_target_mcps(&spec, &desired_mcps, &prev_mcps, dry_run)?;
        if !dry_run {
            state
                .managed_mcps
                .insert(target_id, desired_mcps.keys().cloned().collect());
        }

        // 2. Skills
        let prev_skills = state
            .managed_skills
            .get(&target_id)
            .cloned()
            .unwrap_or_default();
        let (skills_synced, skills_removed) = if let Some(skills_dir) = &spec.skills_dir {
            sync_skills_dir(
                skills_dir,
                &bundle.skills,
                &prev_skills,
                cfg.skill_sync_mode,
                dry_run,
            )?
        } else {
            (0, 0)
        };
        if !dry_run {
            state.managed_skills.insert(
                target_id,
                bundle.skills.iter().map(|s| s.name.clone()).collect(),
            );
        }

        // 3. Rules & Memory (managed markdown block)
        let instructions_changed = if let Some(instr_path) = &spec.instructions_file {
            write_managed_markdown_block(instr_path, &markdown_block, dry_run)?
        } else {
            false
        };

        summaries.push(TargetSyncSummary {
            target: target_id,
            mcp_changed,
            mcp_count: desired_mcps.len(),
            skills_synced,
            skills_removed,
            instructions_changed,
        });
    }

    if !dry_run {
        state.last_sync = Some(Utc::now());
        store.save_state(&state)?;
    }

    Ok(SyncReport {
        profile_name: bundle.profile_name,
        dry_run,
        targets: summaries,
    })
}

/// Scans installed target clients and imports undiscovered MCPs and skills into `store`.
pub fn import_from_targets(store: &Store, home_dir: &Path) -> Result<ImportReport> {
    let cfg = store.load_config()?;
    let mut existing_mcps = store.load_mcps()?;
    let existing_skills: std::collections::HashSet<String> = store
        .list_skills()?
        .into_iter()
        .map(|s| s.name)
        .collect();

    let mut report = ImportReport {
        imported_mcps: Vec::new(),
        imported_skills: Vec::new(),
        skipped_existing: 0,
    };

    for &target_id in TargetId::all() {
        let spec = TargetSpec::resolve(target_id, home_dir, &cfg)?;

        if let Ok(target_mcps) = read_target_mcps(&spec) {
            for (name, srv) in target_mcps {
                if existing_mcps.servers.contains_key(&name) {
                    report.skipped_existing += 1;
                } else {
                    existing_mcps.servers.insert(name.clone(), srv);
                    report.imported_mcps.push((name, target_id));
                }
            }
        }

        if let Some(skills_dir) = &spec.skills_dir {
            if skills_dir.is_dir() {
                if let Ok(entries) = fs::read_dir(skills_dir) {
                    for entry in entries.flatten() {
                        let path = entry.path();
                        if !path.is_dir() {
                            continue;
                        }
                        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
                            continue;
                        };
                        if name.starts_with('.') {
                            continue;
                        }
                        if existing_skills.contains(name)
                            || report.imported_skills.iter().any(|(n, _)| n == name)
                        {
                            report.skipped_existing += 1;
                        } else if store.add_skill_from_dir(name, &path).is_ok() {
                            report.imported_skills.push((name.to_string(), target_id));
                        }
                    }
                }
            }
        }
    }

    if !report.imported_mcps.is_empty() {
        store.save_mcps(&existing_mcps)?;
    }

    Ok(report)
}

/// Runs diagnostic checks on targets and configured MCP commands.
pub fn doctor(store: &Store, home_dir: &Path) -> Result<Vec<DoctorCheck>> {
    let cfg = store.load_config()?;
    let mcps = store.load_mcps()?;
    let mut checks = Vec::new();

    for &target_id in &cfg.targets {
        let spec = TargetSpec::resolve(target_id, home_dir, &cfg)?;
        let detected = spec.is_detected();
        checks.push(DoctorCheck {
            category: "Target".to_string(),
            name: target_id.display_name().to_string(),
            ok: detected,
            detail: if detected {
                format!("config: {}", spec.mcp_config_path.display())
            } else {
                format!(
                    "not detected yet (will create {} on sync)",
                    spec.mcp_config_path.display()
                )
            },
        });
    }

    for (name, srv) in mcps.servers {
        if !srv.enabled {
            continue;
        }
        if let Some(cmd) = &srv.command {
            let found = command_exists(cmd);
            checks.push(DoctorCheck {
                category: "MCP".to_string(),
                name: name.clone(),
                ok: found,
                detail: if found {
                    format!("command `{cmd}` found")
                } else {
                    format!("command `{cmd}` not found in PATH")
                },
            });
        } else if let Some(url) = &srv.url {
            checks.push(DoctorCheck {
                category: "MCP".to_string(),
                name: name.clone(),
                ok: url.starts_with("http://") || url.starts_with("https://"),
                detail: format!("remote URL: {url}"),
            });
        }

        for val in srv.env.values().chain(srv.headers.values()) {
            if let Some(key) = val.strip_prefix("${secret:").and_then(|s| s.strip_suffix('}')) {
                let ok = get_secret(key).is_ok();
                checks.push(DoctorCheck {
                    category: "Secret".to_string(),
                    name: format!("{name}:{key}"),
                    ok,
                    detail: if ok {
                        format!("secret '{key}' present in OS keyring")
                    } else {
                        format!("secret '{key}' missing from OS keyring (`specbox secret set {key} ...`)")
                    },
                });
            }
        }
    }

    Ok(checks)
}

/// Inspects all supported AI agent tools, their detection status, CLI presence, and config paths.
pub fn inspect_agents(store: &Store, home_dir: &Path) -> Result<Vec<AgentStatus>> {
    let cfg = store.load_config()?;
    let mut out = Vec::new();

    for &id in TargetId::all() {
        let spec = TargetSpec::resolve(id, home_dir, &cfg)?;
        let current_mcp_count = read_target_mcps(&spec).map(|m| m.len()).unwrap_or(0);
        let cli_bin = match id {
            TargetId::ClaudeCode => Some("claude"),
            TargetId::OpenCode => Some("opencode"),
            TargetId::Codex => Some("codex"),
            TargetId::GeminiCli => Some("gemini"),
            TargetId::Cursor => Some("cursor"),
            _ => None,
        };
        let cli_installed = cli_bin.map(command_exists);

        out.push(AgentStatus {
            id,
            slug: id.as_str().to_string(),
            display_name: id.display_name().to_string(),
            enabled: cfg.targets.contains(&id),
            detected: spec.is_detected(),
            cli_installed,
            mcp_config_path: spec.mcp_config_path.display().to_string(),
            skills_dir: spec.skills_dir.map(|p| p.display().to_string()),
            instructions_file: spec.instructions_file.map(|p| p.display().to_string()),
            current_mcp_count,
        });
    }

    Ok(out)
}

/// Computes before/after file diffs for all enabled targets without modifying disk.
pub fn preview_sync_diffs(
    store: &Store,
    home_dir: &Path,
    project_dir: Option<&Path>,
) -> Result<Vec<FileDiff>> {
    let cfg = store.load_config()?;
    let state = store.load_state()?;
    let bundle = store.resolve_bundle(project_dir)?;
    let markdown_block = render_instructions_block(&bundle);
    let mut diffs = Vec::new();

    for &target_id in &cfg.targets {
        let spec = TargetSpec::resolve(target_id, home_dir, &cfg)?;
        let desired_mcps: BTreeMap<String, McpServer> = bundle
            .mcps
            .iter()
            .filter(|(_, srv)| {
                srv.targets
                    .as_ref()
                    .map_or(true, |list| list.contains(&target_id))
            })
            .map(|(k, v)| (k.clone(), resolve_mcp_secrets(v)))
            .collect();

        let prev_mcps = state
            .managed_mcps
            .get(&target_id)
            .cloned()
            .unwrap_or_default();
        let (before, after, changed) = preview_target_mcps(&spec, &desired_mcps, &prev_mcps)?;
        diffs.push(FileDiff {
            target: target_id.display_name().to_string(),
            kind: "MCP Config".to_string(),
            path: spec.mcp_config_path.display().to_string(),
            before,
            after,
            changed,
        });

        if let Some(instr_path) = &spec.instructions_file {
            let (before, after, changed) =
                preview_managed_markdown_block(instr_path, &markdown_block)?;
            diffs.push(FileDiff {
                target: target_id.display_name().to_string(),
                kind: "Rules & Memory".to_string(),
                path: instr_path.display().to_string(),
                before,
                after,
                changed,
            });
        }
    }

    Ok(diffs)
}

fn render_instructions_block(bundle: &ResolvedBundle) -> String {
    let mut sections = Vec::new();

    if !bundle.rules.is_empty() {
        let mut s = String::from("## SpecBox Rules\n");
        for rule in &bundle.rules {
            s.push_str(&format!("\n### {}\n{}\n", rule.name, rule.content.trim()));
        }
        sections.push(s);
    }

    if !bundle.memories.is_empty() {
        let mut s = String::from("## SpecBox Memory\n");
        for mem in &bundle.memories {
            s.push_str(&format!("\n- **{}**: {}\n", mem.title, mem.content.trim()));
        }
        sections.push(s);
    }

    sections.join("\n")
}

fn sync_skills_dir(
    target_skills_dir: &Path,
    desired_skills: &[crate::models::SkillEntry],
    prev_managed: &[String],
    mode: SkillSyncMode,
    dry_run: bool,
) -> Result<(usize, usize)> {
    let desired_names: std::collections::HashSet<&str> =
        desired_skills.iter().map(|s| s.name.as_str()).collect();
    let mut removed = 0;

    for old in prev_managed {
        if !desired_names.contains(old.as_str()) {
            let old_path = target_skills_dir.join(old);
            if old_path.exists() || old_path.is_symlink() {
                if !dry_run {
                    remove_dir_or_link(&old_path)?;
                }
                removed += 1;
            }
        }
    }

    if !dry_run && !desired_skills.is_empty() {
        fs::create_dir_all(target_skills_dir)?;
    }

    let mut synced = 0;
    for skill in desired_skills {
        let dest = target_skills_dir.join(&skill.name);
        if !dry_run {
            if dest.exists() || dest.is_symlink() {
                remove_dir_or_link(&dest)?;
            }
            match mode {
                SkillSyncMode::SymlinkOrCopy => {
                    if link_dir(&skill.path, &dest).is_err() {
                        copy_dir_recursive(&skill.path, &dest)?;
                    }
                }
                SkillSyncMode::Copy => {
                    copy_dir_recursive(&skill.path, &dest)?;
                }
            }
        }
        synced += 1;
    }

    Ok((synced, removed))
}

fn remove_dir_or_link(path: &Path) -> Result<()> {
    let meta = fs::symlink_metadata(path)?;
    if meta.file_type().is_symlink() {
        #[cfg(windows)]
        {
            if fs::remove_dir(path).is_err() {
                fs::remove_file(path)?;
            }
        }
        #[cfg(not(windows))]
        {
            fs::remove_file(path)?;
        }
    } else if meta.is_dir() {
        fs::remove_dir_all(path)?;
    } else {
        fs::remove_file(path)?;
    }
    Ok(())
}

fn link_dir(src: &Path, dst: &Path) -> std::io::Result<()> {
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(src, dst)
    }
    #[cfg(windows)]
    {
        std::os::windows::fs::symlink_dir(src, dst)
    }
}

fn command_exists(cmd: &str) -> bool {
    let path = Path::new(cmd);
    if path.components().count() > 1 {
        return path.is_file();
    }
    let Some(path_var) = std::env::var_os("PATH") else {
        return false;
    };
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join(cmd);
        if candidate.is_file() {
            return true;
        }
        #[cfg(windows)]
        {
            for ext in ["exe", "cmd", "bat", "ps1"] {
                let with_ext = dir.join(format!("{cmd}.{ext}"));
                if with_ext.is_file() {
                    return true;
                }
            }
        }
    }
    false
}
