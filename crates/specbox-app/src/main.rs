#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use serde::Serialize;
use std::collections::BTreeMap;
use std::path::PathBuf;

use specbox_core::{
    analyze_context_budget, auto_fix_plaintext_secrets, backup_init, backup_pull, backup_push, backup_status, build_resource_graph, check_drift,
    compute_telemetry, detect_environments, detect_environments_fresh, detect_workspace_sdks,
    doctor, export_bundle, import_bundle, import_from_targets,
    inspect_agents, install_skill_from_git, install_skill_from_npx, list_secret_keys, list_snapshots, load_agent_tasks, load_audit_log,
    load_environments, load_evals, load_guardrails, load_hooks, load_managed_agents, load_prompts, load_schedules, load_sdks,
    load_tools_cache, load_workflows, preview_sync_diffs, probe_mcp, pull_ollama_model,
    remove_agent_task, remove_eval, remove_hook, remove_managed_agent, remove_prompt, remove_sandbox, remove_schedule, remove_sdk, remove_secret,
    remove_workflow, rollback_snapshot, run_eval_suite, run_sandbox_action, run_workflow_by_id,
    save_tools_cache_entry, security_audit, set_secret, sync_all, upsert_sandbox, upsert_sdk,
    AgentRunRequest, AgentRunResult, AgentStatus, AgentTask, ArenaResult, AuditEntry, BackupStatus,
    CiGateReport, ContextBudgetReport, CustomTarget, DriftItem, EnvDiscoveryReport, EnvKind,
    EvalCase, EvalResult, FileDiff, GuardrailsConfig, HookRule, LintReport, LocalInferenceReport, ManagedAgent,
    McpConfigFormat, McpServer, MemoryEntry, MemoryScope, PortableBundle, ProbeResult, Profile,
    ProfileComparison, ProjectScanReport, PromptTemplate, RemoteRegistryItem, ResourceGraph, RuleEntry, SandboxActionResult,
    SandboxEnv, ScheduleRunResult, ScheduledJob, SdkEntry, SdkLanguage, SecurityFinding,
    SkillEntry, SkillSyncMode, SnapshotInfo, StarterPack, Store, TargetId, TelemetrySummary, ToolCallResult, ToolWorkflow,
    WorkflowRunResult,
};

#[derive(Serialize)]
struct StatusDto {
    initialized: bool,
    store_path: String,
    active_profile: String,
    targets: Vec<TargetId>,
    mcp_count: usize,
    skill_count: usize,
    rule_count: usize,
    memory_count: usize,
    last_sync: Option<String>,
}

#[derive(Serialize)]
struct TargetInfoDto {
    id: TargetId,
    slug: String,
    display_name: String,
    enabled: bool,
}

#[derive(Serialize)]
struct SyncTargetDto {
    target: String,
    mcp_changed: bool,
    mcp_count: usize,
    skills_synced: usize,
    skills_removed: usize,
    instructions_changed: bool,
}

#[derive(Serialize)]
struct SyncReportDto {
    profile_name: String,
    dry_run: bool,
    targets: Vec<SyncTargetDto>,
}

#[derive(Serialize)]
struct DoctorDto {
    category: String,
    name: String,
    ok: bool,
    detail: String,
}

#[derive(Serialize)]
struct ImportDto {
    imported_mcps: usize,
    imported_skills: usize,
    skipped_existing: usize,
}

fn home_dir() -> Result<PathBuf, String> {
    let root = Store::default_root().map_err(|e| e.to_string())?;
    root.parent()
        .map(|p| p.to_path_buf())
        .ok_or_else(|| "Could not resolve home directory".to_string())
}

fn open_store() -> Result<Store, String> {
    Store::open_default().map_err(|e| e.to_string())
}

#[tauri::command]
fn init_store() -> Result<StatusDto, String> {
    let root = Store::default_root().map_err(|e| e.to_string())?;
    Store::init(root).map_err(|e| e.to_string())?;
    get_status(None)
}

#[tauri::command]
fn get_status(workspace: Option<String>) -> Result<StatusDto, String> {
    let root = Store::default_root().map_err(|e| e.to_string())?;
    let Ok(store) = Store::open(root.clone()) else {
        return Ok(StatusDto {
            initialized: false,
            store_path: root.display().to_string(),
            active_profile: "default".into(),
            targets: vec![],
            mcp_count: 0,
            skill_count: 0,
            rule_count: 0,
            memory_count: 0,
            last_sync: None,
        });
    };

    let cfg = store.load_config().map_err(|e| e.to_string())?;
    let ws = workspace.map(PathBuf::from);
    let bundle = store
        .resolve_bundle(ws.as_deref())
        .map_err(|e| e.to_string())?;
    let state = store.load_state().map_err(|e| e.to_string())?;

    Ok(StatusDto {
        initialized: true,
        store_path: store.root().display().to_string(),
        active_profile: bundle.profile_name,
        targets: cfg.targets,
        mcp_count: bundle.mcps.len(),
        skill_count: bundle.skills.len(),
        rule_count: bundle.rules.len(),
        memory_count: bundle.memories.len(),
        last_sync: state.last_sync.map(|t| t.to_rfc3339()),
    })
}

#[tauri::command]
fn list_mcps() -> Result<BTreeMap<String, McpServer>, String> {
    let store = open_store()?;
    store
        .load_mcps()
        .map(|r| r.servers)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_mcp(
    name: String,
    command: Option<String>,
    args: Vec<String>,
    env: Option<BTreeMap<String, String>>,
    url: Option<String>,
    headers: Option<BTreeMap<String, String>>,
    description: Option<String>,
) -> Result<(), String> {
    let store = open_store()?;
    let existing_targets = store
        .load_mcps()
        .ok()
        .and_then(|r| r.servers.get(&name).and_then(|s| s.targets.clone()));
    let srv = McpServer {
        enabled: true,
        description,
        command: command.filter(|s| !s.trim().is_empty()),
        args,
        env: env.unwrap_or_default(),
        url: url.filter(|s| !s.trim().is_empty()),
        headers: headers.unwrap_or_default(),
        targets: existing_targets,
    };
    store.upsert_mcp(&name, srv).map_err(|e| e.to_string())
}

#[tauri::command]
fn set_mcp_enabled(name: String, enabled: bool) -> Result<(), String> {
    open_store()?
        .set_mcp_enabled(&name, enabled)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn remove_mcp(name: String) -> Result<(), String> {
    open_store()?.remove_mcp(&name).map_err(|e| e.to_string())
}

#[tauri::command]
fn check_mcp(name: String) -> Result<ProbeResult, String> {
    let store = open_store()?;
    let reg = store.load_mcps().map_err(|e| e.to_string())?;
    let srv = reg
        .servers
        .get(&name)
        .ok_or_else(|| format!("MCP '{name}' not found"))?;
    let res = probe_mcp(&name, srv);
    let _ = save_tools_cache_entry(&store, &res);
    Ok(res)
}

#[tauri::command]
fn get_tools_cache() -> Result<BTreeMap<String, ProbeResult>, String> {
    load_tools_cache(&open_store()?).map_err(|e| e.to_string())
}

#[derive(Serialize)]
struct SkillRuleTargetsDto {
    skill_targets: BTreeMap<String, Vec<TargetId>>,
    rule_targets: BTreeMap<String, Vec<TargetId>>,
}

#[tauri::command]
fn get_skill_rule_targets() -> Result<SkillRuleTargetsDto, String> {
    let cfg = open_store()?.load_config().map_err(|e| e.to_string())?;
    Ok(SkillRuleTargetsDto {
        skill_targets: cfg.skill_targets,
        rule_targets: cfg.rule_targets,
    })
}

#[tauri::command]
fn set_skill_targets(name: String, targets: Option<Vec<TargetId>>) -> Result<(), String> {
    open_store()?
        .set_skill_targets(&name, targets)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn set_rule_targets(name: String, targets: Option<Vec<TargetId>>) -> Result<(), String> {
    open_store()?
        .set_rule_targets(&name, targets)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn set_mcp_targets(name: String, targets: Option<Vec<TargetId>>) -> Result<(), String> {
    open_store()?
        .set_mcp_targets(&name, targets)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn list_skills() -> Result<Vec<SkillEntry>, String> {
    open_store()?.list_skills().map_err(|e| e.to_string())
}

#[tauri::command]
fn set_skill_enabled(name: String, enabled: bool) -> Result<(), String> {
    open_store()?
        .set_skill_enabled(&name, enabled)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn create_skill(name: String, description: Option<String>) -> Result<(), String> {
    open_store()?
        .create_skill_template(&name, description.as_deref())
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn remove_skill(name: String) -> Result<(), String> {
    open_store()?.remove_skill(&name).map_err(|e| e.to_string())
}

#[tauri::command]
fn read_skill_content(name: String) -> Result<String, String> {
    open_store()?
        .read_skill_content(&name)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn write_skill_content(name: String, content: String) -> Result<(), String> {
    open_store()?
        .write_skill_content(&name, &content)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn install_skill_git(
    url: String,
    path: Option<String>,
    name: Option<String>,
) -> Result<String, String> {
    let (skill_name, _) = install_skill_from_git(
        &open_store()?,
        &url,
        path.as_deref(),
        name.as_deref(),
    )
    .map_err(|e| e.to_string())?;
    Ok(skill_name)
}

#[tauri::command]
fn list_rules() -> Result<Vec<RuleEntry>, String> {
    open_store()?.list_rules().map_err(|e| e.to_string())
}

#[tauri::command]
fn upsert_rule(name: String, content: String) -> Result<(), String> {
    open_store()?
        .upsert_rule(&name, &content)
        .map(|_| ())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn set_rule_enabled(name: String, enabled: bool) -> Result<(), String> {
    open_store()?
        .set_rule_enabled(&name, enabled)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn remove_rule(name: String) -> Result<(), String> {
    open_store()?.remove_rule(&name).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_memories() -> Result<Vec<MemoryEntry>, String> {
    open_store()?
        .load_memories()
        .map(|m| m.entries)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn add_memory(title: String, content: String, tags: Vec<String>) -> Result<MemoryEntry, String> {
    open_store()?
        .add_memory(title, content, MemoryScope::Global, None, tags)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn remove_memory(id: String) -> Result<(), String> {
    open_store()?.remove_memory(&id).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_profiles() -> Result<Vec<Profile>, String> {
    open_store()?.list_profiles().map_err(|e| e.to_string())
}

#[tauri::command]
fn set_active_profile(name: String) -> Result<(), String> {
    open_store()?
        .set_active_profile(&name)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn create_profile(name: String, description: Option<String>) -> Result<(), String> {
    open_store()?
        .save_profile(&Profile {
            name,
            description,
            ..Default::default()
        })
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn update_profile(
    name: String,
    mcps: Option<Vec<String>>,
    skills: Option<Vec<String>>,
    rules: Option<Vec<String>>,
    memory_tags: Option<Vec<String>>,
) -> Result<(), String> {
    let store = open_store()?;
    let mut p = store.load_profile(&name).map_err(|e| e.to_string())?;
    p.mcps = mcps;
    p.skills = skills;
    p.rules = rules;
    p.memory_tags = memory_tags;
    store.save_profile(&p).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_targets() -> Result<Vec<TargetInfoDto>, String> {
    let cfg = open_store()?.load_config().map_err(|e| e.to_string())?;
    Ok(TargetId::all()
        .iter()
        .map(|&id| TargetInfoDto {
            id,
            slug: id.as_str().to_string(),
            display_name: id.display_name().to_string(),
            enabled: cfg.targets.contains(&id),
        })
        .collect())
}

#[tauri::command]
fn set_target_enabled(target: String, enabled: bool) -> Result<(), String> {
    let target: TargetId = target.parse().map_err(|e: specbox_core::SpecBoxError| e.to_string())?;
    let store = open_store()?;
    let mut cfg = store.load_config().map_err(|e| e.to_string())?;
    if enabled {
        if !cfg.targets.contains(&target) {
            cfg.targets.push(target);
        }
    } else {
        cfg.targets.retain(|t| *t != target);
    }
    store.save_config(&cfg).map_err(|e| e.to_string())
}

#[tauri::command]
fn sync_now(dry_run: bool, workspace: Option<String>) -> Result<SyncReportDto, String> {
    let store = open_store()?;
    let home = home_dir()?;
    let ws = workspace.map(PathBuf::from);
    let report =
        sync_all(&store, &home, ws.as_deref(), dry_run, None).map_err(|e| e.to_string())?;
    Ok(SyncReportDto {
        profile_name: report.profile_name,
        dry_run: report.dry_run,
        targets: report
            .targets
            .into_iter()
            .map(|t| SyncTargetDto {
                target: t.target,
                mcp_changed: t.mcp_changed,
                mcp_count: t.mcp_count,
                skills_synced: t.skills_synced,
                skills_removed: t.skills_removed,
                instructions_changed: t.instructions_changed,
            })
            .collect(),
    })
}

#[tauri::command]
fn import_targets() -> Result<ImportDto, String> {
    let store = open_store()?;
    let home = home_dir()?;
    let report = import_from_targets(&store, &home).map_err(|e| e.to_string())?;
    Ok(ImportDto {
        imported_mcps: report.imported_mcps.len(),
        imported_skills: report.imported_skills.len(),
        skipped_existing: report.skipped_existing,
    })
}

#[tauri::command]
fn run_doctor() -> Result<Vec<DoctorDto>, String> {
    let store = open_store()?;
    let home = home_dir()?;
    let checks = doctor(&store, &home).map_err(|e| e.to_string())?;
    Ok(checks
        .into_iter()
        .map(|c| DoctorDto {
            category: c.category,
            name: c.name,
            ok: c.ok,
            detail: c.detail,
        })
        .collect())
}

#[tauri::command]
fn get_agents() -> Result<Vec<AgentStatus>, String> {
    let store = open_store()?;
    let home = home_dir()?;
    inspect_agents(&store, &home).map_err(|e| e.to_string())
}

#[tauri::command]
fn preview_diffs(workspace: Option<String>) -> Result<Vec<FileDiff>, String> {
    let store = open_store()?;
    let home = home_dir()?;
    let ws = workspace.map(PathBuf::from);
    preview_sync_diffs(&store, &home, ws.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
fn add_custom_target(
    id: String,
    display_name: String,
    mcp_config_path: String,
    mcp_format: McpConfigFormat,
    skills_dir: Option<String>,
    instructions_file: Option<String>,
) -> Result<(), String> {
    open_store()?
        .add_custom_target(CustomTarget {
            id,
            display_name,
            mcp_config_path: PathBuf::from(mcp_config_path),
            mcp_format,
            skills_dir: skills_dir.filter(|s| !s.trim().is_empty()).map(PathBuf::from),
            instructions_file: instructions_file
                .filter(|s| !s.trim().is_empty())
                .map(PathBuf::from),
            enabled: true,
        })
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn set_custom_target_enabled(id: String, enabled: bool) -> Result<(), String> {
    open_store()?
        .set_custom_target_enabled(&id, enabled)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn remove_custom_target(id: String) -> Result<(), String> {
    open_store()?
        .remove_custom_target(&id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn list_workspaces() -> Result<Vec<String>, String> {
    open_store()?
        .list_workspaces()
        .map(|ws| ws.into_iter().map(|p| p.display().to_string()).collect())
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn add_workspace(path: String) -> Result<(), String> {
    open_store()?
        .add_workspace(PathBuf::from(path))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn remove_workspace(path: String) -> Result<(), String> {
    open_store()?
        .remove_workspace(&PathBuf::from(path))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn api_list_snapshots() -> Result<Vec<SnapshotInfo>, String> {
    list_snapshots(&open_store()?).map_err(|e| e.to_string())
}

#[tauri::command]
fn api_rollback_snapshot(id: String) -> Result<usize, String> {
    rollback_snapshot(&open_store()?, &id).map_err(|e| e.to_string())
}

#[tauri::command]
fn read_file_preview(path: String) -> Result<String, String> {
    std::fs::read_to_string(&path).map_err(|e| e.to_string())
}

#[tauri::command]
fn open_path_in_os(path: String) -> Result<(), String> {
    #[cfg(target_os = "windows")]
    let mut cmd = {
        let mut c = specbox_core::hidden_command("cmd");
        c.args(["/C", "start", "", &path]);
        c
    };
    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut c = std::process::Command::new("open");
        c.arg(&path);
        c
    };
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let mut cmd = {
        let mut c = std::process::Command::new("xdg-open");
        c.arg(&path);
        c
    };
    cmd.spawn().map(|_| ()).map_err(|e| e.to_string())
}

#[tauri::command]
fn launch_agent(slug: String) -> Result<(), String> {
    let bin = match slug.as_str() {
        "claude-code" => "claude",
        "opencode" => "opencode",
        "codex" => "codex",
        "gemini-cli" => "gemini",
        "cursor" => "cursor",
        "windsurf" => "windsurf",
        "antigravity" => "antigravity",
        other => other,
    };
    std::process::Command::new(bin)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("failed to launch '{bin}': {e}"))
}

#[tauri::command]
fn get_backup_status() -> Result<BackupStatus, String> {
    backup_status(&open_store()?).map_err(|e| e.to_string())
}

#[tauri::command]
fn api_backup_init(remote: String) -> Result<(), String> {
    backup_init(&open_store()?, &remote).map_err(|e| e.to_string())
}

#[tauri::command]
fn api_backup_push(message: Option<String>) -> Result<String, String> {
    backup_push(&open_store()?, message.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
fn api_backup_pull() -> Result<String, String> {
    backup_pull(&open_store()?).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_sandboxes() -> Result<Vec<SandboxEnv>, String> {
    load_environments(&open_store()?)
        .map(|e| e.sandboxes)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn detect_envs() -> EnvDiscoveryReport {
    detect_environments()
}

#[tauri::command]
fn save_sandbox(
    id: String,
    name: String,
    kind: EnvKind,
    path: Option<String>,
    target: Option<String>,
    notes: Option<String>,
) -> Result<(), String> {
    upsert_sandbox(
        &open_store()?,
        SandboxEnv {
            id,
            name,
            kind,
            path: path.filter(|s| !s.trim().is_empty()),
            target: target.filter(|s| !s.trim().is_empty()),
            notes: notes.filter(|s| !s.trim().is_empty()),
            env: BTreeMap::new(),
            enabled: true,
        },
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_sandbox(id: String) -> Result<(), String> {
    remove_sandbox(&open_store()?, &id).map_err(|e| e.to_string())
}

#[tauri::command]
fn register_self_mcp() -> Result<(), String> {
    open_store()?
        .upsert_mcp(
            "specbox",
            McpServer {
                enabled: true,
                description: Some(
                    "SpecBox introspection MCP server (tools, agents, skills, mcps, memory, sandboxes)"
                        .into(),
                ),
                command: Some("specbox".into()),
                args: vec!["mcp-server".into()],
                env: BTreeMap::new(),
                url: None,
                headers: BTreeMap::new(),
                targets: None,
            },
        )
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn list_sdks() -> Result<Vec<SdkEntry>, String> {
    load_sdks(&open_store()?)
        .map(|s| s.sdks)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn detect_sdks(workspace: Option<String>) -> Vec<SdkEntry> {
    let dir = workspace
        .map(PathBuf::from)
        .or_else(|| std::env::current_dir().ok())
        .unwrap_or_else(|| PathBuf::from("."));
    detect_workspace_sdks(&dir)
}

#[tauri::command]
fn save_sdk(
    id: String,
    name: String,
    language: SdkLanguage,
    package: String,
    env_key: Option<String>,
    notes: Option<String>,
) -> Result<(), String> {
    upsert_sdk(
        &open_store()?,
        SdkEntry {
            id,
            name,
            language,
            package,
            version: None,
            docs_url: None,
            env_key: env_key.filter(|s| !s.trim().is_empty()),
            notes: notes.filter(|s| !s.trim().is_empty()),
            enabled: true,
        },
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_sdk(id: String) -> Result<(), String> {
    remove_sdk(&open_store()?, &id).map_err(|e| e.to_string())
}

#[tauri::command]
fn run_security_audit() -> Result<Vec<SecurityFinding>, String> {
    security_audit(&open_store()?).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_disabled_tools() -> Result<Vec<String>, String> {
    open_store()?
        .load_config()
        .map(|c| c.disabled_tools)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn set_tool_enabled(mcp: String, tool: String, enabled: bool) -> Result<(), String> {
    open_store()?
        .set_tool_enabled(&mcp, &tool, enabled)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn api_export_bundle() -> Result<String, String> {
    let b = export_bundle(&open_store()?).map_err(|e| e.to_string())?;
    serde_json::to_string_pretty(&b).map_err(|e| e.to_string())
}

#[tauri::command]
fn api_import_bundle(json_str: String) -> Result<usize, String> {
    let b: PortableBundle = serde_json::from_str(&json_str).map_err(|e| e.to_string())?;
    import_bundle(&open_store()?, b).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_drift() -> Result<Vec<DriftItem>, String> {
    check_drift(&open_store()?).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_secrets() -> Result<Vec<String>, String> {
    list_secret_keys(&open_store()?).map_err(|e| e.to_string())
}

#[tauri::command]
fn save_secret(key: String, value: String) -> Result<(), String> {
    set_secret(&open_store()?, &key, &value).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_secret(key: String) -> Result<(), String> {
    remove_secret(&open_store()?, &key).map_err(|e| e.to_string())
}

#[tauri::command]
fn call_mcp_tool(
    mcp: String,
    tool: String,
    arguments: serde_json::Value,
) -> Result<ToolCallResult, String> {
    specbox_core::call_mcp_tool(&open_store()?, &mcp, &tool, arguments, "playground")
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn get_guardrails() -> Result<GuardrailsConfig, String> {
    load_guardrails(&open_store()?).map_err(|e| e.to_string())
}

#[tauri::command]
fn save_guardrails(config: GuardrailsConfig) -> Result<(), String> {
    specbox_core::save_guardrails(&open_store()?, &config).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_audit_log(limit: Option<usize>) -> Result<Vec<AuditEntry>, String> {
    load_audit_log(&open_store()?, limit.unwrap_or(50)).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_context_budget(workspace: Option<String>) -> Result<ContextBudgetReport, String> {
    let proj = workspace.map(PathBuf::from);
    analyze_context_budget(&open_store()?, proj.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
fn sandbox_action(
    id: String,
    action: String,
    command: Option<String>,
) -> Result<SandboxActionResult, String> {
    run_sandbox_action(&open_store()?, &id, &action, command.as_deref()).map_err(|e| e.to_string())
}

#[tauri::command]
fn search_remote_registry(query: String, kind: String) -> Result<Vec<RemoteRegistryItem>, String> {
    specbox_core::search_remote_registry(&query, &kind).map_err(|e| e.to_string())
}

#[tauri::command]
fn export_team_manifest(workspace: Option<String>) -> Result<String, String> {
    let dir = workspace
        .map(PathBuf::from)
        .ok_or_else(|| "Select a workspace first".to_string())?;
    let p = specbox_core::export_team_manifest(&open_store()?, &dir).map_err(|e| e.to_string())?;
    Ok(p.display().to_string())
}

#[tauri::command]
fn import_team_manifest(workspace: Option<String>) -> Result<usize, String> {
    let dir = workspace
        .map(PathBuf::from)
        .ok_or_else(|| "Select a workspace first".to_string())?;
    specbox_core::import_team_manifest(&open_store()?, &dir).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_evals() -> Result<Vec<EvalCase>, String> {
    load_evals(&open_store()?).map_err(|e| e.to_string())
}

#[tauri::command]
fn save_eval(eval: EvalCase) -> Result<(), String> {
    specbox_core::save_eval(&open_store()?, eval).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_eval(id: String) -> Result<(), String> {
    remove_eval(&open_store()?, &id).map_err(|e| e.to_string())
}

#[tauri::command]
fn run_evals() -> Result<Vec<EvalResult>, String> {
    run_eval_suite(&open_store()?).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_workflows() -> Result<Vec<ToolWorkflow>, String> {
    load_workflows(&open_store()?).map_err(|e| e.to_string())
}

#[tauri::command]
fn save_workflow(workflow: ToolWorkflow) -> Result<(), String> {
    specbox_core::save_workflow(&open_store()?, workflow).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_workflow(id: String) -> Result<(), String> {
    remove_workflow(&open_store()?, &id).map_err(|e| e.to_string())
}

#[tauri::command]
fn run_workflow(id: String) -> Result<WorkflowRunResult, String> {
    run_workflow_by_id(&open_store()?, &id).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_hooks() -> Result<Vec<HookRule>, String> {
    load_hooks(&open_store()?).map_err(|e| e.to_string())
}

#[tauri::command]
fn save_hook(hook: HookRule) -> Result<(), String> {
    specbox_core::save_hook(&open_store()?, hook).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_hook(id: String) -> Result<(), String> {
    remove_hook(&open_store()?, &id).map_err(|e| e.to_string())
}

#[tauri::command]
fn auto_switch_profile(workspace: Option<String>) -> Result<Option<String>, String> {
    let dir = workspace
        .map(PathBuf::from)
        .ok_or_else(|| "Select a workspace first".to_string())?;
    specbox_core::auto_switch_profile(&open_store()?, &dir).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_telemetry() -> Result<TelemetrySummary, String> {
    compute_telemetry(&open_store()?).map_err(|e| e.to_string())
}

#[tauri::command]
fn discover_local_models() -> LocalInferenceReport {
    specbox_core::discover_local_models()
}

#[tauri::command]
fn pull_local_model(model: String) -> Result<String, String> {
    pull_ollama_model(&model).map_err(|e| e.to_string())
}

#[tauri::command]
fn run_agent_prompt(req: AgentRunRequest) -> Result<AgentRunResult, String> {
    specbox_core::run_agent_prompt(&open_store()?, &req).map_err(|e| e.to_string())
}

#[tauri::command]
fn compare_profiles(profile_a: String, profile_b: String) -> Result<ProfileComparison, String> {
    specbox_core::compare_profiles(&open_store()?, &profile_a, &profile_b).map_err(|e| e.to_string())
}

#[tauri::command]
fn run_ci_gate(
    max_tokens: Option<usize>,
    strict_security: bool,
    with_evals: bool,
) -> Result<CiGateReport, String> {
    specbox_core::run_ci_gate(&open_store()?, None, max_tokens, strict_security, with_evals)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn scan_project(workspace: Option<String>) -> Result<ProjectScanReport, String> {
    let dir = workspace
        .map(PathBuf::from)
        .ok_or_else(|| "Select a workspace first".to_string())?;
    Ok(specbox_core::scan_project(&dir))
}

#[tauri::command]
fn lint_rules_and_skills() -> Result<LintReport, String> {
    specbox_core::lint_rules_and_skills(&open_store()?).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_schedules() -> Result<Vec<ScheduledJob>, String> {
    load_schedules(&open_store()?).map_err(|e| e.to_string())
}

#[tauri::command]
fn save_schedule(job: ScheduledJob) -> Result<(), String> {
    specbox_core::save_schedule(&open_store()?, job).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_schedule(id: String) -> Result<(), String> {
    remove_schedule(&open_store()?, &id).map_err(|e| e.to_string())
}

#[tauri::command]
fn run_schedule_now(id: String) -> Result<ScheduleRunResult, String> {
    specbox_core::run_schedule_now(&open_store()?, &home_dir()?, &id).map_err(|e| e.to_string())
}

#[tauri::command]
fn export_encrypted_vault(passphrase: String, path: String) -> Result<usize, String> {
    specbox_core::export_encrypted_vault(&open_store()?, &passphrase, &PathBuf::from(path))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn import_encrypted_vault(passphrase: String, path: String) -> Result<usize, String> {
    specbox_core::import_encrypted_vault(&open_store()?, &passphrase, &PathBuf::from(path))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn run_agent_arena(req_a: AgentRunRequest, req_b: AgentRunRequest) -> Result<ArenaResult, String> {
    specbox_core::run_agent_arena(&open_store()?, &req_a, &req_b).map_err(|e| e.to_string())
}

#[tauri::command]
fn install_skill_npx(pkg: String, name: Option<String>) -> Result<String, String> {
    let (skill_name, _) =
        install_skill_from_npx(&open_store()?, &pkg, name.as_deref()).map_err(|e| e.to_string())?;
    Ok(skill_name)
}

#[derive(Serialize)]
struct SkillsSettingsDto {
    skills_dir: String,
    central_skills_dir: Option<String>,
    skill_sync_mode: SkillSyncMode,
}

#[tauri::command]
fn get_skills_settings() -> Result<SkillsSettingsDto, String> {
    let store = open_store()?;
    let cfg = store.load_config().map_err(|e| e.to_string())?;
    Ok(SkillsSettingsDto {
        skills_dir: store.skills_dir().display().to_string(),
        central_skills_dir: cfg.central_skills_dir.map(|p| p.display().to_string()),
        skill_sync_mode: cfg.skill_sync_mode,
    })
}

#[tauri::command]
fn set_skills_settings(
    central_skills_dir: Option<String>,
    skill_sync_mode: Option<SkillSyncMode>,
) -> Result<(), String> {
    let store = open_store()?;
    let mut cfg = store.load_config().map_err(|e| e.to_string())?;
    cfg.central_skills_dir = central_skills_dir
        .filter(|p| !p.trim().is_empty())
        .map(PathBuf::from);
    if let Some(m) = skill_sync_mode {
        cfg.skill_sync_mode = m;
    }
    if let Some(ref d) = cfg.central_skills_dir {
        std::fs::create_dir_all(d).map_err(|e| e.to_string())?;
    }
    store.save_config(&cfg).map_err(|e| e.to_string())
}

#[tauri::command]
fn migrate_skills_dir(new_dir: String) -> Result<usize, String> {
    open_store()?
        .migrate_skills_to_dir(PathBuf::from(new_dir))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn auto_fix_secrets() -> Result<usize, String> {
    auto_fix_plaintext_secrets(&open_store()?).map_err(|e| e.to_string())
}

#[tauri::command]
fn export_starter_pack(profile_name: String) -> Result<String, String> {
    let pack = specbox_core::export_starter_pack(&open_store()?, &profile_name)
        .map_err(|e| e.to_string())?;
    serde_json::to_string_pretty(&pack).map_err(|e| e.to_string())
}

#[tauri::command]
fn import_starter_pack(json_str: String) -> Result<usize, String> {
    let pack: StarterPack = serde_json::from_str(&json_str).map_err(|e| e.to_string())?;
    specbox_core::import_starter_pack(&open_store()?, pack).map_err(|e| e.to_string())
}

#[tauri::command]
fn get_resource_graph() -> Result<ResourceGraph, String> {
    build_resource_graph(&open_store()?).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_prompts() -> Result<Vec<PromptTemplate>, String> {
    load_prompts(&open_store()?).map_err(|e| e.to_string())
}

#[tauri::command]
fn save_prompt(prompt: PromptTemplate) -> Result<(), String> {
    specbox_core::save_prompt(&open_store()?, prompt).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_prompt(id: String) -> Result<(), String> {
    remove_prompt(&open_store()?, &id).map_err(|e| e.to_string())
}

#[tauri::command]
fn detect_envs_fresh() -> EnvDiscoveryReport {
    detect_environments_fresh()
}

#[tauri::command]
fn list_managed_agents() -> Result<Vec<ManagedAgent>, String> {
    load_managed_agents(&open_store()?).map_err(|e| e.to_string())
}

#[tauri::command]
fn save_managed_agent(agent: ManagedAgent) -> Result<(), String> {
    specbox_core::save_managed_agent(&open_store()?, agent).map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_managed_agent(id: String) -> Result<(), String> {
    remove_managed_agent(&open_store()?, &id).map_err(|e| e.to_string())
}

#[tauri::command]
fn list_agent_tasks() -> Result<Vec<AgentTask>, String> {
    load_agent_tasks(&open_store()?).map_err(|e| e.to_string())
}

#[tauri::command]
fn create_agent_task(
    title: String,
    prompt: String,
    agent_id: Option<String>,
) -> Result<AgentTask, String> {
    specbox_core::create_agent_task(&open_store()?, title, prompt, agent_id)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn delete_agent_task(id: String) -> Result<(), String> {
    remove_agent_task(&open_store()?, &id).map_err(|e| e.to_string())
}

#[tauri::command]
fn run_agent_task(id: String) -> Result<AgentTask, String> {
    specbox_core::run_agent_task(&open_store()?, &id).map_err(|e| e.to_string())
}

#[tauri::command]
fn run_agent_pipeline(
    agent_ids: Vec<String>,
    initial_prompt: String,
) -> Result<Vec<AgentTask>, String> {
    specbox_core::run_agent_pipeline(&open_store()?, &agent_ids, &initial_prompt)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn run_all_queued_tasks() -> Result<Vec<AgentTask>, String> {
    specbox_core::run_all_queued_tasks(&open_store()?).map_err(|e| e.to_string())
}

#[tauri::command]
fn run_continuous_goal_loop(
    agent_id: Option<String>,
    goal: String,
    max_iterations: usize,
    stop_phrase: String,
) -> Result<Vec<AgentTask>, String> {
    specbox_core::run_continuous_goal_loop(
        &open_store()?,
        agent_id,
        &goal,
        max_iterations,
        &stop_phrase,
    )
    .map_err(|e| e.to_string())
}

#[tauri::command]
fn clear_completed_tasks() -> Result<usize, String> {
    specbox_core::clear_completed_tasks(&open_store()?).map_err(|e| e.to_string())
}

#[tauri::command]
fn requeue_task(id: String) -> Result<AgentTask, String> {
    specbox_core::requeue_task(&open_store()?, &id).map_err(|e| e.to_string())
}

#[tauri::command]
fn retry_failed_tasks() -> Result<Vec<AgentTask>, String> {
    specbox_core::retry_failed_tasks(&open_store()?).map_err(|e| e.to_string())
}

#[tauri::command]
fn reset_stuck_running_tasks() -> Result<usize, String> {
    specbox_core::reset_stuck_running_tasks(&open_store()?).map_err(|e| e.to_string())
}

#[tauri::command]
fn export_tasks_markdown() -> Result<String, String> {
    specbox_core::export_tasks_markdown(&open_store()?).map_err(|e| e.to_string())
}

#[tauri::command]
fn request_cancel_runs() -> Result<(), String> {
    specbox_core::request_cancel_runs();
    Ok(())
}

#[tauri::command]
fn compute_cost_ledger() -> Result<specbox_core::LedgerSummary, String> {
    specbox_core::compute_cost_ledger(&open_store()?).map_err(|e| e.to_string())
}

#[tauri::command]
fn pin_all_skills() -> Result<usize, String> {
    specbox_core::pin_all_skills(&open_store()?).map_err(|e| e.to_string())
}

#[tauri::command]
fn verify_skill_integrity() -> Result<specbox_core::SkillIntegrityReport, String> {
    specbox_core::verify_skill_integrity(&open_store()?).map_err(|e| e.to_string())
}

fn main() {
    use tauri::menu::{Menu, MenuItem};
    use tauri::tray::TrayIconBuilder;
    use tauri::Manager;

    tauri::Builder::default()
        .setup(|app| {
            let show = MenuItem::with_id(app, "show", "Show SpecBox", true, None::<&str>)?;
            let sync_item = MenuItem::with_id(app, "sync", "Sync All Agents", true, None::<&str>)?;
            let default_prof = MenuItem::with_id(app, "prof_default", "Profile: default", true, None::<&str>)?;
            let audit_item = MenuItem::with_id(app, "audit", "Run Security Audit", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show, &sync_item, &default_prof, &audit_item, &quit])?;

            let mut builder = TrayIconBuilder::new()
                .menu(&menu)
                .tooltip("SpecBox — AI Control Plane")
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(win) = app.get_webview_window("main") {
                            let _ = win.show();
                            let _ = win.set_focus();
                        }
                    }
                    "sync" => {
                        let _ = sync_now(false, None);
                    }
                    "prof_default" => {
                        let _ = set_active_profile("default".to_string());
                        let _ = sync_now(false, None);
                    }
                    "audit" => {
                        let _ = run_security_audit();
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                });
            if let Some(icon) = app.default_window_icon() {
                builder = builder.icon(icon.clone());
            }
            let _ = builder.build(app);
            std::thread::spawn(|| loop {
                std::thread::sleep(std::time::Duration::from_secs(60));
                if let (Ok(store), Ok(home)) = (open_store(), home_dir()) {
                    let _ = specbox_core::run_due_schedules(&store, &home);
                }
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            init_store,
            get_status,
            list_mcps,
            upsert_mcp,
            set_mcp_enabled,
            remove_mcp,
            check_mcp,
            get_tools_cache,
            get_skill_rule_targets,
            set_skill_targets,
            set_rule_targets,
            set_mcp_targets,
            list_skills,
            set_skill_enabled,
            create_skill,
            remove_skill,
            read_skill_content,
            write_skill_content,
            install_skill_git,
            list_rules,
            upsert_rule,
            set_rule_enabled,
            remove_rule,
            list_memories,
            add_memory,
            remove_memory,
            list_profiles,
            set_active_profile,
            create_profile,
            update_profile,
            list_targets,
            set_target_enabled,
            list_secrets,
            save_secret,
            delete_secret,
            sync_now,
            import_targets,
            run_doctor,
            get_agents,
            preview_diffs,
            add_custom_target,
            set_custom_target_enabled,
            remove_custom_target,
            list_workspaces,
            add_workspace,
            remove_workspace,
            api_list_snapshots,
            api_rollback_snapshot,
            read_file_preview,
            open_path_in_os,
            launch_agent,
            get_backup_status,
            api_backup_init,
            api_backup_push,
            api_backup_pull,
            list_sandboxes,
            detect_envs,
            save_sandbox,
            delete_sandbox,
            register_self_mcp,
            list_sdks,
            detect_sdks,
            save_sdk,
            delete_sdk,
            run_security_audit,
            get_disabled_tools,
            set_tool_enabled,
            api_export_bundle,
            api_import_bundle,
            get_drift,
            call_mcp_tool,
            get_guardrails,
            save_guardrails,
            get_audit_log,
            get_context_budget,
            sandbox_action,
            search_remote_registry,
            export_team_manifest,
            import_team_manifest,
            list_evals,
            save_eval,
            delete_eval,
            run_evals,
            list_workflows,
            save_workflow,
            delete_workflow,
            run_workflow,
            list_hooks,
            save_hook,
            delete_hook,
            auto_switch_profile,
            get_telemetry,
            discover_local_models,
            pull_local_model,
            run_agent_prompt,
            compare_profiles,
            run_ci_gate,
            scan_project,
            lint_rules_and_skills,
            list_schedules,
            save_schedule,
            delete_schedule,
            run_schedule_now,
            export_encrypted_vault,
            import_encrypted_vault,
            run_agent_arena,
            install_skill_npx,
            get_skills_settings,
            set_skills_settings,
            migrate_skills_dir,
            auto_fix_secrets,
            export_starter_pack,
            import_starter_pack,
            get_resource_graph,
            list_prompts,
            save_prompt,
            delete_prompt,
            detect_envs_fresh,
            list_managed_agents,
            save_managed_agent,
            delete_managed_agent,
            list_agent_tasks,
            create_agent_task,
            delete_agent_task,
            run_agent_task,
            run_agent_pipeline,
            run_all_queued_tasks,
            run_continuous_goal_loop,
            clear_completed_tasks,
            requeue_task,
            retry_failed_tasks,
            reset_stuck_running_tasks,
            export_tasks_markdown,
            request_cancel_runs,
            compute_cost_ledger,
            pin_all_skills,
            verify_skill_integrity,
        ])
        .run(tauri::generate_context!())
        .expect("error while running SpecBox desktop app");
}
