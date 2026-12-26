use chrono::Utc;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use crate::adapters::{
    preview_managed_markdown_block, preview_target_mcps, read_target_mcps, write_if_changed,
    TargetSpec,
};
use crate::error::Result;
use crate::models::{
    McpServer, SkillSyncMode, TargetId,
};
use crate::secrets::{get_secret, resolve_mcp_secrets};
use crate::store::{copy_dir_recursive, Store};

#[derive(Debug, Clone, Serialize)]
pub struct TargetSyncSummary {
    pub target: String,
    pub mcp_changed: bool,
    pub mcp_count: usize,
    pub skills_synced: usize,
    pub skills_removed: usize,
    pub instructions_changed: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct SyncReport {
    pub profile_name: String,
    pub dry_run: bool,
    pub snapshot_id: Option<String>,
    pub targets: Vec<TargetSyncSummary>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ImportReport {
    pub imported_mcps: Vec<(String, String)>,
    pub imported_skills: Vec<(String, String)>,
    pub skipped_existing: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct FileDiff {
    pub target: String,
    pub kind: String,
    pub path: String,
    pub before: String,
    pub after: String,
    pub changed: bool,
}

#[derive(Debug, Clone, Serialize)]
pub struct AgentStatus {
    pub id: String,
    pub slug: String,
    pub display_name: String,
    pub is_custom: bool,
    pub enabled: bool,
    pub detected: bool,
    pub cli_installed: Option<bool>,
    pub mcp_config_path: String,
    pub skills_dir: Option<String>,
    pub instructions_file: Option<String>,
    pub current_mcp_count: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotFileEntry {
    pub original_path: PathBuf,
    pub backup_rel_path: Option<String>,
    pub existed: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SnapshotManifest {
    pub id: String,
    pub created_at: String,
    pub profile_name: String,
    pub files: Vec<SnapshotFileEntry>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SnapshotInfo {
    pub id: String,
    pub created_at: String,
    pub profile_name: String,
    pub file_count: usize,
}

#[derive(Debug, Clone, Serialize)]
pub struct DriftItem {
    pub path: String,
    pub status: String,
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

    let targets: Vec<TargetId> = match targets_filter {
        Some(filter) if !filter.is_empty() => filter.to_vec(),
        _ => cfg.targets.clone(),
    };

    let mut specs: Vec<(Option<TargetId>, TargetSpec)> = Vec::new();
    for target_id in targets {
        specs.push((Some(target_id), TargetSpec::resolve(target_id, home_dir, &cfg)?));
    }
    if targets_filter.is_none() {
        for custom in &cfg.custom_targets {
            if custom.enabled {
                specs.push((None, TargetSpec::from_custom(custom)));
            }
        }
    }

    // Hoist secret resolution ONCE across all targets instead of repeating per target.
    let resolved_mcps: BTreeMap<String, McpServer> = bundle
        .mcps
        .iter()
        .map(|(k, v)| (k.clone(), resolve_mcp_secrets(v)))
        .collect();

    // Pre-compute diffs in parallel so we avoid sequential disk reads across 10+ targets.
    struct PreparedTarget {
        maybe_builtin: Option<TargetId>,
        spec: TargetSpec,
        mcp_keys: Vec<String>,
        mcp_after: String,
        mcp_changed: bool,
        skills: Vec<crate::models::SkillEntry>,
        prev_skills: Vec<String>,
        instr_after: String,
        instr_changed: bool,
    }
    let prepared_results: Vec<Result<PreparedTarget>> = std::thread::scope(|scope| {
        let handles: Vec<_> = specs
            .into_iter()
            .map(|(maybe_builtin, spec)| {
                let resolved_mcps = &resolved_mcps;
                let state = &state;
                let bundle = &bundle;
                let cfg = &cfg;
                scope.spawn(move || -> Result<PreparedTarget> {
                    let desired_mcps: BTreeMap<String, McpServer> = resolved_mcps
                        .iter()
                        .filter(|(_, srv)| match (&srv.targets, maybe_builtin) {
                            (Some(list), Some(tid)) => list.contains(&tid),
                            (Some(_), None) => false,
                            (None, _) => true,
                        })
                        .map(|(k, v)| (k.clone(), v.clone()))
                        .collect();

                    let prev_mcps = maybe_builtin
                        .and_then(|tid| state.managed_mcps.get(&tid).cloned())
                        .unwrap_or_default();

                    let (_, mcp_after, mcp_changed) =
                        preview_target_mcps(&spec, &desired_mcps, &prev_mcps)?;

                    let target_skills: Vec<_> = bundle
                        .skills
                        .iter()
                        .filter(|s| match (cfg.skill_targets.get(&s.name), maybe_builtin) {
                            (Some(list), Some(tid)) => list.contains(&tid),
                            (Some(_), None) => false,
                            (None, _) => true,
                        })
                        .cloned()
                        .collect();

                    let prev_skills = maybe_builtin
                        .and_then(|tid| state.managed_skills.get(&tid).cloned())
                        .unwrap_or_default();

                    let target_rules: Vec<_> = bundle
                        .rules
                        .iter()
                        .filter(|r| match (cfg.rule_targets.get(&r.name), maybe_builtin) {
                            (Some(list), Some(tid)) => list.contains(&tid),
                            (Some(_), None) => false,
                            (None, _) => true,
                        })
                        .cloned()
                        .collect();
                    let target_block =
                        render_instructions_block_parts(&target_rules, &bundle.memories);

                    let (instr_after, instr_changed) = if let Some(ip) = &spec.instructions_file {
                        let (_, after, changed) =
                            preview_managed_markdown_block(ip, &target_block)?;
                        (after, changed)
                    } else {
                        (String::new(), false)
                    };

                    Ok(PreparedTarget {
                        maybe_builtin,
                        spec,
                        mcp_keys: desired_mcps.keys().cloned().collect(),
                        mcp_after,
                        mcp_changed,
                        skills: target_skills,
                        prev_skills,
                        instr_after,
                        instr_changed,
                    })
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    let mut prepared = Vec::with_capacity(prepared_results.len());
    let mut any_file_change = false;
    for res in prepared_results {
        let p = res?;
        if p.mcp_changed || p.instr_changed {
            any_file_change = true;
        }
        prepared.push(p);
    }

    let snapshot_id = if !dry_run && any_file_change {
        let snap_specs: Vec<_> = prepared
            .iter()
            .map(|p| (p.maybe_builtin, p.spec.clone()))
            .collect();
        Some(create_snapshot(store, &bundle.profile_name, &snap_specs)?)
    } else {
        None
    };

    type SyncThreadResult = Result<(Option<TargetId>, Vec<String>, Vec<String>, TargetSyncSummary)>;
    let skill_sync_mode = cfg.skill_sync_mode;
    let results: Vec<SyncThreadResult> =
        std::thread::scope(|scope| {
            let handles: Vec<_> = prepared
                .into_iter()
                .map(|p| {
                    scope.spawn(move || {
                        let mcp_changed = write_if_changed(
                            &p.spec.mcp_config_path,
                            &p.mcp_after,
                            p.mcp_changed,
                            dry_run,
                        )?;
                        let (skills_synced, skills_removed) =
                            if let Some(skills_dir) = &p.spec.skills_dir {
                                sync_skills_dir(
                                    skills_dir,
                                    &p.skills,
                                    &p.prev_skills,
                                    skill_sync_mode,
                                    dry_run,
                                )?
                            } else {
                                (0, 0)
                            };
                        let instructions_changed = if let Some(instr_path) = &p.spec.instructions_file
                        {
                            write_if_changed(instr_path, &p.instr_after, p.instr_changed, dry_run)?
                        } else {
                            false
                        };

                        let skill_names: Vec<String> =
                            p.skills.iter().map(|s| s.name.clone()).collect();
                        let summary = TargetSyncSummary {
                            target: p.spec.display_name,
                            mcp_changed,
                            mcp_count: p.mcp_keys.len(),
                            skills_synced,
                            skills_removed,
                            instructions_changed,
                        };
                        Ok((p.maybe_builtin, p.mcp_keys, skill_names, summary))
                    })
                })
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });

    let mut summaries = Vec::with_capacity(results.len());
    for item in results {
        let (maybe_builtin, mcp_keys, skill_names, summary) = item?;
        if !dry_run {
            if let Some(tid) = maybe_builtin {
                state.managed_mcps.insert(tid, mcp_keys);
                state.managed_skills.insert(tid, skill_names);
            }
        }
        summaries.push(summary);
    }

    if !dry_run {
        // Record FNV-1a hashes of synced target files for drift detection
        for &tid in &cfg.targets {
            if let Ok(sp) = TargetSpec::resolve(tid, home_dir, &cfg) {
                record_hash(&mut state.file_hashes, &sp.mcp_config_path);
                if let Some(ip) = &sp.instructions_file {
                    record_hash(&mut state.file_hashes, ip);
                }
            }
        }
        state.last_sync = Some(Utc::now());
        store.save_state(&state)?;
    }

    Ok(SyncReport {
        profile_name: bundle.profile_name,
        dry_run,
        snapshot_id,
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

    // Scan all targets in parallel for existing MCP configs and skills directories
    let target_specs: Vec<(TargetId, TargetSpec)> = TargetId::all()
        .iter()
        .filter_map(|&tid| TargetSpec::resolve(tid, home_dir, &cfg).ok().map(|s| (tid, s)))
        .collect();

    type TargetScanItem = (TargetId, BTreeMap<String, McpServer>, Vec<(String, PathBuf)>);
    let scanned: Vec<TargetScanItem> =
        std::thread::scope(|scope| {
            let handles: Vec<_> = target_specs
                .iter()
                .map(|(tid, spec)| {
                    scope.spawn(move || {
                        let mcps = read_target_mcps(spec).unwrap_or_default();
                        let mut skills_found = Vec::new();
                        if let Some(skills_dir) = &spec.skills_dir {
                            if skills_dir.is_dir() {
                                if let Ok(entries) = fs::read_dir(skills_dir) {
                                    for entry in entries.flatten() {
                                        let path = entry.path();
                                        if !path.is_dir() {
                                            continue;
                                        }
                                        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
                                            if !name.starts_with('.') {
                                                skills_found.push((name.to_string(), path));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                        (*tid, mcps, skills_found)
                    })
                })
                .collect();
            handles.into_iter().map(|h| h.join().unwrap()).collect()
        });

    for (target_id, target_mcps, target_skills) in scanned {
        for (name, srv) in target_mcps {
            if existing_mcps.servers.contains_key(&name) {
                report.skipped_existing += 1;
            } else {
                existing_mcps.servers.insert(name.clone(), srv);
                report.imported_mcps.push((name, target_id.as_str().to_string()));
            }
        }
        for (name, path) in target_skills {
            if existing_skills.contains(&name)
                || report.imported_skills.iter().any(|(n, _)| n == &name)
            {
                report.skipped_existing += 1;
            } else if store.add_skill_from_dir(&name, &path).is_ok() {
                report
                    .imported_skills
                    .push((name, target_id.as_str().to_string()));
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
            id: id.as_str().to_string(),
            slug: id.as_str().to_string(),
            display_name: id.display_name().to_string(),
            is_custom: false,
            enabled: cfg.targets.contains(&id),
            detected: spec.is_detected(),
            cli_installed,
            mcp_config_path: spec.mcp_config_path.display().to_string(),
            skills_dir: spec.skills_dir.map(|p| p.display().to_string()),
            instructions_file: spec.instructions_file.map(|p| p.display().to_string()),
            current_mcp_count,
        });
    }

    for custom in &cfg.custom_targets {
        let spec = TargetSpec::from_custom(custom);
        let current_mcp_count = read_target_mcps(&spec).map(|m| m.len()).unwrap_or(0);
        out.push(AgentStatus {
            id: custom.id.clone(),
            slug: custom.id.clone(),
            display_name: custom.display_name.clone(),
            is_custom: true,
            enabled: custom.enabled,
            detected: spec.is_detected(),
            cli_installed: None,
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
    let mut diffs = Vec::new();

    let resolved_mcps: BTreeMap<String, McpServer> = bundle
        .mcps
        .iter()
        .map(|(k, v)| (k.clone(), resolve_mcp_secrets(v)))
        .collect();

    let builtin_results: Vec<Result<Vec<FileDiff>>> = std::thread::scope(|scope| {
        let handles: Vec<_> = cfg
            .targets
            .iter()
            .map(|&target_id| {
                let cfg = &cfg;
                let state = &state;
                let bundle = &bundle;
                let resolved_mcps = &resolved_mcps;
                scope.spawn(move || -> Result<Vec<FileDiff>> {
                    let spec = TargetSpec::resolve(target_id, home_dir, cfg)?;
                    let desired_mcps: BTreeMap<String, McpServer> = resolved_mcps
                        .iter()
                        .filter(|(_, srv)| {
                            srv.targets
                                .as_ref()
                                .is_none_or(|list| list.contains(&target_id))
                        })
                        .map(|(k, v)| (k.clone(), v.clone()))
                        .collect();

                    let prev_mcps = state
                        .managed_mcps
                        .get(&target_id)
                        .cloned()
                        .unwrap_or_default();
                    let (before, after, changed) =
                        preview_target_mcps(&spec, &desired_mcps, &prev_mcps)?;
                    let mut local = vec![FileDiff {
                        target: target_id.display_name().to_string(),
                        kind: "MCP Config".to_string(),
                        path: spec.mcp_config_path.display().to_string(),
                        before,
                        after,
                        changed,
                    }];

                    if let Some(instr_path) = &spec.instructions_file {
                        let target_rules: Vec<_> = bundle
                            .rules
                            .iter()
                            .filter(|r| match cfg.rule_targets.get(&r.name) {
                                Some(list) => list.contains(&target_id),
                                None => true,
                            })
                            .cloned()
                            .collect();
                        let target_block =
                            render_instructions_block_parts(&target_rules, &bundle.memories);
                        let (before, after, changed) =
                            preview_managed_markdown_block(instr_path, &target_block)?;
                        local.push(FileDiff {
                            target: spec.display_name.clone(),
                            kind: "Rules & Memory".to_string(),
                            path: instr_path.display().to_string(),
                            before,
                            after,
                            changed,
                        });
                    }
                    Ok(local)
                })
            })
            .collect();
        handles.into_iter().map(|h| h.join().unwrap()).collect()
    });
    for res in builtin_results {
        diffs.extend(res?);
    }

    for custom in &cfg.custom_targets {
        if !custom.enabled {
            continue;
        }
        let spec = TargetSpec::from_custom(custom);
        let desired_mcps: BTreeMap<String, McpServer> = resolved_mcps
            .iter()
            .filter(|(_, srv)| srv.targets.is_none())
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect();
        let (before, after, changed) = preview_target_mcps(&spec, &desired_mcps, &[])?;
        diffs.push(FileDiff {
            target: spec.display_name.clone(),
            kind: "MCP Config".to_string(),
            path: spec.mcp_config_path.display().to_string(),
            before,
            after,
            changed,
        });
        if let Some(instr_path) = &spec.instructions_file {
            let target_rules: Vec<_> = bundle
                .rules
                .iter()
                .filter(|r| !cfg.rule_targets.contains_key(&r.name))
                .cloned()
                .collect();
            let target_block = render_instructions_block_parts(&target_rules, &bundle.memories);
            let (before, after, changed) =
                preview_managed_markdown_block(instr_path, &target_block)?;
            diffs.push(FileDiff {
                target: spec.display_name.clone(),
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

fn create_snapshot(
    store: &Store,
    profile_name: &str,
    specs: &[(Option<TargetId>, TargetSpec)],
) -> Result<String> {
    let id = Utc::now().format("%Y%m%d-%H%M%S-%3f").to_string();
    let snap_dir = store.root().join("snapshots").join(&id);
    fs::create_dir_all(&snap_dir)?;

    let mut files = Vec::new();
    let mut counter = 0usize;

    for (_, spec) in specs {
        let mut paths = vec![spec.mcp_config_path.clone()];
        if let Some(instr) = &spec.instructions_file {
            paths.push(instr.clone());
        }
        for orig in paths {
            counter += 1;
            if orig.exists() {
                let rel = format!("file-{counter}.bak");
                fs::copy(&orig, snap_dir.join(&rel))?;
                files.push(SnapshotFileEntry {
                    original_path: orig,
                    backup_rel_path: Some(rel),
                    existed: true,
                });
            } else {
                files.push(SnapshotFileEntry {
                    original_path: orig,
                    backup_rel_path: None,
                    existed: false,
                });
            }
        }
    }

    let manifest = SnapshotManifest {
        id: id.clone(),
        created_at: Utc::now().to_rfc3339(),
        profile_name: profile_name.to_string(),
        files,
    };
    fs::write(
        snap_dir.join("manifest.json"),
        serde_json::to_string_pretty(&manifest)?,
    )?;
    let _ = prune_snapshots(store, 20);
    Ok(id)
}

/// Keeps at most `keep` newest snapshots on disk.
pub fn prune_snapshots(store: &Store, keep: usize) -> Result<usize> {
    let snaps = list_snapshots(store)?;
    if snaps.len() <= keep {
        return Ok(0);
    }
    let mut removed = 0;
    for old in snaps.into_iter().skip(keep) {
        let dir = store.root().join("snapshots").join(old.id);
        if dir.is_dir() && fs::remove_dir_all(dir).is_ok() {
            removed += 1;
        }
    }
    Ok(removed)
}

/// Lists all saved sync snapshots in newest-first order.
pub fn list_snapshots(store: &Store) -> Result<Vec<SnapshotInfo>> {
    let dir = store.root().join("snapshots");
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for entry in fs::read_dir(dir)? {
        let entry = entry?;
        let manifest_path = entry.path().join("manifest.json");
        if !manifest_path.exists() {
            continue;
        }
        let raw = fs::read_to_string(manifest_path)?;
        if let Ok(m) = serde_json::from_str::<SnapshotManifest>(&raw) {
            out.push(SnapshotInfo {
                id: m.id,
                created_at: m.created_at,
                profile_name: m.profile_name,
                file_count: m.files.len(),
            });
        }
    }
    out.sort_by(|a, b| b.id.cmp(&a.id));
    Ok(out)
}

/// Restores target files from snapshot `id`, returning the number of restored/removed files.
pub fn rollback_snapshot(store: &Store, id: &str) -> Result<usize> {
    let snap_dir = store.root().join("snapshots").join(id);
    let manifest_path = snap_dir.join("manifest.json");
    if !manifest_path.exists() {
        return Err(crate::error::SpecBoxError::NotFound(format!(
            "snapshot '{id}'"
        )));
    }
    let manifest: SnapshotManifest = serde_json::from_str(&fs::read_to_string(manifest_path)?)?;
    let mut restored = 0usize;

    for entry in manifest.files {
        if entry.existed {
            if let Some(rel) = entry.backup_rel_path {
                let src = snap_dir.join(rel);
                if src.exists() {
                    if let Some(parent) = entry.original_path.parent() {
                        fs::create_dir_all(parent)?;
                    }
                    fs::copy(src, &entry.original_path)?;
                    restored += 1;
                }
            }
        } else if entry.original_path.exists() {
            fs::remove_file(&entry.original_path)?;
            restored += 1;
        }
    }

    Ok(restored)
}

fn fnv1a_64(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf29ce484222325;
    for &b in bytes {
        hash ^= b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    hash
}

fn record_hash(map: &mut BTreeMap<String, u64>, path: &Path) {
    if let Ok(bytes) = fs::read(path) {
        map.insert(path.display().to_string(), fnv1a_64(&bytes));
    }
}

/// Detects target config files that were externally modified or deleted since the last sync.
pub fn check_drift(store: &Store) -> Result<Vec<DriftItem>> {
    let state = store.load_state()?;
    let mut drifted = Vec::new();
    for (path_str, expected_hash) in state.file_hashes {
        let path = Path::new(&path_str);
        match fs::read(path) {
            Ok(bytes) => {
                if fnv1a_64(&bytes) != expected_hash {
                    drifted.push(DriftItem {
                        path: path_str,
                        status: "modified externally".to_string(),
                    });
                }
            }
            Err(_) => {
                drifted.push(DriftItem {
                    path: path_str,
                    status: "missing".to_string(),
                });
            }
        }
    }
    Ok(drifted)
}

fn render_instructions_block_parts(
    rules: &[crate::models::RuleEntry],
    memories: &[crate::models::MemoryEntry],
) -> String {
    let mut sections = Vec::new();

    if !rules.is_empty() {
        let mut s = String::from("## SpecBox Rules\n");
        for rule in rules {
            s.push_str(&format!("\n### {}\n{}\n", rule.name, rule.content.trim()));
        }
        sections.push(s);
    }

    if !memories.is_empty() {
        let mut s = String::from("## SpecBox Memory\n");
        for mem in memories {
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
            if skill_dest_is_up_to_date(&skill.path, &dest) {
                continue;
            }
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

fn skill_dest_is_up_to_date(src: &Path, dst: &Path) -> bool {
    if let Ok(target) = fs::read_link(dst) {
        if target == src {
            return true;
        }
    }
    let src_md = src.join("SKILL.md");
    let dst_md = dst.join("SKILL.md");
    let (Ok(sm), Ok(dm)) = (fs::metadata(&src_md), fs::metadata(&dst_md)) else {
        return false;
    };
    if sm.len() != dm.len() {
        return false;
    }
    match (sm.modified(), dm.modified()) {
        (Ok(st), Ok(dt)) => dt >= st,
        _ => false,
    }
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
