use axum::{
    extract::{Path, State},
    http::{header, StatusCode},
    response::{IntoResponse, Response},
    routing::{get, post},
    Json, Router,
};
use include_dir::{include_dir, Dir};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::Arc;

use specbox_core::{
    analyze_context_budget, auto_fix_plaintext_secrets, auto_switch_profile, backup_init, backup_pull, backup_push,
    backup_status, build_resource_graph, call_mcp_tool, check_drift, clear_completed_tasks,
    compare_profiles, compute_cost_ledger, compute_telemetry,
    create_agent_task, detect_environments, detect_environments_fresh, detect_workspace_sdks, discover_local_models, doctor, export_bundle,
    export_encrypted_vault, export_starter_pack, export_tasks_markdown, export_team_manifest, import_bundle, import_encrypted_vault,
    import_from_targets, import_starter_pack, import_team_manifest, inspect_agents, install_skill_from_git,
    install_skill_from_npx, lint_rules_and_skills, list_secret_keys, list_snapshots, load_agent_tasks, load_audit_log, load_environments,
    load_evals, load_guardrails, load_hooks, load_managed_agents, load_prompts, load_schedules, load_sdks, load_tools_cache,
    load_workflows, pin_all_skills, preview_sync_diffs, probe_mcp, pull_ollama_model, remove_agent_task, remove_eval, remove_hook,
    remove_managed_agent, remove_prompt, remove_sandbox, remove_schedule, remove_sdk, remove_secret, remove_workflow, request_cancel_runs, requeue_task, reset_stuck_running_tasks, retry_failed_tasks, rollback_snapshot,
    run_agent_arena, run_agent_pipeline, run_agent_prompt, run_agent_task, run_all_queued_tasks,
    run_ci_gate, run_continuous_goal_loop, run_eval_suite, run_sandbox_action,
    run_schedule_now, run_workflow_by_id, save_eval, save_guardrails, save_hook, save_managed_agent, save_prompt, save_schedule,
    save_tools_cache_entry, save_workflow, scan_project, search_remote_registry, security_audit,
    set_secret, sync_all, upsert_sandbox, upsert_sdk, verify_skill_integrity, AgentRunRequest, AgentRunResult, AgentTask, ArenaResult,
    AuditEntry, CiGateReport, ContextBudgetReport, CustomTarget, DriftItem, EnvKind, EvalCase,
    EvalResult, GuardrailsConfig, HookRule, LedgerSummary, LintReport, LocalInferenceReport, ManagedAgent, McpConfigFormat,
    McpServer, MemoryScope, PortableBundle, Profile, ProfileComparison, ProjectScanReport, PromptTemplate,
    RemoteRegistryItem, ResourceGraph, SandboxActionResult, SandboxEnv, ScheduleRunResult, ScheduledJob, SdkEntry,
    SdkLanguage, SecurityFinding, SkillIntegrityReport, SkillSyncMode, StarterPack, Store, TargetId, TelemetrySummary, ToolCallResult, ToolWorkflow,
    WorkflowRunResult,
};

static FRONTEND_DIST: Dir = include_dir!("$CARGO_MANIFEST_DIR/../specbox-app/frontend/dist");

#[derive(Clone)]
struct AppState {
    root: Option<PathBuf>,
}

impl AppState {
    fn store_root(&self) -> Result<PathBuf, (StatusCode, String)> {
        match &self.root {
            Some(r) => Ok(r.clone()),
            None => Store::default_root().map_err(err500),
        }
    }

    fn open_store(&self) -> Result<Store, (StatusCode, String)> {
        Store::open(self.store_root()?).map_err(err500)
    }

    fn home_dir(&self) -> Result<PathBuf, (StatusCode, String)> {
        let root = Store::default_root().map_err(err500)?;
        root.parent()
            .map(|p| p.to_path_buf())
            .ok_or_else(|| (StatusCode::INTERNAL_SERVER_ERROR, "No home dir".into()))
    }
}

fn err500(e: impl ToString) -> (StatusCode, String) {
    (StatusCode::INTERNAL_SERVER_ERROR, e.to_string())
}

pub async fn run_server(root: Option<PathBuf>, port: u16) -> anyhow::Result<()> {
    let state = Arc::new(AppState { root });

    let app = Router::new()
        .route("/api/init_store", post(init_store))
        .route("/api/get_status", post(get_status))
        .route("/api/get_agents", post(get_agents))
        .route("/api/set_target_enabled", post(set_target_enabled))
        .route("/api/add_custom_target", post(add_custom_target))
        .route("/api/set_custom_target_enabled", post(set_custom_target_enabled))
        .route("/api/remove_custom_target", post(remove_custom_target))
        .route("/api/list_workspaces", post(list_workspaces))
        .route("/api/add_workspace", post(add_workspace))
        .route("/api/remove_workspace", post(remove_workspace))
        .route("/api/list_mcps", post(list_mcps))
        .route("/api/upsert_mcp", post(upsert_mcp))
        .route("/api/set_mcp_enabled", post(set_mcp_enabled))
        .route("/api/set_mcp_targets", post(set_mcp_targets))
        .route("/api/remove_mcp", post(remove_mcp))
        .route("/api/check_mcp", post(check_mcp))
        .route("/api/get_tools_cache", post(api_get_tools_cache))
        .route("/api/get_skill_rule_targets", post(api_get_skill_rule_targets))
        .route("/api/set_skill_targets", post(api_set_skill_targets))
        .route("/api/set_rule_targets", post(api_set_rule_targets))
        .route("/api/list_skills", post(list_skills))
        .route("/api/set_skill_enabled", post(set_skill_enabled))
        .route("/api/create_skill", post(create_skill))
        .route("/api/remove_skill", post(remove_skill))
        .route("/api/read_skill_content", post(read_skill_content))
        .route("/api/write_skill_content", post(write_skill_content))
        .route("/api/install_skill_git", post(install_skill_git))
        .route("/api/list_rules", post(list_rules))
        .route("/api/upsert_rule", post(upsert_rule))
        .route("/api/set_rule_enabled", post(set_rule_enabled))
        .route("/api/remove_rule", post(remove_rule))
        .route("/api/list_memories", post(list_memories))
        .route("/api/add_memory", post(add_memory))
        .route("/api/remove_memory", post(remove_memory))
        .route("/api/list_profiles", post(list_profiles))
        .route("/api/set_active_profile", post(set_active_profile))
        .route("/api/create_profile", post(create_profile))
        .route("/api/update_profile", post(update_profile))
        .route("/api/list_secrets", post(list_secrets))
        .route("/api/save_secret", post(save_secret))
        .route("/api/delete_secret", post(delete_secret))
        .route("/api/sync_now", post(sync_now))
        .route("/api/preview_diffs", post(preview_diffs))
        .route("/api/list_snapshots", post(api_list_snapshots))
        .route("/api/rollback_snapshot", post(api_rollback_snapshot))
        .route("/api/import_targets", post(import_targets))
        .route("/api/run_doctor", post(run_doctor))
        .route("/api/read_file_preview", post(api_read_file_preview))
        .route("/api/open_path_in_os", post(api_open_path_in_os))
        .route("/api/launch_agent", post(api_launch_agent))
        .route("/api/get_backup_status", post(api_get_backup_status))
        .route("/api/backup_init", post(api_backup_init_route))
        .route("/api/backup_push", post(api_backup_push_route))
        .route("/api/backup_pull", post(api_backup_pull_route))
        .route("/api/list_sandboxes", post(api_list_sandboxes))
        .route("/api/detect_envs", post(api_detect_envs))
        .route("/api/save_sandbox", post(api_save_sandbox))
        .route("/api/delete_sandbox", post(api_delete_sandbox))
        .route("/api/register_self_mcp", post(api_register_self_mcp))
        .route("/api/list_sdks", post(api_list_sdks))
        .route("/api/detect_sdks", post(api_detect_sdks))
        .route("/api/save_sdk", post(api_save_sdk))
        .route("/api/delete_sdk", post(api_delete_sdk))
        .route("/api/run_security_audit", post(api_run_security_audit))
        .route("/api/get_disabled_tools", post(api_get_disabled_tools))
        .route("/api/set_tool_enabled", post(api_set_tool_enabled))
        .route("/api/export_bundle", post(api_export_bundle_route))
        .route("/api/import_bundle", post(api_import_bundle_route))
        .route("/api/get_drift", post(api_get_drift))
        .route("/api/call_mcp_tool", post(api_call_mcp_tool))
        .route("/api/get_guardrails", post(api_get_guardrails))
        .route("/api/save_guardrails", post(api_save_guardrails))
        .route("/api/get_audit_log", post(api_get_audit_log))
        .route("/api/get_context_budget", post(api_get_context_budget))
        .route("/api/sandbox_action", post(api_sandbox_action))
        .route("/api/search_remote_registry", post(api_search_remote_registry))
        .route("/api/export_team_manifest", post(api_export_team_manifest))
        .route("/api/import_team_manifest", post(api_import_team_manifest))
        .route("/api/list_evals", post(api_list_evals))
        .route("/api/save_eval", post(api_save_eval))
        .route("/api/delete_eval", post(api_delete_eval))
        .route("/api/run_evals", post(api_run_evals))
        .route("/api/list_workflows", post(api_list_workflows))
        .route("/api/save_workflow", post(api_save_workflow))
        .route("/api/delete_workflow", post(api_delete_workflow))
        .route("/api/run_workflow", post(api_run_workflow))
        .route("/api/list_hooks", post(api_list_hooks))
        .route("/api/save_hook", post(api_save_hook))
        .route("/api/delete_hook", post(api_delete_hook))
        .route("/api/auto_switch_profile", post(api_auto_switch_profile))
        .route("/api/get_telemetry", post(api_get_telemetry))
        .route("/api/discover_local_models", post(api_discover_local_models))
        .route("/api/pull_local_model", post(api_pull_local_model))
        .route("/api/run_agent_prompt", post(api_run_agent_prompt))
        .route("/api/compare_profiles", post(api_compare_profiles))
        .route("/api/run_ci_gate", post(api_run_ci_gate))
        .route("/api/scan_project", post(api_scan_project))
        .route("/api/lint_rules_and_skills", post(api_lint_rules_and_skills))
        .route("/api/list_schedules", post(api_list_schedules))
        .route("/api/save_schedule", post(api_save_schedule))
        .route("/api/delete_schedule", post(api_delete_schedule))
        .route("/api/run_schedule_now", post(api_run_schedule_now))
        .route("/api/export_encrypted_vault", post(api_export_encrypted_vault))
        .route("/api/import_encrypted_vault", post(api_import_encrypted_vault))
        .route("/api/run_agent_arena", post(api_run_agent_arena))
        .route("/api/install_skill_npx", post(api_install_skill_npx))
        .route("/api/get_skills_settings", post(api_get_skills_settings))
        .route("/api/set_skills_settings", post(api_set_skills_settings))
        .route("/api/migrate_skills_dir", post(api_migrate_skills_dir))
        .route("/api/auto_fix_secrets", post(api_auto_fix_secrets))
        .route("/api/export_starter_pack", post(api_export_starter_pack))
        .route("/api/import_starter_pack", post(api_import_starter_pack))
        .route("/api/get_resource_graph", post(api_get_resource_graph))
        .route("/api/list_prompts", post(api_list_prompts))
        .route("/api/save_prompt", post(api_save_prompt))
        .route("/api/delete_prompt", post(api_delete_prompt))
        .route("/api/detect_envs_fresh", post(api_detect_envs_fresh))
        .route("/api/list_managed_agents", post(api_list_managed_agents))
        .route("/api/save_managed_agent", post(api_save_managed_agent))
        .route("/api/delete_managed_agent", post(api_delete_managed_agent))
        .route("/api/list_agent_tasks", post(api_list_agent_tasks))
        .route("/api/create_agent_task", post(api_create_agent_task))
        .route("/api/delete_agent_task", post(api_delete_agent_task))
        .route("/api/run_agent_task", post(api_run_agent_task))
        .route("/api/run_agent_pipeline", post(api_run_agent_pipeline))
        .route("/api/run_all_queued_tasks", post(api_run_all_queued_tasks))
        .route("/api/run_continuous_goal_loop", post(api_run_continuous_goal_loop))
        .route("/api/clear_completed_tasks", post(api_clear_completed_tasks))
        .route("/api/requeue_task", post(api_requeue_task))
        .route("/api/retry_failed_tasks", post(api_retry_failed_tasks))
        .route("/api/reset_stuck_running_tasks", post(api_reset_stuck_running_tasks))
        .route("/api/export_tasks_markdown", post(api_export_tasks_markdown))
        .route("/api/request_cancel_runs", post(api_request_cancel_runs))
        .route("/api/compute_cost_ledger", post(api_compute_cost_ledger))
        .route("/api/pin_all_skills", post(api_pin_all_skills))
        .route("/api/verify_skill_integrity", post(api_verify_skill_integrity))
        .route("/api/trigger", post(api_trigger))
        .route("/", get(serve_index))
        .route("/{*path}", get(serve_static))
        .with_state(state);

    let addr = format!("127.0.0.1:{port}");
    println!("SpecBox web UI running at http://{addr}");
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}

async fn serve_index() -> Response {
    serve_asset("index.html")
}

async fn serve_static(Path(path): Path<String>) -> Response {
    serve_asset(path.trim_start_matches('/'))
}

fn serve_asset(path: &str) -> Response {
    let file = FRONTEND_DIST
        .get_file(path)
        .or_else(|| FRONTEND_DIST.get_file("index.html"));
    let Some(file) = file else {
        return (StatusCode::NOT_FOUND, "Not found").into_response();
    };
    let mime = if path.ends_with(".js") {
        "application/javascript"
    } else if path.ends_with(".css") {
        "text/css"
    } else if path.ends_with(".svg") {
        "image/svg+xml"
    } else {
        "text/html; charset=utf-8"
    };
    ([(header::CONTENT_TYPE, mime)], file.contents()).into_response()
}

#[derive(Deserialize, Default)]
struct WorkspaceReq {
    workspace: Option<String>,
}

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

async fn init_store(State(s): State<Arc<AppState>>) -> Result<Json<StatusDto>, (StatusCode, String)> {
    Store::init(s.store_root()?).map_err(err500)?;
    get_status(State(s), Json(WorkspaceReq::default())).await
}

async fn get_status(
    State(s): State<Arc<AppState>>,
    Json(req): Json<WorkspaceReq>,
) -> Result<Json<StatusDto>, (StatusCode, String)> {
    let root = s.store_root()?;
    let Ok(store) = Store::open(root.clone()) else {
        return Ok(Json(StatusDto {
            initialized: false,
            store_path: root.display().to_string(),
            active_profile: "default".into(),
            targets: vec![],
            mcp_count: 0,
            skill_count: 0,
            rule_count: 0,
            memory_count: 0,
            last_sync: None,
        }));
    };
    let cfg = store.load_config().map_err(err500)?;
    let ws = req.workspace.map(PathBuf::from);
    let bundle = store.resolve_bundle(ws.as_deref()).map_err(err500)?;
    let state = store.load_state().map_err(err500)?;
    Ok(Json(StatusDto {
        initialized: true,
        store_path: store.root().display().to_string(),
        active_profile: bundle.profile_name,
        targets: cfg.targets,
        mcp_count: bundle.mcps.len(),
        skill_count: bundle.skills.len(),
        rule_count: bundle.rules.len(),
        memory_count: bundle.memories.len(),
        last_sync: state.last_sync.map(|t| t.to_rfc3339()),
    }))
}

async fn get_agents(State(s): State<Arc<AppState>>) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let res = inspect_agents(&s.open_store()?, &s.home_dir()?).map_err(err500)?;
    Ok(Json(serde_json::to_value(res).map_err(err500)?))
}

#[derive(Deserialize)]
struct TargetToggleReq {
    target: String,
    enabled: bool,
}
async fn set_target_enabled(State(s): State<Arc<AppState>>, Json(r): Json<TargetToggleReq>) -> Result<Json<()>, (StatusCode, String)> {
    let target: TargetId = r.target.parse().map_err(err500)?;
    let store = s.open_store()?;
    let mut cfg = store.load_config().map_err(err500)?;
    if r.enabled {
        if !cfg.targets.contains(&target) {
            cfg.targets.push(target);
        }
    } else {
        cfg.targets.retain(|t| *t != target);
    }
    store.save_config(&cfg).map_err(err500)?;
    Ok(Json(()))
}

#[derive(Deserialize)]
struct CustomTargetReq {
    id: String,
    display_name: String,
    mcp_config_path: String,
    mcp_format: McpConfigFormat,
    skills_dir: Option<String>,
    instructions_file: Option<String>,
}
async fn add_custom_target(State(s): State<Arc<AppState>>, Json(r): Json<CustomTargetReq>) -> Result<Json<()>, (StatusCode, String)> {
    s.open_store()?
        .add_custom_target(CustomTarget {
            id: r.id,
            display_name: r.display_name,
            mcp_config_path: PathBuf::from(r.mcp_config_path),
            mcp_format: r.mcp_format,
            skills_dir: r.skills_dir.filter(|x| !x.trim().is_empty()).map(PathBuf::from),
            instructions_file: r.instructions_file.filter(|x| !x.trim().is_empty()).map(PathBuf::from),
            enabled: true,
        })
        .map_err(err500)?;
    Ok(Json(()))
}

#[derive(Deserialize)]
struct CustomToggleReq { id: String, enabled: bool }
async fn set_custom_target_enabled(State(s): State<Arc<AppState>>, Json(r): Json<CustomToggleReq>) -> Result<Json<()>, (StatusCode, String)> {
    s.open_store()?.set_custom_target_enabled(&r.id, r.enabled).map_err(err500)?;
    Ok(Json(()))
}

#[derive(Deserialize)]
struct IdReq { id: String }
async fn remove_custom_target(State(s): State<Arc<AppState>>, Json(r): Json<IdReq>) -> Result<Json<()>, (StatusCode, String)> {
    s.open_store()?.remove_custom_target(&r.id).map_err(err500)?;
    Ok(Json(()))
}

async fn list_workspaces(State(s): State<Arc<AppState>>) -> Result<Json<Vec<String>>, (StatusCode, String)> {
    let ws = s.open_store()?.list_workspaces().map_err(err500)?;
    Ok(Json(ws.into_iter().map(|p| p.display().to_string()).collect()))
}

#[derive(Deserialize)]
struct PathReq { path: String }
async fn add_workspace(State(s): State<Arc<AppState>>, Json(r): Json<PathReq>) -> Result<Json<()>, (StatusCode, String)> {
    s.open_store()?.add_workspace(PathBuf::from(r.path)).map_err(err500)?;
    Ok(Json(()))
}
async fn remove_workspace(State(s): State<Arc<AppState>>, Json(r): Json<PathReq>) -> Result<Json<()>, (StatusCode, String)> {
    s.open_store()?.remove_workspace(&PathBuf::from(r.path)).map_err(err500)?;
    Ok(Json(()))
}

async fn list_mcps(State(s): State<Arc<AppState>>) -> Result<Json<BTreeMap<String, McpServer>>, (StatusCode, String)> {
    Ok(Json(s.open_store()?.load_mcps().map_err(err500)?.servers))
}

#[derive(Deserialize)]
struct UpsertMcpReq {
    name: String,
    command: Option<String>,
    args: Vec<String>,
    #[serde(default)]
    env: BTreeMap<String, String>,
    url: Option<String>,
    #[serde(default)]
    headers: BTreeMap<String, String>,
    description: Option<String>,
}
async fn upsert_mcp(State(s): State<Arc<AppState>>, Json(r): Json<UpsertMcpReq>) -> Result<Json<()>, (StatusCode, String)> {
    let store = s.open_store()?;
    let existing_targets = store
        .load_mcps()
        .ok()
        .and_then(|reg| reg.servers.get(&r.name).and_then(|srv| srv.targets.clone()));
    store
        .upsert_mcp(
            &r.name,
            McpServer {
                enabled: true,
                description: r.description,
                command: r.command.filter(|x| !x.trim().is_empty()),
                args: r.args,
                env: r.env,
                url: r.url.filter(|x| !x.trim().is_empty()),
                headers: r.headers,
                targets: existing_targets,
            },
        )
        .map_err(err500)?;
    Ok(Json(()))
}

#[derive(Deserialize)]
struct NameEnabledReq { name: String, enabled: bool }
async fn set_mcp_enabled(State(s): State<Arc<AppState>>, Json(r): Json<NameEnabledReq>) -> Result<Json<()>, (StatusCode, String)> {
    s.open_store()?.set_mcp_enabled(&r.name, r.enabled).map_err(err500)?;
    Ok(Json(()))
}

#[derive(Deserialize)]
struct McpTargetsReq { name: String, targets: Option<Vec<TargetId>> }
async fn set_mcp_targets(State(s): State<Arc<AppState>>, Json(r): Json<McpTargetsReq>) -> Result<Json<()>, (StatusCode, String)> {
    s.open_store()?.set_mcp_targets(&r.name, r.targets).map_err(err500)?;
    Ok(Json(()))
}

#[derive(Deserialize)]
struct NameReq { name: String }
async fn remove_mcp(State(s): State<Arc<AppState>>, Json(r): Json<NameReq>) -> Result<Json<()>, (StatusCode, String)> {
    s.open_store()?.remove_mcp(&r.name).map_err(err500)?;
    Ok(Json(()))
}

async fn check_mcp(State(s): State<Arc<AppState>>, Json(r): Json<NameReq>) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let store = s.open_store()?;
    let reg = store.load_mcps().map_err(err500)?;
    let srv = reg.servers.get(&r.name).ok_or_else(|| (StatusCode::NOT_FOUND, "not found".into()))?;
    let res = probe_mcp(&r.name, srv);
    let _ = save_tools_cache_entry(&store, &res);
    Ok(Json(serde_json::to_value(res).map_err(err500)?))
}

async fn api_get_tools_cache(State(s): State<Arc<AppState>>) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    Ok(Json(serde_json::to_value(load_tools_cache(&s.open_store()?).map_err(err500)?).map_err(err500)?))
}

#[derive(Serialize)]
struct SkillRuleTargetsDto {
    skill_targets: BTreeMap<String, Vec<TargetId>>,
    rule_targets: BTreeMap<String, Vec<TargetId>>,
}
async fn api_get_skill_rule_targets(State(s): State<Arc<AppState>>) -> Result<Json<SkillRuleTargetsDto>, (StatusCode, String)> {
    let cfg = s.open_store()?.load_config().map_err(err500)?;
    Ok(Json(SkillRuleTargetsDto {
        skill_targets: cfg.skill_targets,
        rule_targets: cfg.rule_targets,
    }))
}
async fn api_set_skill_targets(State(s): State<Arc<AppState>>, Json(r): Json<McpTargetsReq>) -> Result<Json<()>, (StatusCode, String)> {
    s.open_store()?.set_skill_targets(&r.name, r.targets).map_err(err500)?;
    Ok(Json(()))
}
async fn api_set_rule_targets(State(s): State<Arc<AppState>>, Json(r): Json<McpTargetsReq>) -> Result<Json<()>, (StatusCode, String)> {
    s.open_store()?.set_rule_targets(&r.name, r.targets).map_err(err500)?;
    Ok(Json(()))
}

async fn list_skills(State(s): State<Arc<AppState>>) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    Ok(Json(serde_json::to_value(s.open_store()?.list_skills().map_err(err500)?).map_err(err500)?))
}
async fn set_skill_enabled(State(s): State<Arc<AppState>>, Json(r): Json<NameEnabledReq>) -> Result<Json<()>, (StatusCode, String)> {
    s.open_store()?.set_skill_enabled(&r.name, r.enabled).map_err(err500)?;
    Ok(Json(()))
}
#[derive(Deserialize)]
struct CreateSkillReq { name: String, description: Option<String> }
async fn create_skill(State(s): State<Arc<AppState>>, Json(r): Json<CreateSkillReq>) -> Result<Json<()>, (StatusCode, String)> {
    s.open_store()?.create_skill_template(&r.name, r.description.as_deref()).map_err(err500)?;
    Ok(Json(()))
}
async fn remove_skill(State(s): State<Arc<AppState>>, Json(r): Json<NameReq>) -> Result<Json<()>, (StatusCode, String)> {
    s.open_store()?.remove_skill(&r.name).map_err(err500)?;
    Ok(Json(()))
}
async fn read_skill_content(State(s): State<Arc<AppState>>, Json(r): Json<NameReq>) -> Result<Json<String>, (StatusCode, String)> {
    Ok(Json(s.open_store()?.read_skill_content(&r.name).map_err(err500)?))
}
#[derive(Deserialize)]
struct WriteContentReq { name: String, content: String }
async fn write_skill_content(State(s): State<Arc<AppState>>, Json(r): Json<WriteContentReq>) -> Result<Json<()>, (StatusCode, String)> {
    s.open_store()?.write_skill_content(&r.name, &r.content).map_err(err500)?;
    Ok(Json(()))
}
#[derive(Deserialize)]
struct InstallSkillGitReq { url: String, path: Option<String>, name: Option<String> }
async fn install_skill_git(State(s): State<Arc<AppState>>, Json(r): Json<InstallSkillGitReq>) -> Result<Json<String>, (StatusCode, String)> {
    let (name, _) = install_skill_from_git(&s.open_store()?, &r.url, r.path.as_deref(), r.name.as_deref()).map_err(err500)?;
    Ok(Json(name))
}

async fn list_rules(State(s): State<Arc<AppState>>) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    Ok(Json(serde_json::to_value(s.open_store()?.list_rules().map_err(err500)?).map_err(err500)?))
}
async fn upsert_rule(State(s): State<Arc<AppState>>, Json(r): Json<WriteContentReq>) -> Result<Json<()>, (StatusCode, String)> {
    s.open_store()?.upsert_rule(&r.name, &r.content).map_err(err500)?;
    Ok(Json(()))
}
async fn set_rule_enabled(State(s): State<Arc<AppState>>, Json(r): Json<NameEnabledReq>) -> Result<Json<()>, (StatusCode, String)> {
    s.open_store()?.set_rule_enabled(&r.name, r.enabled).map_err(err500)?;
    Ok(Json(()))
}
async fn remove_rule(State(s): State<Arc<AppState>>, Json(r): Json<NameReq>) -> Result<Json<()>, (StatusCode, String)> {
    s.open_store()?.remove_rule(&r.name).map_err(err500)?;
    Ok(Json(()))
}

async fn list_memories(State(s): State<Arc<AppState>>) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    Ok(Json(serde_json::to_value(s.open_store()?.load_memories().map_err(err500)?.entries).map_err(err500)?))
}
#[derive(Deserialize)]
struct AddMemReq { title: String, content: String, tags: Vec<String> }
async fn add_memory(State(s): State<Arc<AppState>>, Json(r): Json<AddMemReq>) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let entry = s.open_store()?.add_memory(r.title, r.content, MemoryScope::Global, None, r.tags).map_err(err500)?;
    Ok(Json(serde_json::to_value(entry).map_err(err500)?))
}
async fn remove_memory(State(s): State<Arc<AppState>>, Json(r): Json<IdReq>) -> Result<Json<()>, (StatusCode, String)> {
    s.open_store()?.remove_memory(&r.id).map_err(err500)?;
    Ok(Json(()))
}

async fn list_profiles(State(s): State<Arc<AppState>>) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    Ok(Json(serde_json::to_value(s.open_store()?.list_profiles().map_err(err500)?).map_err(err500)?))
}
async fn set_active_profile(State(s): State<Arc<AppState>>, Json(r): Json<NameReq>) -> Result<Json<()>, (StatusCode, String)> {
    s.open_store()?.set_active_profile(&r.name).map_err(err500)?;
    Ok(Json(()))
}
async fn create_profile(State(s): State<Arc<AppState>>, Json(r): Json<CreateSkillReq>) -> Result<Json<()>, (StatusCode, String)> {
    s.open_store()?.save_profile(&Profile { name: r.name, description: r.description, ..Default::default() }).map_err(err500)?;
    Ok(Json(()))
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct UpdateProfileReq {
    name: String,
    mcps: Option<Vec<String>>,
    skills: Option<Vec<String>>,
    rules: Option<Vec<String>>,
    memory_tags: Option<Vec<String>>,
}
async fn update_profile(State(s): State<Arc<AppState>>, Json(r): Json<UpdateProfileReq>) -> Result<Json<()>, (StatusCode, String)> {
    let store = s.open_store()?;
    let mut p = store.load_profile(&r.name).map_err(err500)?;
    p.mcps = r.mcps;
    p.skills = r.skills;
    p.rules = r.rules;
    p.memory_tags = r.memory_tags;
    store.save_profile(&p).map_err(err500)?;
    Ok(Json(()))
}

async fn list_secrets(State(s): State<Arc<AppState>>) -> Result<Json<Vec<String>>, (StatusCode, String)> {
    Ok(Json(list_secret_keys(&s.open_store()?).map_err(err500)?))
}
#[derive(Deserialize)]
struct SaveSecretReq { key: String, value: String }
async fn save_secret(State(s): State<Arc<AppState>>, Json(r): Json<SaveSecretReq>) -> Result<Json<()>, (StatusCode, String)> {
    set_secret(&s.open_store()?, &r.key, &r.value).map_err(err500)?;
    Ok(Json(()))
}
#[derive(Deserialize)]
struct KeyReq { key: String }
async fn delete_secret(State(s): State<Arc<AppState>>, Json(r): Json<KeyReq>) -> Result<Json<()>, (StatusCode, String)> {
    remove_secret(&s.open_store()?, &r.key).map_err(err500)?;
    Ok(Json(()))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SyncReq {
    dry_run: bool,
    workspace: Option<String>,
}
async fn sync_now(State(s): State<Arc<AppState>>, Json(r): Json<SyncReq>) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let ws = r.workspace.map(PathBuf::from);
    let rep = sync_all(&s.open_store()?, &s.home_dir()?, ws.as_deref(), r.dry_run, None).map_err(err500)?;
    Ok(Json(serde_json::to_value(rep).map_err(err500)?))
}
async fn preview_diffs(State(s): State<Arc<AppState>>, Json(r): Json<WorkspaceReq>) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    let ws = r.workspace.map(PathBuf::from);
    let d = preview_sync_diffs(&s.open_store()?, &s.home_dir()?, ws.as_deref()).map_err(err500)?;
    Ok(Json(serde_json::to_value(d).map_err(err500)?))
}
async fn api_list_snapshots(State(s): State<Arc<AppState>>) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    Ok(Json(serde_json::to_value(list_snapshots(&s.open_store()?).map_err(err500)?).map_err(err500)?))
}
async fn api_rollback_snapshot(State(s): State<Arc<AppState>>, Json(r): Json<IdReq>) -> Result<Json<usize>, (StatusCode, String)> {
    Ok(Json(rollback_snapshot(&s.open_store()?, &r.id).map_err(err500)?))
}
#[derive(Serialize)]
struct ImportDto { imported_mcps: usize, imported_skills: usize, skipped_existing: usize }
async fn import_targets(State(s): State<Arc<AppState>>) -> Result<Json<ImportDto>, (StatusCode, String)> {
    let rep = import_from_targets(&s.open_store()?, &s.home_dir()?).map_err(err500)?;
    Ok(Json(ImportDto { imported_mcps: rep.imported_mcps.len(), imported_skills: rep.imported_skills.len(), skipped_existing: rep.skipped_existing }))
}
#[derive(Serialize)]
struct DoctorDto { category: String, name: String, ok: bool, detail: String }
async fn run_doctor(State(s): State<Arc<AppState>>) -> Result<Json<Vec<DoctorDto>>, (StatusCode, String)> {
    let checks = doctor(&s.open_store()?, &s.home_dir()?).map_err(err500)?;
    Ok(Json(checks.into_iter().map(|c| DoctorDto { category: c.category, name: c.name, ok: c.ok, detail: c.detail }).collect()))
}

async fn api_read_file_preview(Json(r): Json<PathReq>) -> Result<Json<String>, (StatusCode, String)> {
    Ok(Json(std::fs::read_to_string(&r.path).map_err(err500)?))
}

async fn api_open_path_in_os(Json(r): Json<PathReq>) -> Result<Json<()>, (StatusCode, String)> {
    #[cfg(target_os = "windows")]
    let mut cmd = {
        let mut c = specbox_core::hidden_command("cmd");
        c.args(["/C", "start", "", &r.path]);
        c
    };
    #[cfg(target_os = "macos")]
    let mut cmd = {
        let mut c = std::process::Command::new("open");
        c.arg(&r.path);
        c
    };
    #[cfg(not(any(target_os = "windows", target_os = "macos")))]
    let mut cmd = {
        let mut c = std::process::Command::new("xdg-open");
        c.arg(&r.path);
        c
    };
    cmd.spawn().map_err(err500)?;
    Ok(Json(()))
}

#[derive(Deserialize)]
struct SlugReq { slug: String }
async fn api_launch_agent(Json(r): Json<SlugReq>) -> Result<Json<()>, (StatusCode, String)> {
    let bin = match r.slug.as_str() {
        "claude-code" => "claude",
        "opencode" => "opencode",
        "codex" => "codex",
        "gemini-cli" => "gemini",
        "cursor" => "cursor",
        "windsurf" => "windsurf",
        "antigravity" => "antigravity",
        other => other,
    };
    std::process::Command::new(bin).spawn().map_err(err500)?;
    Ok(Json(()))
}

async fn api_get_backup_status(State(s): State<Arc<AppState>>) -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    Ok(Json(serde_json::to_value(backup_status(&s.open_store()?).map_err(err500)?).map_err(err500)?))
}

#[derive(Deserialize)]
struct RemoteReq { remote: String }
async fn api_backup_init_route(State(s): State<Arc<AppState>>, Json(r): Json<RemoteReq>) -> Result<Json<()>, (StatusCode, String)> {
    backup_init(&s.open_store()?, &r.remote).map_err(err500)?;
    Ok(Json(()))
}

#[derive(Deserialize)]
struct MsgReq { message: Option<String> }
async fn api_backup_push_route(State(s): State<Arc<AppState>>, Json(r): Json<MsgReq>) -> Result<Json<String>, (StatusCode, String)> {
    Ok(Json(backup_push(&s.open_store()?, r.message.as_deref()).map_err(err500)?))
}

async fn api_backup_pull_route(State(s): State<Arc<AppState>>) -> Result<Json<String>, (StatusCode, String)> {
    Ok(Json(backup_pull(&s.open_store()?).map_err(err500)?))
}

async fn api_list_sandboxes(State(s): State<Arc<AppState>>) -> Result<Json<Vec<SandboxEnv>>, (StatusCode, String)> {
    Ok(Json(load_environments(&s.open_store()?).map_err(err500)?.sandboxes))
}

async fn api_detect_envs() -> Result<Json<serde_json::Value>, (StatusCode, String)> {
    Ok(Json(serde_json::to_value(detect_environments()).map_err(err500)?))
}

#[derive(Deserialize)]
struct SaveSandboxReq {
    id: String,
    name: String,
    kind: EnvKind,
    path: Option<String>,
    target: Option<String>,
    notes: Option<String>,
}
async fn api_save_sandbox(State(s): State<Arc<AppState>>, Json(r): Json<SaveSandboxReq>) -> Result<Json<()>, (StatusCode, String)> {
    upsert_sandbox(
        &s.open_store()?,
        SandboxEnv {
            id: r.id,
            name: r.name,
            kind: r.kind,
            path: r.path.filter(|x| !x.trim().is_empty()),
            target: r.target.filter(|x| !x.trim().is_empty()),
            notes: r.notes.filter(|x| !x.trim().is_empty()),
            env: BTreeMap::new(),
            enabled: true,
        },
    ).map_err(err500)?;
    Ok(Json(()))
}

async fn api_delete_sandbox(State(s): State<Arc<AppState>>, Json(r): Json<IdReq>) -> Result<Json<()>, (StatusCode, String)> {
    remove_sandbox(&s.open_store()?, &r.id).map_err(err500)?;
    Ok(Json(()))
}

async fn api_register_self_mcp(State(s): State<Arc<AppState>>) -> Result<Json<()>, (StatusCode, String)> {
    s.open_store()?.upsert_mcp(
        "specbox",
        McpServer {
            enabled: true,
            description: Some("SpecBox introspection MCP server (tools, agents, skills, mcps, memory, sandboxes)".into()),
            command: Some("specbox".into()),
            args: vec!["mcp-server".into()],
            env: BTreeMap::new(),
            url: None,
            headers: BTreeMap::new(),
            targets: None,
        },
    ).map_err(err500)?;
    Ok(Json(()))
}

async fn api_list_sdks(State(s): State<Arc<AppState>>) -> Result<Json<Vec<SdkEntry>>, (StatusCode, String)> {
    Ok(Json(load_sdks(&s.open_store()?).map_err(err500)?.sdks))
}

async fn api_detect_sdks(Json(r): Json<WorkspaceReq>) -> Result<Json<Vec<SdkEntry>>, (StatusCode, String)> {
    let dir = r.workspace.map(PathBuf::from).or_else(|| std::env::current_dir().ok()).unwrap_or_else(|| PathBuf::from("."));
    Ok(Json(detect_workspace_sdks(&dir)))
}

#[derive(Deserialize)]
struct SaveSdkReq {
    id: String,
    name: String,
    language: SdkLanguage,
    package: String,
    env_key: Option<String>,
    notes: Option<String>,
}
async fn api_save_sdk(State(s): State<Arc<AppState>>, Json(r): Json<SaveSdkReq>) -> Result<Json<()>, (StatusCode, String)> {
    upsert_sdk(
        &s.open_store()?,
        SdkEntry {
            id: r.id,
            name: r.name,
            language: r.language,
            package: r.package,
            version: None,
            docs_url: None,
            env_key: r.env_key.filter(|x| !x.trim().is_empty()),
            notes: r.notes.filter(|x| !x.trim().is_empty()),
            enabled: true,
        },
    ).map_err(err500)?;
    Ok(Json(()))
}

async fn api_delete_sdk(State(s): State<Arc<AppState>>, Json(r): Json<IdReq>) -> Result<Json<()>, (StatusCode, String)> {
    remove_sdk(&s.open_store()?, &r.id).map_err(err500)?;
    Ok(Json(()))
}

async fn api_run_security_audit(State(s): State<Arc<AppState>>) -> Result<Json<Vec<SecurityFinding>>, (StatusCode, String)> {
    Ok(Json(security_audit(&s.open_store()?).map_err(err500)?))
}

async fn api_get_disabled_tools(State(s): State<Arc<AppState>>) -> Result<Json<Vec<String>>, (StatusCode, String)> {
    Ok(Json(s.open_store()?.load_config().map_err(err500)?.disabled_tools))
}

#[derive(Deserialize)]
struct ToolToggleReq { mcp: String, tool: String, enabled: bool }
async fn api_set_tool_enabled(State(s): State<Arc<AppState>>, Json(r): Json<ToolToggleReq>) -> Result<Json<()>, (StatusCode, String)> {
    s.open_store()?.set_tool_enabled(&r.mcp, &r.tool, r.enabled).map_err(err500)?;
    Ok(Json(()))
}

async fn api_export_bundle_route(State(s): State<Arc<AppState>>) -> Result<Json<String>, (StatusCode, String)> {
    let b = export_bundle(&s.open_store()?).map_err(err500)?;
    Ok(Json(serde_json::to_string_pretty(&b).map_err(err500)?))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ImportBundleReq { json_str: String }
async fn api_import_bundle_route(State(s): State<Arc<AppState>>, Json(r): Json<ImportBundleReq>) -> Result<Json<usize>, (StatusCode, String)> {
    let b: PortableBundle = serde_json::from_str(&r.json_str).map_err(err500)?;
    Ok(Json(import_bundle(&s.open_store()?, b).map_err(err500)?))
}

async fn api_get_drift(State(s): State<Arc<AppState>>) -> Result<Json<Vec<DriftItem>>, (StatusCode, String)> {
    Ok(Json(check_drift(&s.open_store()?).map_err(err500)?))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CallToolReq {
    mcp: String,
    tool: String,
    arguments: serde_json::Value,
}
async fn api_call_mcp_tool(State(s): State<Arc<AppState>>, Json(r): Json<CallToolReq>) -> Result<Json<ToolCallResult>, (StatusCode, String)> {
    Ok(Json(call_mcp_tool(&s.open_store()?, &r.mcp, &r.tool, r.arguments, "playground").map_err(err500)?))
}

async fn api_get_guardrails(State(s): State<Arc<AppState>>) -> Result<Json<GuardrailsConfig>, (StatusCode, String)> {
    Ok(Json(load_guardrails(&s.open_store()?).map_err(err500)?))
}

#[derive(Deserialize)]
struct SaveGuardrailsReq { config: GuardrailsConfig }
async fn api_save_guardrails(State(s): State<Arc<AppState>>, Json(r): Json<SaveGuardrailsReq>) -> Result<Json<()>, (StatusCode, String)> {
    save_guardrails(&s.open_store()?, &r.config).map_err(err500)?;
    Ok(Json(()))
}

#[derive(Deserialize, Default)]
struct AuditReq { limit: Option<usize> }
async fn api_get_audit_log(State(s): State<Arc<AppState>>, Json(r): Json<AuditReq>) -> Result<Json<Vec<AuditEntry>>, (StatusCode, String)> {
    Ok(Json(load_audit_log(&s.open_store()?, r.limit.unwrap_or(50)).map_err(err500)?))
}

async fn api_get_context_budget(State(s): State<Arc<AppState>>, Json(r): Json<WorkspaceReq>) -> Result<Json<ContextBudgetReport>, (StatusCode, String)> {
    let proj = r.workspace.as_deref().map(PathBuf::from);
    Ok(Json(analyze_context_budget(&s.open_store()?, proj.as_deref()).map_err(err500)?))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SandboxActionReq {
    id: String,
    action: String,
    command: Option<String>,
}
async fn api_sandbox_action(State(s): State<Arc<AppState>>, Json(r): Json<SandboxActionReq>) -> Result<Json<SandboxActionResult>, (StatusCode, String)> {
    Ok(Json(run_sandbox_action(&s.open_store()?, &r.id, &r.action, r.command.as_deref()).map_err(err500)?))
}

#[derive(Deserialize)]
struct RegistrySearchReq { query: String, kind: String }
async fn api_search_remote_registry(Json(r): Json<RegistrySearchReq>) -> Result<Json<Vec<RemoteRegistryItem>>, (StatusCode, String)> {
    Ok(Json(search_remote_registry(&r.query, &r.kind).map_err(err500)?))
}

async fn api_export_team_manifest(State(s): State<Arc<AppState>>, Json(r): Json<WorkspaceReq>) -> Result<Json<String>, (StatusCode, String)> {
    let dir = r.workspace.map(PathBuf::from).ok_or((StatusCode::BAD_REQUEST, "Select a workspace first".to_string()))?;
    let p = export_team_manifest(&s.open_store()?, &dir).map_err(err500)?;
    Ok(Json(p.display().to_string()))
}

async fn api_import_team_manifest(State(s): State<Arc<AppState>>, Json(r): Json<WorkspaceReq>) -> Result<Json<usize>, (StatusCode, String)> {
    let dir = r.workspace.map(PathBuf::from).ok_or((StatusCode::BAD_REQUEST, "Select a workspace first".to_string()))?;
    Ok(Json(import_team_manifest(&s.open_store()?, &dir).map_err(err500)?))
}

async fn api_list_evals(State(s): State<Arc<AppState>>) -> Result<Json<Vec<EvalCase>>, (StatusCode, String)> {
    Ok(Json(load_evals(&s.open_store()?).map_err(err500)?))
}
#[derive(Deserialize)]
struct SaveEvalReq { eval: EvalCase }
async fn api_save_eval(State(s): State<Arc<AppState>>, Json(r): Json<SaveEvalReq>) -> Result<Json<()>, (StatusCode, String)> {
    save_eval(&s.open_store()?, r.eval).map_err(err500)?;
    Ok(Json(()))
}
async fn api_delete_eval(State(s): State<Arc<AppState>>, Json(r): Json<IdReq>) -> Result<Json<()>, (StatusCode, String)> {
    remove_eval(&s.open_store()?, &r.id).map_err(err500)?;
    Ok(Json(()))
}
async fn api_run_evals(State(s): State<Arc<AppState>>) -> Result<Json<Vec<EvalResult>>, (StatusCode, String)> {
    Ok(Json(run_eval_suite(&s.open_store()?).map_err(err500)?))
}

async fn api_list_workflows(State(s): State<Arc<AppState>>) -> Result<Json<Vec<ToolWorkflow>>, (StatusCode, String)> {
    Ok(Json(load_workflows(&s.open_store()?).map_err(err500)?))
}
#[derive(Deserialize)]
struct SaveWorkflowReq { workflow: ToolWorkflow }
async fn api_save_workflow(State(s): State<Arc<AppState>>, Json(r): Json<SaveWorkflowReq>) -> Result<Json<()>, (StatusCode, String)> {
    save_workflow(&s.open_store()?, r.workflow).map_err(err500)?;
    Ok(Json(()))
}
async fn api_delete_workflow(State(s): State<Arc<AppState>>, Json(r): Json<IdReq>) -> Result<Json<()>, (StatusCode, String)> {
    remove_workflow(&s.open_store()?, &r.id).map_err(err500)?;
    Ok(Json(()))
}
async fn api_run_workflow(State(s): State<Arc<AppState>>, Json(r): Json<IdReq>) -> Result<Json<WorkflowRunResult>, (StatusCode, String)> {
    Ok(Json(run_workflow_by_id(&s.open_store()?, &r.id).map_err(err500)?))
}

async fn api_list_hooks(State(s): State<Arc<AppState>>) -> Result<Json<Vec<HookRule>>, (StatusCode, String)> {
    Ok(Json(load_hooks(&s.open_store()?).map_err(err500)?))
}
#[derive(Deserialize)]
struct SaveHookReq { hook: HookRule }
async fn api_save_hook(State(s): State<Arc<AppState>>, Json(r): Json<SaveHookReq>) -> Result<Json<()>, (StatusCode, String)> {
    save_hook(&s.open_store()?, r.hook).map_err(err500)?;
    Ok(Json(()))
}
async fn api_delete_hook(State(s): State<Arc<AppState>>, Json(r): Json<IdReq>) -> Result<Json<()>, (StatusCode, String)> {
    remove_hook(&s.open_store()?, &r.id).map_err(err500)?;
    Ok(Json(()))
}

async fn api_auto_switch_profile(State(s): State<Arc<AppState>>, Json(r): Json<WorkspaceReq>) -> Result<Json<Option<String>>, (StatusCode, String)> {
    let dir = r.workspace.map(PathBuf::from).ok_or((StatusCode::BAD_REQUEST, "Select a workspace first".to_string()))?;
    Ok(Json(auto_switch_profile(&s.open_store()?, &dir).map_err(err500)?))
}

async fn api_get_telemetry(State(s): State<Arc<AppState>>) -> Result<Json<TelemetrySummary>, (StatusCode, String)> {
    Ok(Json(compute_telemetry(&s.open_store()?).map_err(err500)?))
}

async fn api_discover_local_models() -> Result<Json<LocalInferenceReport>, (StatusCode, String)> {
    Ok(Json(discover_local_models()))
}

#[derive(Deserialize)]
struct PullModelReq { model: String }
async fn api_pull_local_model(Json(r): Json<PullModelReq>) -> Result<Json<String>, (StatusCode, String)> {
    Ok(Json(pull_ollama_model(&r.model).map_err(err500)?))
}

#[derive(Deserialize)]
struct AgentPromptReq { req: AgentRunRequest }
async fn api_run_agent_prompt(State(s): State<Arc<AppState>>, Json(r): Json<AgentPromptReq>) -> Result<Json<AgentRunResult>, (StatusCode, String)> {
    Ok(Json(run_agent_prompt(&s.open_store()?, &r.req).map_err(err500)?))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CompareReq { profile_a: String, profile_b: String }
async fn api_compare_profiles(State(s): State<Arc<AppState>>, Json(r): Json<CompareReq>) -> Result<Json<ProfileComparison>, (StatusCode, String)> {
    Ok(Json(compare_profiles(&s.open_store()?, &r.profile_a, &r.profile_b).map_err(err500)?))
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct CiGateReq {
    max_tokens: Option<usize>,
    strict_security: bool,
    with_evals: bool,
}
async fn api_run_ci_gate(State(s): State<Arc<AppState>>, Json(r): Json<CiGateReq>) -> Result<Json<CiGateReport>, (StatusCode, String)> {
    Ok(Json(run_ci_gate(&s.open_store()?, None, r.max_tokens, r.strict_security, r.with_evals).map_err(err500)?))
}

async fn api_scan_project(Json(r): Json<WorkspaceReq>) -> Result<Json<ProjectScanReport>, (StatusCode, String)> {
    let dir = r.workspace.map(PathBuf::from).ok_or((StatusCode::BAD_REQUEST, "Select a workspace first".to_string()))?;
    Ok(Json(scan_project(&dir)))
}

async fn api_lint_rules_and_skills(State(s): State<Arc<AppState>>) -> Result<Json<LintReport>, (StatusCode, String)> {
    Ok(Json(lint_rules_and_skills(&s.open_store()?).map_err(err500)?))
}

async fn api_list_schedules(State(s): State<Arc<AppState>>) -> Result<Json<Vec<ScheduledJob>>, (StatusCode, String)> {
    Ok(Json(load_schedules(&s.open_store()?).map_err(err500)?))
}
#[derive(Deserialize)]
struct SaveScheduleReq { job: ScheduledJob }
async fn api_save_schedule(State(s): State<Arc<AppState>>, Json(r): Json<SaveScheduleReq>) -> Result<Json<()>, (StatusCode, String)> {
    save_schedule(&s.open_store()?, r.job).map_err(err500)?;
    Ok(Json(()))
}
async fn api_delete_schedule(State(s): State<Arc<AppState>>, Json(r): Json<IdReq>) -> Result<Json<()>, (StatusCode, String)> {
    remove_schedule(&s.open_store()?, &r.id).map_err(err500)?;
    Ok(Json(()))
}
async fn api_run_schedule_now(State(s): State<Arc<AppState>>, Json(r): Json<IdReq>) -> Result<Json<ScheduleRunResult>, (StatusCode, String)> {
    Ok(Json(run_schedule_now(&s.open_store()?, &s.home_dir()?, &r.id).map_err(err500)?))
}

#[derive(Deserialize)]
struct VaultReq { passphrase: String, path: String }
async fn api_export_encrypted_vault(State(s): State<Arc<AppState>>, Json(r): Json<VaultReq>) -> Result<Json<usize>, (StatusCode, String)> {
    Ok(Json(export_encrypted_vault(&s.open_store()?, &r.passphrase, &PathBuf::from(r.path)).map_err(err500)?))
}
async fn api_import_encrypted_vault(State(s): State<Arc<AppState>>, Json(r): Json<VaultReq>) -> Result<Json<usize>, (StatusCode, String)> {
    Ok(Json(import_encrypted_vault(&s.open_store()?, &r.passphrase, &PathBuf::from(r.path)).map_err(err500)?))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ArenaReq { req_a: AgentRunRequest, req_b: AgentRunRequest }
async fn api_run_agent_arena(State(s): State<Arc<AppState>>, Json(r): Json<ArenaReq>) -> Result<Json<ArenaResult>, (StatusCode, String)> {
    Ok(Json(run_agent_arena(&s.open_store()?, &r.req_a, &r.req_b).map_err(err500)?))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct NpxSkillReq {
    #[serde(alias = "package")]
    pkg: String,
    name: Option<String>,
}
async fn api_install_skill_npx(State(s): State<Arc<AppState>>, Json(r): Json<NpxSkillReq>) -> Result<Json<String>, (StatusCode, String)> {
    let (name, _) = install_skill_from_npx(&s.open_store()?, &r.pkg, r.name.as_deref()).map_err(err500)?;
    Ok(Json(name))
}

#[derive(Serialize)]
struct SkillsSettingsDto {
    skills_dir: String,
    central_skills_dir: Option<String>,
    skill_sync_mode: SkillSyncMode,
}
async fn api_get_skills_settings(State(s): State<Arc<AppState>>) -> Result<Json<SkillsSettingsDto>, (StatusCode, String)> {
    let store = s.open_store()?;
    let cfg = store.load_config().map_err(err500)?;
    Ok(Json(SkillsSettingsDto {
        skills_dir: store.skills_dir().display().to_string(),
        central_skills_dir: cfg.central_skills_dir.map(|p| p.display().to_string()),
        skill_sync_mode: cfg.skill_sync_mode,
    }))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SetSkillsSettingsReq {
    central_skills_dir: Option<String>,
    skill_sync_mode: Option<SkillSyncMode>,
}
async fn api_set_skills_settings(State(s): State<Arc<AppState>>, Json(r): Json<SetSkillsSettingsReq>) -> Result<Json<()>, (StatusCode, String)> {
    let store = s.open_store()?;
    let mut cfg = store.load_config().map_err(err500)?;
    cfg.central_skills_dir = r
        .central_skills_dir
        .filter(|p| !p.trim().is_empty())
        .map(PathBuf::from);
    if let Some(m) = r.skill_sync_mode {
        cfg.skill_sync_mode = m;
    }
    if let Some(ref d) = cfg.central_skills_dir {
        std::fs::create_dir_all(d).map_err(err500)?;
    }
    store.save_config(&cfg).map_err(err500)?;
    Ok(Json(()))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct MigrateSkillsReq { new_dir: String }
async fn api_migrate_skills_dir(State(s): State<Arc<AppState>>, Json(r): Json<MigrateSkillsReq>) -> Result<Json<usize>, (StatusCode, String)> {
    Ok(Json(s.open_store()?.migrate_skills_to_dir(PathBuf::from(r.new_dir)).map_err(err500)?))
}

async fn api_auto_fix_secrets(State(s): State<Arc<AppState>>) -> Result<Json<usize>, (StatusCode, String)> {
    Ok(Json(auto_fix_plaintext_secrets(&s.open_store()?).map_err(err500)?))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct ProfileNameReq { profile_name: String }
async fn api_export_starter_pack(State(s): State<Arc<AppState>>, Json(r): Json<ProfileNameReq>) -> Result<Json<String>, (StatusCode, String)> {
    let pack = export_starter_pack(&s.open_store()?, &r.profile_name).map_err(err500)?;
    Ok(Json(serde_json::to_string_pretty(&pack).map_err(err500)?))
}

async fn api_import_starter_pack(State(s): State<Arc<AppState>>, Json(r): Json<ImportBundleReq>) -> Result<Json<usize>, (StatusCode, String)> {
    let pack: StarterPack = serde_json::from_str(&r.json_str).map_err(err500)?;
    Ok(Json(import_starter_pack(&s.open_store()?, pack).map_err(err500)?))
}

async fn api_get_resource_graph(State(s): State<Arc<AppState>>) -> Result<Json<ResourceGraph>, (StatusCode, String)> {
    Ok(Json(build_resource_graph(&s.open_store()?).map_err(err500)?))
}

async fn api_list_prompts(State(s): State<Arc<AppState>>) -> Result<Json<Vec<PromptTemplate>>, (StatusCode, String)> {
    Ok(Json(load_prompts(&s.open_store()?).map_err(err500)?))
}

#[derive(Deserialize)]
struct SavePromptReq { prompt: PromptTemplate }
async fn api_save_prompt(State(s): State<Arc<AppState>>, Json(r): Json<SavePromptReq>) -> Result<Json<()>, (StatusCode, String)> {
    save_prompt(&s.open_store()?, r.prompt).map_err(err500)?;
    Ok(Json(()))
}

async fn api_delete_prompt(State(s): State<Arc<AppState>>, Json(r): Json<IdReq>) -> Result<Json<()>, (StatusCode, String)> {
    remove_prompt(&s.open_store()?, &r.id).map_err(err500)?;
    Ok(Json(()))
}

async fn api_detect_envs_fresh() -> Result<Json<specbox_core::EnvDiscoveryReport>, (StatusCode, String)> {
    Ok(Json(detect_environments_fresh()))
}

async fn api_list_managed_agents(State(s): State<Arc<AppState>>) -> Result<Json<Vec<ManagedAgent>>, (StatusCode, String)> {
    Ok(Json(load_managed_agents(&s.open_store()?).map_err(err500)?))
}
#[derive(Deserialize)]
struct SaveManagedAgentReq { agent: ManagedAgent }
async fn api_save_managed_agent(State(s): State<Arc<AppState>>, Json(r): Json<SaveManagedAgentReq>) -> Result<Json<()>, (StatusCode, String)> {
    save_managed_agent(&s.open_store()?, r.agent).map_err(err500)?;
    Ok(Json(()))
}
async fn api_delete_managed_agent(State(s): State<Arc<AppState>>, Json(r): Json<IdReq>) -> Result<Json<()>, (StatusCode, String)> {
    remove_managed_agent(&s.open_store()?, &r.id).map_err(err500)?;
    Ok(Json(()))
}

async fn api_list_agent_tasks(State(s): State<Arc<AppState>>) -> Result<Json<Vec<AgentTask>>, (StatusCode, String)> {
    Ok(Json(load_agent_tasks(&s.open_store()?).map_err(err500)?))
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct CreateTaskReq { title: String, prompt: String, agent_id: Option<String> }
async fn api_create_agent_task(State(s): State<Arc<AppState>>, Json(r): Json<CreateTaskReq>) -> Result<Json<AgentTask>, (StatusCode, String)> {
    Ok(Json(create_agent_task(&s.open_store()?, r.title, r.prompt, r.agent_id).map_err(err500)?))
}
async fn api_delete_agent_task(State(s): State<Arc<AppState>>, Json(r): Json<IdReq>) -> Result<Json<()>, (StatusCode, String)> {
    remove_agent_task(&s.open_store()?, &r.id).map_err(err500)?;
    Ok(Json(()))
}
async fn api_run_agent_task(State(s): State<Arc<AppState>>, Json(r): Json<IdReq>) -> Result<Json<AgentTask>, (StatusCode, String)> {
    Ok(Json(run_agent_task(&s.open_store()?, &r.id).map_err(err500)?))
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PipelineReq { agent_ids: Vec<String>, initial_prompt: String }
async fn api_run_agent_pipeline(State(s): State<Arc<AppState>>, Json(r): Json<PipelineReq>) -> Result<Json<Vec<AgentTask>>, (StatusCode, String)> {
    Ok(Json(run_agent_pipeline(&s.open_store()?, &r.agent_ids, &r.initial_prompt).map_err(err500)?))
}

async fn api_run_all_queued_tasks(State(s): State<Arc<AppState>>) -> Result<Json<Vec<AgentTask>>, (StatusCode, String)> {
    Ok(Json(run_all_queued_tasks(&s.open_store()?).map_err(err500)?))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GoalLoopReq {
    agent_id: Option<String>,
    goal: String,
    max_iterations: usize,
    stop_phrase: String,
}
async fn api_run_continuous_goal_loop(State(s): State<Arc<AppState>>, Json(r): Json<GoalLoopReq>) -> Result<Json<Vec<AgentTask>>, (StatusCode, String)> {
    Ok(Json(run_continuous_goal_loop(&s.open_store()?, r.agent_id, &r.goal, r.max_iterations, &r.stop_phrase).map_err(err500)?))
}

async fn api_clear_completed_tasks(State(s): State<Arc<AppState>>) -> Result<Json<usize>, (StatusCode, String)> {
    Ok(Json(clear_completed_tasks(&s.open_store()?).map_err(err500)?))
}

async fn api_requeue_task(State(s): State<Arc<AppState>>, Json(r): Json<IdReq>) -> Result<Json<AgentTask>, (StatusCode, String)> {
    Ok(Json(requeue_task(&s.open_store()?, &r.id).map_err(err500)?))
}

async fn api_retry_failed_tasks(State(s): State<Arc<AppState>>) -> Result<Json<Vec<AgentTask>>, (StatusCode, String)> {
    Ok(Json(retry_failed_tasks(&s.open_store()?).map_err(err500)?))
}

async fn api_reset_stuck_running_tasks(State(s): State<Arc<AppState>>) -> Result<Json<usize>, (StatusCode, String)> {
    Ok(Json(reset_stuck_running_tasks(&s.open_store()?).map_err(err500)?))
}

async fn api_export_tasks_markdown(State(s): State<Arc<AppState>>) -> Result<Json<String>, (StatusCode, String)> {
    Ok(Json(export_tasks_markdown(&s.open_store()?).map_err(err500)?))
}

async fn api_request_cancel_runs() -> Result<Json<()>, (StatusCode, String)> {
    request_cancel_runs();
    Ok(Json(()))
}

async fn api_compute_cost_ledger(State(s): State<Arc<AppState>>) -> Result<Json<LedgerSummary>, (StatusCode, String)> {
    Ok(Json(compute_cost_ledger(&s.open_store()?).map_err(err500)?))
}

async fn api_pin_all_skills(State(s): State<Arc<AppState>>) -> Result<Json<usize>, (StatusCode, String)> {
    Ok(Json(pin_all_skills(&s.open_store()?).map_err(err500)?))
}

async fn api_verify_skill_integrity(State(s): State<Arc<AppState>>) -> Result<Json<SkillIntegrityReport>, (StatusCode, String)> {
    Ok(Json(verify_skill_integrity(&s.open_store()?).map_err(err500)?))
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct TriggerReq {
    title: String,
    prompt: String,
    agent_id: Option<String>,
    #[serde(default)]
    run_now: bool,
}
async fn api_trigger(State(s): State<Arc<AppState>>, Json(r): Json<TriggerReq>) -> Result<Json<AgentTask>, (StatusCode, String)> {
    let store = s.open_store()?;
    let task = create_agent_task(&store, r.title, r.prompt, r.agent_id).map_err(err500)?;
    if r.run_now {
        return Ok(Json(run_agent_task(&store, &task.id).map_err(err500)?));
    }
    Ok(Json(task))
}
