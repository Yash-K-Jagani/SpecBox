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
