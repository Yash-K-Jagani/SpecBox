import type {
  AgentRunRequest,
  AgentRunResult,
  AgentStatus,
  AgentTask,
  ArenaResult,
  AuditEntry,
  BackupStatus,
  CiGateReport,
  ContextBudgetReport,
  DoctorDto,
  DriftItem,
  EnvDiscoveryReport,
  EnvKind,
  EvalCase,
  EvalResult,
  FileDiff,
  GuardrailsConfig,
  HookRule,
  LintReport,
  LocalInferenceReport,
  ManagedAgent,
  McpServer,
  MemoryEntry,
  ProbeResult,
  Profile,
  ProfileComparison,
  ProjectScanReport,
  PromptTemplate,
  RemoteRegistryItem,
  ResourceGraph,
  RuleEntry,
  SandboxActionResult,
  SandboxEnv,
  ScheduleRunResult,
  ScheduledJob,
  SdkEntry,
  SdkLanguage,
  SecurityFinding,
  SkillEntry,
  SkillSyncMode,
  SkillsSettings,
  SnapshotInfo,
  StatusDto,
  SyncReportDto,
  TargetId,
  TelemetrySummary,
  ToolCallResult,
  ToolWorkflow,
  WorkflowRunResult,
} from "./types";

declare global {
  interface Window {
    __TAURI__?: {
      core: {
        invoke: <T>(cmd: string, args?: Record<string, unknown>) => Promise<T>;
      };
    };
  }
}

async function invoke<T>(cmd: string, args: Record<string, unknown> = {}): Promise<T> {
  if (window.__TAURI__?.core?.invoke) {
    return window.__TAURI__.core.invoke<T>(cmd, args);
  }
  const route = cmd === "api_list_snapshots"
    ? "list_snapshots"
    : cmd === "api_rollback_snapshot"
      ? "rollback_snapshot"
      : cmd === "api_backup_init"
        ? "backup_init"
        : cmd === "api_backup_push"
          ? "backup_push"
          : cmd === "api_backup_pull"
            ? "backup_pull"
            : cmd === "api_export_bundle"
              ? "export_bundle"
              : cmd === "api_import_bundle"
                ? "import_bundle"
                : cmd;
  const res = await fetch(`/api/${route}`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(args),
  });
  if (!res.ok) {
    throw new Error(await res.text());
  }
  return res.json() as Promise<T>;
}

export const api = {
  initStore: () => invoke<StatusDto>("init_store"),
  getStatus: (workspace: string | null = null) =>
    invoke<StatusDto>("get_status", { workspace }),
  getAgents: () => invoke<AgentStatus[]>("get_agents"),
  setTargetEnabled: (target: TargetId, enabled: boolean) =>
    invoke<void>("set_target_enabled", { target, enabled }),
  addCustomTarget: (payload: {
    id: string;
    displayName: string;
    mcpConfigPath: string;
    mcpFormat: "standard-json" | "opencode-json" | "codex-toml" | "vscode-json";
    skillsDir: string | null;
    instructionsFile: string | null;
  }) =>
    invoke<void>("add_custom_target", {
      id: payload.id,
      displayName: payload.displayName,
      display_name: payload.displayName,
      mcpConfigPath: payload.mcpConfigPath,
      mcp_config_path: payload.mcpConfigPath,
      mcpFormat: payload.mcpFormat,
      mcp_format: payload.mcpFormat,
      skillsDir: payload.skillsDir,
      skills_dir: payload.skillsDir,
      instructionsFile: payload.instructionsFile,
      instructions_file: payload.instructionsFile,
    }),
  setCustomTargetEnabled: (id: string, enabled: boolean) =>
    invoke<void>("set_custom_target_enabled", { id, enabled }),
  removeCustomTarget: (id: string) =>
    invoke<void>("remove_custom_target", { id }),

  listWorkspaces: () => invoke<string[]>("list_workspaces"),
  addWorkspace: (path: string) => invoke<void>("add_workspace", { path }),
  removeWorkspace: (path: string) => invoke<void>("remove_workspace", { path }),

  listMcps: () => invoke<Record<string, McpServer>>("list_mcps"),
  upsertMcp: (payload: {
    name: string;
    command: string | null;
    args: string[];
    env?: Record<string, string>;
    url: string | null;
    headers?: Record<string, string>;
    description: string | null;
  }) => invoke<void>("upsert_mcp", payload),
  setMcpEnabled: (name: string, enabled: boolean) =>
    invoke<void>("set_mcp_enabled", { name, enabled }),
  setMcpTargets: (name: string, targets: TargetId[] | null) =>
    invoke<void>("set_mcp_targets", { name, targets }),
  removeMcp: (name: string) => invoke<void>("remove_mcp", { name }),
  checkMcp: (name: string) => invoke<ProbeResult>("check_mcp", { name }),
  getToolsCache: () => invoke<Record<string, ProbeResult>>("get_tools_cache"),
  getSkillRuleTargets: () =>
    invoke<{
      skill_targets: Record<string, TargetId[]>;
      rule_targets: Record<string, TargetId[]>;
    }>("get_skill_rule_targets"),
  setSkillTargets: (name: string, targets: TargetId[] | null) =>
    invoke<void>("set_skill_targets", { name, targets }),
  setRuleTargets: (name: string, targets: TargetId[] | null) =>
    invoke<void>("set_rule_targets", { name, targets }),

  listSkills: () => invoke<SkillEntry[]>("list_skills"),
  setSkillEnabled: (name: string, enabled: boolean) =>
    invoke<void>("set_skill_enabled", { name, enabled }),
  createSkill: (name: string, description: string | null) =>
    invoke<void>("create_skill", { name, description }),
  removeSkill: (name: string) => invoke<void>("remove_skill", { name }),
  readSkillContent: (name: string) =>
    invoke<string>("read_skill_content", { name }),
  writeSkillContent: (name: string, content: string) =>
    invoke<void>("write_skill_content", { name, content }),
  installSkillGit: (url: string, path: string | null, name: string | null) =>
    invoke<string>("install_skill_git", { url, path, name }),

  listRules: () => invoke<RuleEntry[]>("list_rules"),
  upsertRule: (name: string, content: string) =>
    invoke<void>("upsert_rule", { name, content }),
  setRuleEnabled: (name: string, enabled: boolean) =>
    invoke<void>("set_rule_enabled", { name, enabled }),
  removeRule: (name: string) => invoke<void>("remove_rule", { name }),

  listMemories: () => invoke<MemoryEntry[]>("list_memories"),
  addMemory: (title: string, content: string, tags: string[]) =>
    invoke<MemoryEntry>("add_memory", { title, content, tags }),
  removeMemory: (id: string) => invoke<void>("remove_memory", { id }),

  listProfiles: () => invoke<Profile[]>("list_profiles"),
  setActiveProfile: (name: string) =>
    invoke<void>("set_active_profile", { name }),
  createProfile: (name: string, description: string | null) =>
    invoke<void>("create_profile", { name, description }),
  updateProfile: (payload: {
    name: string;
    mcps: string[] | null;
    skills: string[] | null;
    rules: string[] | null;
    memoryTags: string[] | null;
  }) => invoke<void>("update_profile", payload),

  listSecrets: () => invoke<string[]>("list_secrets"),
  saveSecret: (key: string, value: string) =>
    invoke<void>("save_secret", { key, value }),
  deleteSecret: (key: string) => invoke<void>("delete_secret", { key }),

  syncNow: (dryRun: boolean, workspace: string | null = null) =>
    invoke<SyncReportDto>("sync_now", { dryRun, workspace }),
  previewDiffs: (workspace: string | null = null) =>
    invoke<FileDiff[]>("preview_diffs", { workspace }),
  listSnapshots: () => invoke<SnapshotInfo[]>("api_list_snapshots"),
  rollbackSnapshot: (id: string) =>
    invoke<number>("api_rollback_snapshot", { id }),
  importTargets: () =>
    invoke<{ imported_mcps: number; imported_skills: number; skipped_existing: number }>(
      "import_targets"
    ),
  runDoctor: () => invoke<DoctorDto[]>("run_doctor"),
  readFilePreview: (path: string) =>
    invoke<string>("read_file_preview", { path }),
  openPathInOs: (path: string) =>
    invoke<void>("open_path_in_os", { path }),
  launchAgent: (slug: string) =>
    invoke<void>("launch_agent", { slug }),
  getBackupStatus: () =>
    invoke<BackupStatus>("get_backup_status"),
  backupInit: (remote: string) =>
    invoke<void>("api_backup_init", { remote }),
  backupPush: (message: string | null = null) =>
    invoke<string>("api_backup_push", { message }),
  backupPull: () =>
    invoke<string>("api_backup_pull"),
  listSandboxes: () =>
    invoke<SandboxEnv[]>("list_sandboxes"),
  detectEnvs: () =>
    invoke<EnvDiscoveryReport>("detect_envs"),
  saveSandbox: (payload: {
    id: string;
    name: string;
    kind: EnvKind;
    path: string | null;
    target: string | null;
    notes: string | null;
  }) => invoke<void>("save_sandbox", payload),
  deleteSandbox: (id: string) =>
    invoke<void>("delete_sandbox", { id }),
  registerSelfMcp: () =>
    invoke<void>("register_self_mcp"),
  listSdks: () =>
    invoke<SdkEntry[]>("list_sdks"),
  detectSdks: (workspace: string | null = null) =>
    invoke<SdkEntry[]>("detect_sdks", { workspace }),
  saveSdk: (payload: {
    id: string;
    name: string;
    language: SdkLanguage;
    package: string;
    envKey: string | null;
    notes: string | null;
  }) =>
    invoke<void>("save_sdk", {
      id: payload.id,
      name: payload.name,
      language: payload.language,
      package: payload.package,
      envKey: payload.envKey,
      env_key: payload.envKey,
      notes: payload.notes,
    }),
  deleteSdk: (id: string) =>
    invoke<void>("delete_sdk", { id }),
  runSecurityAudit: () =>
    invoke<SecurityFinding[]>("run_security_audit"),
  getDisabledTools: () =>
    invoke<string[]>("get_disabled_tools"),
  setToolEnabled: (mcp: string, tool: string, enabled: boolean) =>
    invoke<void>("set_tool_enabled", { mcp, tool, enabled }),
  exportBundle: () =>
    invoke<string>("api_export_bundle"),
  importBundle: (jsonStr: string) =>
    invoke<number>("api_import_bundle", { jsonStr }),
  getDrift: () =>
    invoke<DriftItem[]>("get_drift"),
  callMcpTool: (mcp: string, tool: string, argumentsObj: unknown) =>
    invoke<ToolCallResult>("call_mcp_tool", { mcp, tool, arguments: argumentsObj }),
  getGuardrails: () =>
    invoke<GuardrailsConfig>("get_guardrails"),
  saveGuardrails: (config: GuardrailsConfig) =>
    invoke<void>("save_guardrails", { config }),
  getAuditLog: (limit = 50) =>
    invoke<AuditEntry[]>("get_audit_log", { limit }),
  getContextBudget: (workspace: string | null = null) =>
    invoke<ContextBudgetReport>("get_context_budget", { workspace }),
  sandboxAction: (id: string, action: string, command: string | null = null) =>
    invoke<SandboxActionResult>("sandbox_action", { id, action, command }),
  searchRemoteRegistry: (query: string, kind: string) =>
    invoke<RemoteRegistryItem[]>("search_remote_registry", { query, kind }),
  exportTeamManifest: (workspace: string | null = null) =>
    invoke<string>("export_team_manifest", { workspace }),
  importTeamManifest: (workspace: string | null = null) =>
    invoke<number>("import_team_manifest", { workspace }),
  listEvals: () => invoke<EvalCase[]>("list_evals"),
  saveEval: (ev: EvalCase) => invoke<void>("save_eval", { eval: ev }),
  deleteEval: (id: string) => invoke<void>("delete_eval", { id }),
  runEvals: () => invoke<EvalResult[]>("run_evals"),
  listWorkflows: () => invoke<ToolWorkflow[]>("list_workflows"),
  saveWorkflow: (workflow: ToolWorkflow) => invoke<void>("save_workflow", { workflow }),
  deleteWorkflow: (id: string) => invoke<void>("delete_workflow", { id }),
  runWorkflow: (id: string) => invoke<WorkflowRunResult>("run_workflow", { id }),
  listHooks: () => invoke<HookRule[]>("list_hooks"),
  saveHook: (hook: HookRule) => invoke<void>("save_hook", { hook }),
  deleteHook: (id: string) => invoke<void>("delete_hook", { id }),
  autoSwitchProfile: (workspace: string | null = null) =>
    invoke<string | null>("auto_switch_profile", { workspace }),
  getTelemetry: () => invoke<TelemetrySummary>("get_telemetry"),
  discoverLocalModels: () => invoke<LocalInferenceReport>("discover_local_models"),
  pullLocalModel: (model: string) => invoke<string>("pull_local_model", { model }),
  runAgentPrompt: (req: AgentRunRequest) => invoke<AgentRunResult>("run_agent_prompt", { req }),
  compareProfiles: (profileA: string, profileB: string) =>
    invoke<ProfileComparison>("compare_profiles", { profileA, profileB }),
  runCiGate: (maxTokens: number | null, strictSecurity: boolean, withEvals: boolean) =>
    invoke<CiGateReport>("run_ci_gate", { maxTokens, strictSecurity, withEvals }),
  scanProject: (workspace: string | null = null) =>
    invoke<ProjectScanReport>("scan_project", { workspace }),
  lintRulesAndSkills: () => invoke<LintReport>("lint_rules_and_skills"),
  listSchedules: () => invoke<ScheduledJob[]>("list_schedules"),
  saveSchedule: (job: ScheduledJob) => invoke<void>("save_schedule", { job }),
  deleteSchedule: (id: string) => invoke<void>("delete_schedule", { id }),
  runScheduleNow: (id: string) => invoke<ScheduleRunResult>("run_schedule_now", { id }),
  exportEncryptedVault: (passphrase: string, path: string) =>
    invoke<number>("export_encrypted_vault", { passphrase, path }),
  importEncryptedVault: (passphrase: string, path: string) =>
    invoke<number>("import_encrypted_vault", { passphrase, path }),
  runAgentArena: (reqA: AgentRunRequest, reqB: AgentRunRequest) =>
    invoke<ArenaResult>("run_agent_arena", { reqA, reqB }),
  installSkillNpx: (pkg: string, name: string | null = null) =>
    invoke<string>("install_skill_npx", { pkg, name }),
  getSkillsSettings: () => invoke<SkillsSettings>("get_skills_settings"),
  setSkillsSettings: (centralSkillsDir: string | null, skillSyncMode: SkillSyncMode | null) =>
    invoke<void>("set_skills_settings", { centralSkillsDir, skillSyncMode }),
  migrateSkillsDir: (newDir: string) =>
    invoke<number>("migrate_skills_dir", { newDir }),
  autoFixSecrets: () =>
    invoke<number>("auto_fix_secrets"),
  exportStarterPack: (profileName: string) =>
    invoke<string>("export_starter_pack", { profileName }),
  importStarterPack: (jsonStr: string) =>
    invoke<number>("import_starter_pack", { jsonStr }),
  getResourceGraph: () => invoke<ResourceGraph>("get_resource_graph"),
  listPrompts: () => invoke<PromptTemplate[]>("list_prompts"),
  savePrompt: (prompt: PromptTemplate) => invoke<void>("save_prompt", { prompt }),
  deletePrompt: (id: string) => invoke<void>("delete_prompt", { id }),
  detectEnvsFresh: () => invoke<EnvDiscoveryReport>("detect_envs_fresh"),
  listManagedAgents: () => invoke<ManagedAgent[]>("list_managed_agents"),
  saveManagedAgent: (agent: ManagedAgent) => invoke<void>("save_managed_agent", { agent }),
  deleteManagedAgent: (id: string) => invoke<void>("delete_managed_agent", { id }),
  listAgentTasks: () => invoke<AgentTask[]>("list_agent_tasks"),
  createAgentTask: (title: string, prompt: string, agentId: string | null) =>
    invoke<AgentTask>("create_agent_task", { title, prompt, agentId, agent_id: agentId }),
  deleteAgentTask: (id: string) => invoke<void>("delete_agent_task", { id }),
  runAgentTask: (id: string) => invoke<AgentTask>("run_agent_task", { id }),
  runAgentPipeline: (agentIds: string[], initialPrompt: string) =>
    invoke<AgentTask[]>("run_agent_pipeline", {
      agentIds,
      agent_ids: agentIds,
      initialPrompt,
      initial_prompt: initialPrompt,
    }),
  runAllQueuedTasks: () => invoke<AgentTask[]>("run_all_queued_tasks"),
  runContinuousGoalLoop: (
    agentId: string | null,
    goal: string,
    maxIterations: number,
    stopPhrase: string
  ) =>
    invoke<AgentTask[]>("run_continuous_goal_loop", {
      agentId,
      agent_id: agentId,
      goal,
      maxIterations,
      max_iterations: maxIterations,
      stopPhrase,
      stop_phrase: stopPhrase,
    }),
  clearCompletedTasks: () => invoke<number>("clear_completed_tasks"),
  requeueTask: (id: string) => invoke<AgentTask>("requeue_task", { id }),
  retryFailedTasks: () => invoke<AgentTask[]>("retry_failed_tasks"),
  resetStuckRunningTasks: () => invoke<number>("reset_stuck_running_tasks"),
  exportTasksMarkdown: () => invoke<string>("export_tasks_markdown"),
  requestCancelRuns: () => invoke<void>("request_cancel_runs"),
  computeCostLedger: () => invoke<import("./types").LedgerSummary>("compute_cost_ledger"),
  pinAllSkills: () => invoke<number>("pin_all_skills"),
  verifySkillIntegrity: () => invoke<import("./types").SkillIntegrityReport>("verify_skill_integrity"),
};
