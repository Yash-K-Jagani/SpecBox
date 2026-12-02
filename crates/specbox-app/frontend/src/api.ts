import type {
  AgentStatus,
  DoctorDto,
  FileDiff,
  McpServer,
  MemoryEntry,
  ProbeResult,
  Profile,
  RuleEntry,
  SkillEntry,
  StatusDto,
  SyncReportDto,
  TargetId,
} from "./types";

declare global {
  interface Window {
    __TAURI__: {
      core: {
        invoke: <T>(cmd: string, args?: Record<string, unknown>) => Promise<T>;
      };
    };
  }
}

const invoke = <T>(cmd: string, args: Record<string, unknown> = {}) =>
  window.__TAURI__.core.invoke<T>(cmd, args);

export const api = {
  initStore: () => invoke<StatusDto>("init_store"),
  getStatus: () => invoke<StatusDto>("get_status"),
  getAgents: () => invoke<AgentStatus[]>("get_agents"),
  setTargetEnabled: (target: TargetId, enabled: boolean) =>
    invoke<void>("set_target_enabled", { target, enabled }),

  listMcps: () => invoke<Record<string, McpServer>>("list_mcps"),
  upsertMcp: (payload: {
    name: string;
    command: string | null;
    args: string[];
    url: string | null;
    description: string | null;
  }) => invoke<void>("upsert_mcp", payload),
  setMcpEnabled: (name: string, enabled: boolean) =>
    invoke<void>("set_mcp_enabled", { name, enabled }),
  setMcpTargets: (name: string, targets: TargetId[] | null) =>
    invoke<void>("set_mcp_targets", { name, targets }),
  removeMcp: (name: string) => invoke<void>("remove_mcp", { name }),
  checkMcp: (name: string) => invoke<ProbeResult>("check_mcp", { name }),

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

  syncNow: (dryRun: boolean) => invoke<SyncReportDto>("sync_now", { dryRun }),
  previewDiffs: () => invoke<FileDiff[]>("preview_diffs"),
  importTargets: () =>
    invoke<{ imported_mcps: number; imported_skills: number; skipped_existing: number }>(
      "import_targets"
    ),
  runDoctor: () => invoke<DoctorDto[]>("run_doctor"),
};
