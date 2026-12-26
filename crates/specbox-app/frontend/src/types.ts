export type TargetId =
  | "antigravity"
  | "claude-code"
  | "claude-desktop"
  | "cursor"
  | "opencode"
  | "codex"
  | "windsurf"
  | "gemini-cli"
  | "vscode"
  | "cline";

export interface BackupStatus {
  initialized: boolean;
  remote_url?: string | null;
  dirty_files: number;
}

export type EnvKind = "local" | "docker" | "wsl" | "worktree" | "devcontainer" | "custom";

export interface SandboxEnv {
  id: string;
  name: string;
  kind: EnvKind;
  path?: string | null;
  target?: string | null;
  notes?: string | null;
  env: Record<string, string>;
  enabled: boolean;
}

export interface DetectedRuntime {
  name: string;
  available: boolean;
  version?: string | null;
}

export interface EnvDiscoveryReport {
  runtimes: DetectedRuntime[];
  discovered_sandboxes: SandboxEnv[];
}

export type SdkLanguage =
  | "type-script"
  | "java-script"
  | "python"
  | "rust"
  | "go"
  | "java"
  | "c-sharp"
  | "cpp"
  | "ruby"
  | "php"
  | "swift"
  | "kotlin"
  | "dart"
  | "elixir"
  | "other";

export interface SdkEntry {
  id: string;
  name: string;
  language: SdkLanguage;
  package: string;
  version?: string | null;
  docs_url?: string | null;
  env_key?: string | null;
  notes?: string | null;
  enabled: boolean;
}

export interface SecurityFinding {
  severity: string;
  category: string;
  target: string;
  message: string;
  remediation: string;
}

export interface DriftItem {
  path: string;
  status: string;
}

export interface StatusDto {
  initialized: boolean;
  store_path: string;
  active_profile: string;
  targets: TargetId[];
  mcp_count: number;
  skill_count: number;
  rule_count: number;
  memory_count: number;
  last_sync: string | null;
}

export interface McpServer {
  enabled: boolean;
  description?: string | null;
  command?: string | null;
  args: string[];
  env: Record<string, string>;
  url?: string | null;
  headers: Record<string, string>;
  targets?: TargetId[] | null;
}

export interface McpToolInfo {
  name: string;
  description?: string | null;
  input_schema?: Record<string, unknown> | null;
}

export interface ProbeResult {
  name: string;
  ok: boolean;
  latency_ms: number;
  detail: string;
  tools: McpToolInfo[];
}

export interface SkillEntry {
  name: string;
  description?: string | null;
  path: string;
  enabled: boolean;
}

export interface RuleEntry {
  name: string;
  content: string;
  enabled: boolean;
}

export interface MemoryEntry {
  id: string;
  title: string;
  content: string;
  scope: "global" | "project";
  project?: string | null;
  tags: string[];
  enabled: boolean;
  updated_at: string;
}

export interface Profile {
  name: string;
  description?: string | null;
  mcps?: string[] | null;
  skills?: string[] | null;
  rules?: string[] | null;
  memory_tags?: string[] | null;
}

export interface AgentStatus {
  id: string;
  slug: string;
  display_name: string;
  is_custom: boolean;
  enabled: boolean;
  detected: boolean;
  cli_installed?: boolean | null;
  mcp_config_path: string;
  skills_dir?: string | null;
  instructions_file?: string | null;
  current_mcp_count: number;
}

export interface SnapshotInfo {
  id: string;
  created_at: string;
  profile_name: string;
  file_count: number;
}

export interface FileDiff {
  target: string;
  kind: string;
  path: string;
  before: string;
  after: string;
  changed: boolean;
}

export interface DoctorDto {
  category: string;
  name: string;
  ok: boolean;
  detail: string;
}

export interface SyncReportDto {
  profile_name: string;
  dry_run: boolean;
  targets: {
    target: string;
    mcp_changed: boolean;
    mcp_count: number;
    skills_synced: number;
    skills_removed: number;
    instructions_changed: boolean;
  }[];
}

export interface ToolCallResult {
  ok: boolean;
  mcp: string;
  tool: string;
  duration_ms: number;
  content: unknown;
  raw_text: string;
  stderr: string;
  policy_status: string;
}

export type ToolPolicyAction = "allow" | "confirm" | "deny";

export interface ToolPolicyRule {
  pattern: string;
  action: ToolPolicyAction;
  reason?: string | null;
}

export interface GuardrailsConfig {
  default_action: ToolPolicyAction;
  redact_secrets: boolean;
  blocked_arg_patterns: string[];
  rules: ToolPolicyRule[];
}

export interface AuditEntry {
  timestamp: string;
  source: string;
  mcp: string;
  tool: string;
  status: string;
  duration_ms: number;
  detail: string;
}

export interface BudgetItem {
  category: string;
  name: string;
  tokens: number;
  chars: number;
  note: string;
}

export interface ContextBudgetReport {
  total_tokens: number;
  mcp_tools_tokens: number;
  skills_tokens: number;
  rules_tokens: number;
  memory_tokens: number;
  items: BudgetItem[];
  recommendations: string[];
}

export interface SandboxActionResult {
  ok: boolean;
  action: string;
  output: string;
}

export interface RemoteRegistryItem {
  id: string;
  name: string;
  kind: string;
  description: string;
  package: string;
  command: string;
  args: string[];
  url?: string | null;
  source: string;
}

export interface EvalCase {
  id: string;
  name: string;
  mcp: string;
  tool: string;
  arguments: unknown;
  expect_ok: boolean;
  expect_contains?: string | null;
  max_latency_ms?: number | null;
}

export interface EvalResult {
  id: string;
  name: string;
  passed: boolean;
  duration_ms: number;
  detail: string;
}

export interface WorkflowStep {
  mcp: string;
  tool: string;
  arguments: unknown;
}

export interface ToolWorkflow {
  id: string;
  name: string;
  description: string;
  steps: WorkflowStep[];
}

export interface WorkflowRunResult {
  id: string;
  name: string;
  ok: boolean;
  total_duration_ms: number;
  steps: {
    step_index: number;
    mcp: string;
    tool: string;
    ok: boolean;
    duration_ms: number;
    output: string;
  }[];
  final_output: string;
}

export type HookEvent = "pre-tool-call" | "post-tool-call" | "guardrail-deny" | "post-sync";

export interface HookRule {
  id: string;
  event: HookEvent;
  command: string;
  enabled: boolean;
}

export interface McpTelemetryStat {
  mcp: string;
  calls: number;
  ok_count: number;
  error_count: number;
  denied_count: number;
  avg_latency_ms: number;
  p95_latency_ms: number;
}

export interface TelemetrySummary {
  total_calls: number;
  ok_count: number;
  error_count: number;
  denied_count: number;
  avg_latency_ms: number;
  p95_latency_ms: number;
  by_mcp: McpTelemetryStat[];
}

export interface LocalBackendStatus {
  name: string;
  endpoint: string;
  running: boolean;
  detail: string;
}

export interface LocalModelInfo {
  backend: string;
  name: string;
  size?: string | null;
}

export interface LocalInferenceReport {
  backends: LocalBackendStatus[];
  models: LocalModelInfo[];
}

export interface AgentRunRequest {
  provider: string;
  model: string;
  endpoint?: string | null;
  api_key_secret?: string | null;
  prompt: string;
  include_profile_context: boolean;
  max_turns: number;
}

export interface AgentRunResult {
  ok: boolean;
  provider: string;
  model: string;
  response: string;
  tool_calls_made: string[];
  duration_ms: number;
}

export interface ProfileComparison {
  profile_a: string;
  profile_b: string;
  tokens_a: number;
  tokens_b: number;
  token_delta: number;
  mcps_only_in_a: string[];
  mcps_only_in_b: string[];
  skills_only_in_a: string[];
  skills_only_in_b: string[];
  rules_only_in_a: string[];
  rules_only_in_b: string[];
}

export interface CiCheck {
  name: string;
  passed: boolean;
  detail: string;
}

export interface CiGateReport {
  passed: boolean;
  security_findings: number;
  total_tokens: number;
  evals_passed: number;
  evals_total: number;
  checks: CiCheck[];
  sarif: unknown;
}

export interface ProjectScanReport {
  project_dir: string;
  detected_stacks: string[];
  env_keys_found: string[];
  has_dockerfile: boolean;
  has_git: boolean;
  detected_sdks: SdkEntry[];
  recommended_mcps: string[];
  recommended_rules: string[];
  recommended_skills: string[];
}

export interface LintIssue {
  severity: string;
  kind: string;
  name: string;
  message: string;
}

export interface LintReport {
  issues: LintIssue[];
  original_tokens: number;
  compacted_tokens: number;
  tokens_saved: number;
  compacted_rules_preview: string;
}

export interface ScheduledJob {
  id: string;
  name: string;
  action: string;
  target?: string | null;
  interval_mins: number;
  enabled: boolean;
  last_run?: string | null;
  last_status?: string | null;
}

export interface ScheduleRunResult {
  id: string;
  ok: boolean;
  detail: string;
  ran_at: string;
}

export interface ArenaResult {
  a: AgentRunResult;
  b: AgentRunResult;
}

export type SkillSyncMode = "symlink-or-copy" | "copy";

export interface SkillsSettings {
  skills_dir: string;
  central_skills_dir?: string | null;
  skill_sync_mode: SkillSyncMode;
}

export interface ResourceGraph {
  mcp_usage: Record<string, string[]>;
  secret_usage: Record<string, string[]>;
  skill_usage: Record<string, string[]>;
  rule_usage: Record<string, string[]>;
}

export interface PromptTemplate {
  id: string;
  name: string;
  description: string;
  body: string;
  tags: string[];
}

export interface ManagedAgent {
  id: string;
  name: string;
  role: string;
  provider: string;
  model: string;
  endpoint?: string | null;
  api_key_secret?: string | null;
  system_prompt: string;
  max_turns: number;
  enabled: boolean;
  allowed_mcps?: string[];
  max_budget_tokens?: number | null;
}

export type TaskStatus = "queued" | "running" | "completed" | "failed";

export interface AgentTask {
  id: string;
  title: string;
  prompt: string;
  agent_id?: string | null;
  status: TaskStatus;
  output?: string | null;
  tool_calls_made: string[];
  duration_ms: number;
  attempts?: number;
  stop_reason?: string | null;
  depends_on?: string[];
  created_at: string;
  completed_at?: string | null;
}

export interface LedgerRow {
  key: string;
  provider: string;
  model: string;
  tasks: number;
  est_input_tokens: number;
  est_output_tokens: number;
  est_cost_usd: number;
}

export interface LedgerSummary {
  total_tasks: number;
  total_tool_calls: number;
  total_input_tokens: number;
  total_output_tokens: number;
  total_est_cost_usd: number;
  by_agent: LedgerRow[];
}

export interface SkillIntegrityStatus {
  name: string;
  status: string;
  expected_sha256?: string | null;
  actual_sha256?: string | null;
}

export interface SkillIntegrityReport {
  ok_count: number;
  modified_count: number;
  unpinned_count: number;
  missing_count: number;
  items: SkillIntegrityStatus[];
}
