pub mod adapters;
pub mod agent_runner;
pub mod backup;
pub mod budget;
pub mod ci;
pub mod environments;
pub mod error;
pub mod evals;
pub mod guardrails;
pub mod history;
pub mod hooks;
pub mod ide_sync;
pub mod ledger;
pub mod linter;
pub mod local_models;
pub mod mcp_server;
pub mod models;
pub mod orchestrator;
pub mod probe;
pub mod process_util;
pub mod prompts;
pub mod proxy;
pub mod registry;
pub mod resource_graph;
pub mod router;
pub mod scanner;
pub mod scheduler;
pub mod sdks;
pub mod secrets;
pub mod security;
pub mod skill_integrity;
pub mod store;
pub mod sync;
pub mod telemetry;
pub mod workflows;

pub use backup::{
    backup_init, backup_pull, backup_push, backup_status, export_bundle, export_starter_pack,
    import_bundle, import_starter_pack, install_skill_from_git, install_skill_from_npx,
    BackupStatus, PortableBundle, StarterPack,
};
pub use agent_runner::{run_agent_arena, run_agent_prompt, AgentRunRequest, AgentRunResult, ArenaResult};
pub use linter::{lint_rules_and_skills, LintIssue, LintReport};
pub use scanner::{scan_project, ProjectScanReport};
pub use scheduler::{
    load_schedules, remove_schedule, run_due_schedules, run_schedule_now, save_schedule,
    ScheduleRunResult, ScheduledJob,
};
pub use budget::{analyze_context_budget, compare_profiles, BudgetItem, ContextBudgetReport, ProfileComparison};
pub use ci::{run_ci_gate, CiCheck, CiGateReport};
pub use local_models::{discover_local_models, pull_ollama_model, LocalBackendStatus, LocalInferenceReport, LocalModelInfo};
pub use environments::{
    detect_environments, detect_environments_fresh, load_environments, remove_sandbox,
    run_sandbox_action, upsert_sandbox, DetectedRuntime, EnvDiscoveryReport, EnvKind,
    EnvironmentStore, SandboxActionResult, SandboxEnv,
};
pub use prompts::{load_prompts, remove_prompt, render_prompt, save_prompt, PromptTemplate};
pub use resource_graph::{build_resource_graph, ResourceGraph, ResourceLink};
pub use guardrails::{
    append_audit_log, evaluate_tool_policy, load_audit_log, load_guardrails, make_audit_entry,
    redact_sensitive_output, save_guardrails, AuditEntry, GuardrailsConfig, PolicyDecision,
    ToolPolicyAction, ToolPolicyRule,
};
pub use proxy::{call_mcp_tool, serve_mcp_proxy, ToolCallResult};
pub use registry::{
    export_team_manifest, import_team_manifest, search_remote_registry, RemoteRegistryItem,
    TeamManifest,
};
pub use error::{Result, SpecBoxError};
pub use evals::{load_evals, remove_eval, run_eval_suite, save_eval, EvalCase, EvalResult};
pub use history::{list_resource_revisions, read_resource_revision, save_resource_revision, RevisionInfo};
pub use hooks::{auto_switch_profile, load_hooks, remove_hook, run_hooks, save_hook, HookEvent, HookRule};
pub use ide_sync::{detect_ide_extensions, ensure_ai_gitignore, IdeExtensionReport};
pub use ledger::{compute_cost_ledger, LedgerRow, LedgerSummary};
pub use orchestrator::{
    clear_cancel_runs, clear_completed_tasks, create_agent_task, create_agent_task_with_deps,
    export_tasks_markdown, is_cancel_requested, load_agent_tasks, load_managed_agents,
    prune_old_tasks, remove_agent_task, remove_managed_agent, request_cancel_runs, requeue_task,
    reset_stuck_running_tasks, retry_failed_tasks, run_agent_pipeline, run_agent_task,
    run_all_queued_tasks, run_continuous_goal_loop, run_task_with_retries, save_managed_agent,
    task_dependencies_ready, AgentTask, ManagedAgent, TaskStatus,
};
pub use skill_integrity::{
    hash_skill_dir, pin_all_skills, verify_skill_integrity, SkillIntegrityEntry,
    SkillIntegrityReport, SkillIntegrityStatus,
};
pub use router::{load_model_router, run_routed_prompt, save_model_router, ModelEndpoint, ModelRouterConfig};
pub use telemetry::{compute_telemetry, McpTelemetryStat, TelemetrySummary};
pub use workflows::{
    load_workflows, remove_workflow, run_workflow_by_id, save_workflow, ToolWorkflow,
    WorkflowRunResult, WorkflowStep, WorkflowStepResult,
};
pub use mcp_server::{build_full_context, serve_mcp_stdio, SpecBoxContext};
pub use models::{
    CustomTarget, GlobalConfig, McpConfigFormat, McpRegistry, McpServer, MemoryEntry, MemoryScope,
    MemoryStore, Profile, ProjectConfig, ResolvedBundle, RuleEntry, SkillEntry, SkillSyncMode,
    SyncState, TargetId,
};
pub use probe::{load_tools_cache, probe_all_mcps, probe_mcp, save_tools_cache_entry, McpToolInfo, ProbeResult};
pub use process_util::hidden_command;
pub use sdks::{detect_workspace_sdks, load_sdks, remove_sdk, upsert_sdk, SdkEntry, SdkLanguage, SdkStore};
pub use secrets::{
    export_encrypted_vault, get_secret, import_encrypted_vault, list_secret_keys, remove_secret,
    resolve_mcp_secrets, set_secret,
};
pub use security::{
    auto_fix_plaintext_secrets, mask_mcp_secrets, security_audit, validate_safe_name,
    SecurityFinding,
};
pub use store::Store;
pub use sync::{
    check_drift, doctor, import_from_targets, inspect_agents, list_snapshots, preview_sync_diffs,
    prune_snapshots, rollback_snapshot, sync_all, AgentStatus, DoctorCheck, DriftItem, FileDiff,
    ImportReport, SnapshotInfo, SyncReport,
};
