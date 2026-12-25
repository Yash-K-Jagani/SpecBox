import { useCallback, useEffect, useMemo, useState } from "react";
import {
  ArrowUp,
  Bot,
  CheckCircle2,
  Copy,
  Download,
  ExternalLink,
  Eye,
  FileCode2,
  FolderGit2,
  FolderPlus,
  GitBranch,
  History,
  KeyRound,
  Layers,
  PanelRight,
  Pencil,
  Play,
  Plus,
  RefreshCw,
  Rocket,
  RotateCcw,
  Search,
  Sliders,
  Sparkles,
  Stethoscope,
  Terminal,
  Trash2,
  Wrench,
} from "lucide-react";
import { api } from "./api";
import {
  AGENT_CATALOG,
  ENV_CATALOG,
  LANGUAGE_OPTIONS,
  MCP_CATALOG,
  RULE_CATALOG,
  SANDBOX_CATALOG,
  SDK_CATALOG,
  SKILL_CATALOG,
  TOOL_CATALOG,
} from "./catalog";
import { ActivityConsole, type ActivityLog } from "./components/ActivityConsole";
import { CommandPalette, type PaletteItem } from "./components/CommandPalette";
import { DiffDrawer } from "./components/DiffDrawer";
import { MarkdownPreview } from "./components/MarkdownPreview";
import { McpEditorDrawer } from "./components/McpEditorDrawer";
import { AgenticManagerView } from "./features/AgenticManagerView";
import { PromptStudioCard } from "./features/PromptStudioCard";
import { ResourceGraphCard } from "./features/ResourceGraphCard";
import type {
  AgentRunResult,
  AgentStatus,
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
  HookEvent,
  HookRule,
  LintReport,
  LocalInferenceReport,
  McpServer,
  MemoryEntry,
  ProbeResult,
  Profile,
  ProfileComparison,
  ProjectScanReport,
  RemoteRegistryItem,
  RuleEntry,
  SandboxActionResult,
  SandboxEnv,
  ScheduledJob,
  SdkEntry,
  SdkLanguage,
  SecurityFinding,
  SkillEntry,
  SkillSyncMode,
  SkillsSettings,
  SnapshotInfo,
  StatusDto,
  TargetId,
  TelemetrySummary,
  ToolCallResult,
  ToolPolicyAction,
  ToolWorkflow,
  WorkflowRunResult,
} from "./types";

type TabId =
  | "overview"
  | "catalog"
  | "agents"
  | "tools"
  | "environments"
  | "sdks"
  | "mcps"
  | "skills"
  | "rules"
  | "memory"
  | "profiles"
  | "secrets"
  | "snapshots"
  | "doctor"
  | "runner"
  | "agentic";

const NAV_ITEMS: {
  id: TabId;
  group: "Workspace" | "Stack" | "Infra" | "Ops";
  code: string;
  badgeColor: string;
  label: string;
  sub: string;
}[] = [
  { id: "overview", group: "Workspace", code: "SB", badgeColor: "bg-sky-500/20 text-sky-300", label: "Overview", sub: "control-plane" },
  { id: "agentic", group: "Workspace", code: "AM", badgeColor: "bg-amber-500/20 text-amber-300", label: "Agentic", sub: "tasks & team" },
  { id: "runner", group: "Workspace", code: "RN", badgeColor: "bg-pink-500/20 text-pink-300", label: "Runner", sub: "agent & llms" },
  { id: "catalog", group: "Workspace", code: "CT", badgeColor: "bg-fuchsia-500/20 text-fuchsia-300", label: "Catalog", sub: "presets & registry" },
  { id: "agents", group: "Stack", code: "AG", badgeColor: "bg-emerald-500/20 text-emerald-300", label: "Agents", sub: "10 clients" },
  { id: "mcps", group: "Stack", code: "MC", badgeColor: "bg-amber-500/20 text-amber-300", label: "MCPs & Matrix", sub: "servers" },
  { id: "tools", group: "Stack", code: "TL", badgeColor: "bg-violet-500/20 text-violet-300", label: "Agent Tools", sub: "playground" },
  { id: "skills", group: "Stack", code: "SK", badgeColor: "bg-teal-500/20 text-teal-300", label: "Skills", sub: "SKILL.md" },
  { id: "rules", group: "Stack", code: "RL", badgeColor: "bg-indigo-500/20 text-indigo-300", label: "Rules", sub: "instructions" },
  { id: "memory", group: "Stack", code: "MM", badgeColor: "bg-cyan-500/20 text-cyan-300", label: "Memory", sub: "persistent" },
  { id: "environments", group: "Infra", code: "EN", badgeColor: "bg-blue-500/20 text-blue-300", label: "Environments", sub: "sandboxes" },
  { id: "sdks", group: "Infra", code: "SD", badgeColor: "bg-purple-500/20 text-purple-300", label: "SDKs", sub: "15 languages" },
  { id: "secrets", group: "Infra", code: "SC", badgeColor: "bg-rose-500/20 text-rose-300", label: "Secrets", sub: "vault & keyring" },
  { id: "profiles", group: "Ops", code: "PR", badgeColor: "bg-orange-500/20 text-orange-300", label: "Profiles", sub: "presets & A/B" },
  { id: "snapshots", group: "Ops", code: "SN", badgeColor: "bg-zinc-500/20 text-zinc-300", label: "Snapshots", sub: "rollback & git" },
  { id: "doctor", group: "Ops", code: "DR", badgeColor: "bg-lime-500/20 text-lime-300", label: "Doctor", sub: "audit & ci" },
];

export default function App() {
  const [tab, setTab] = useState<TabId>("overview");
  const [status, setStatus] = useState<StatusDto | null>(null);
  const [agents, setAgents] = useState<AgentStatus[]>([]);
  const [mcps, setMcps] = useState<Record<string, McpServer>>({});
  const [probes, setProbes] = useState<Record<string, ProbeResult>>({});
  const [probingName, setProbingName] = useState<string | null>(null);
  const [skills, setSkills] = useState<SkillEntry[]>([]);
  const [rules, setRules] = useState<RuleEntry[]>([]);
  const [memories, setMemories] = useState<MemoryEntry[]>([]);
  const [profiles, setProfiles] = useState<Profile[]>([]);
  const [profileDrafts, setProfileDrafts] = useState<
    Record<string, { mcps: string; skills: string; rules: string; memoryTags: string }>
  >({});
  const [secrets, setSecrets] = useState<string[]>([]);
  const [snapshots, setSnapshots] = useState<SnapshotInfo[]>([]);
  const [backupStatus, setBackupStatus] = useState<BackupStatus | null>(null);
  const [backupRemote, setBackupRemote] = useState("");
  const [workspaces, setWorkspaces] = useState<string[]>([]);
  const [activeWorkspace, setActiveWorkspace] = useState<string | null>(null);
  const [newWorkspacePath, setNewWorkspacePath] = useState("");
  const [doctorChecks, setDoctorChecks] = useState<DoctorDto[]>([]);

  const [paletteOpen, setPaletteOpen] = useState(false);
  const [diffOpen, setDiffOpen] = useState(false);
  const [diffs, setDiffs] = useState<FileDiff[]>([]);
  const [rightOpen, setRightOpen] = useState(true);
  const [consoleOpen, setConsoleOpen] = useState(false);
  const [logs, setLogs] = useState<ActivityLog[]>([]);
  const [syncing, setSyncing] = useState(false);
  const [toast, setToast] = useState<string | null>(null);
  const [cmdInput, setCmdInput] = useState("");
  const [sidebarFilter, setSidebarFilter] = useState("");

  const [editingMcp, setEditingMcp] = useState<string | null>(null);
  const [inspectedAgent, setInspectedAgent] = useState<{
    name: string;
    path: string;
    content: string;
  } | null>(null);

  // Sub-states
  const [mcpView, setMcpView] = useState<"list" | "matrix">("list");
  const [skillView, setSkillView] = useState<"editor" | "matrix" | "install" | "settings">("editor");
  const [skillSearch, setSkillSearch] = useState("");
  const [skillFilter, setSkillFilter] = useState<"all" | "enabled" | "disabled">("all");
  const [ruleView, setRuleView] = useState<"editor" | "matrix">("editor");
  const [skillTargets, setSkillTargets] = useState<Record<string, TargetId[]>>({});
  const [ruleTargets, setRuleTargets] = useState<Record<string, TargetId[]>>({});
  const [selectedSkill, setSelectedSkill] = useState<string | null>(null);
  const [skillContent, setSkillContent] = useState("");
  const [skillMode, setSkillMode] = useState<"edit" | "split" | "preview">("split");
  const [selectedRule, setSelectedRule] = useState<string | null>(null);
  const [ruleContent, setRuleContent] = useState("");
  const [ruleMode, setRuleMode] = useState<"edit" | "split" | "preview">("split");
  const [memSearch, setMemSearch] = useState("");
  const [toolSearch, setToolSearch] = useState("");
  const [probingAll, setProbingAll] = useState(false);
  const [sandboxes, setSandboxes] = useState<SandboxEnv[]>([]);
  const [envDiscovery, setEnvDiscovery] = useState<EnvDiscoveryReport | null>(null);
  const [sbId, setSbId] = useState("");
  const [sbName, setSbName] = useState("");
  const [sbKind, setSbKind] = useState<EnvKind>("local");
  const [sbTarget, setSbTarget] = useState("");
  const [sbPath, setSbPath] = useState("");
  const [sdks, setSdks] = useState<SdkEntry[]>([]);
  const [sdkId, setSdkId] = useState("");
  const [sdkName, setSdkName] = useState("");
  const [sdkPkg, setSdkPkg] = useState("");
  const [sdkLang, setSdkLang] = useState<SdkLanguage>("type-script");
  const [sdkEnvKey, setSdkEnvKey] = useState("");
  const [disabledTools, setDisabledTools] = useState<string[]>([]);
  const [securityFindings, setSecurityFindings] = useState<SecurityFinding[]>([]);
  const [drifts, setDrifts] = useState<DriftItem[]>([]);
  const [catalogCat, setCatalogCat] = useState<
    "all" | "mcps" | "skills" | "rules" | "agents" | "tools" | "sdks" | "environments" | "sandboxes"
  >("all");
  const [catalogSearch, setCatalogSearch] = useState("");
  const [pgMcp, setPgMcp] = useState("");
  const [pgTool, setPgTool] = useState("");
  const [pgArgs, setPgArgs] = useState("{}");
  const [pgResult, setPgResult] = useState<ToolCallResult | null>(null);
  const [pgRunning, setPgRunning] = useState(false);
  const [guardrails, setGuardrails] = useState<GuardrailsConfig | null>(null);
  const [newRulePat, setNewRulePat] = useState("");
  const [newRuleAct, setNewRuleAct] = useState<ToolPolicyAction>("confirm");
  const [auditLogs, setAuditLogs] = useState<AuditEntry[]>([]);
  const [budget, setBudget] = useState<ContextBudgetReport | null>(null);
  const [sbExecCmd, setSbExecCmd] = useState("uname -a");
  const [sbActionOut, setSbActionOut] = useState<Record<string, SandboxActionResult>>({});
  const [regQuery, setRegQuery] = useState("");
  const [regKind, setRegKind] = useState<"npm" | "crates" | "github">("npm");
  const [regResults, setRegResults] = useState<RemoteRegistryItem[]>([]);
  const [regLoading, setRegLoading] = useState(false);
  const [evals, setEvals] = useState<EvalCase[]>([]);
  const [evalResults, setEvalResults] = useState<EvalResult[]>([]);
  const [evName, setEvName] = useState("");
  const [evMcp, setEvMcp] = useState("");
  const [evTool, setEvTool] = useState("");
  const [evContains, setEvContains] = useState("");
  const [workflows, setWorkflows] = useState<ToolWorkflow[]>([]);
  const [wfName, setWfName] = useState("");
  const [wfStepsJson, setWfStepsJson] = useState('[{"mcp":"filesystem","tool":"list_directory","arguments":{"path":"."}}]');
  const [wfRunResult, setWfRunResult] = useState<WorkflowRunResult | null>(null);
  const [hooks, setHooks] = useState<HookRule[]>([]);
  const [hkEvent, setHkEvent] = useState<HookEvent>("post-sync");
  const [hkCmd, setHkCmd] = useState("");
  const [telemetry, setTelemetry] = useState<TelemetrySummary | null>(null);
  const [localModels, setLocalModels] = useState<LocalInferenceReport | null>(null);
  const [pullModelName, setPullModelName] = useState("");
  const [pullingModel, setPullingModel] = useState(false);
  const [runProvider, setRunProvider] = useState("ollama");
  const [runModel, setRunModel] = useState("llama3.2");
  const [runSecret, setRunSecret] = useState("");
  const [runPrompt, setRunPrompt] = useState("");
  const [runResult, setRunResult] = useState<AgentRunResult | null>(null);
  const [runningAgent, setRunningAgent] = useState(false);
  const [cmpA, setCmpA] = useState("default");
  const [cmpB, setCmpB] = useState("default");
  const [cmpResult, setCmpResult] = useState<ProfileComparison | null>(null);
  const [ciMaxTokens, setCiMaxTokens] = useState("12000");
  const [ciStrict, setCiStrict] = useState(false);
  const [ciEvals, setCiEvals] = useState(false);
  const [ciReport, setCiReport] = useState<CiGateReport | null>(null);
  const [scanReport, setScanReport] = useState<ProjectScanReport | null>(null);
  const [lintReport, setLintReport] = useState<LintReport | null>(null);
  const [schedules, setSchedules] = useState<ScheduledJob[]>([]);
  const [schName, setSchName] = useState("");
  const [schAction, setSchAction] = useState("eval");
  const [schMins, setSchMins] = useState("60");
  const [vaultPass, setVaultPass] = useState("");
  const [vaultPath, setVaultPath] = useState(".specbox.secrets.enc");
  const [arenaMode, setArenaMode] = useState(false);
  const [arenaProviderB, setArenaProviderB] = useState("gemini");
  const [arenaModelB, setArenaModelB] = useState("gemini-2.5-flash");
  const [arenaSecretB, setArenaSecretB] = useState("GEMINI_API_KEY");
  const [arenaResult, setArenaResult] = useState<ArenaResult | null>(null);
  const [runnerHistory, setRunnerHistory] = useState<
    { prompt: string; model: string; response: string; ms: number }[]
  >([]);
  const [npxSkillPkg, setNpxSkillPkg] = useState("");
  const [npxInstalling, setNpxInstalling] = useState(false);
  const [skillsSettings, setSkillsSettings] = useState<SkillsSettings | null>(null);
  const [centralSkillsInput, setCentralSkillsInput] = useState("");
  const [syncModeInput, setSyncModeInput] = useState<SkillSyncMode>("symlink-or-copy");

  // Forms
  const [mcpName, setMcpName] = useState("");
  const [mcpCmd, setMcpCmd] = useState("");
  const [mcpArgs, setMcpArgs] = useState("");
  const [mcpUrl, setMcpUrl] = useState("");

  const [newSkillName, setNewSkillName] = useState("");
  const [newSkillDesc, setNewSkillDesc] = useState("");
  const [gitSkillUrl, setGitSkillUrl] = useState("");
  const [gitSkillPath, setGitSkillPath] = useState("");

  const [newRuleName, setNewRuleName] = useState("");
  const [memTitle, setMemTitle] = useState("");
  const [memTags, setMemTags] = useState("");
  const [memBody, setMemBody] = useState("");

  const [profName, setProfName] = useState("");
  const [profDesc, setProfDesc] = useState("");

  const [secKey, setSecKey] = useState("");
  const [secVal, setSecVal] = useState("");

  const [ctId, setCtId] = useState("");
  const [ctName, setCtName] = useState("");
  const [ctPath, setCtPath] = useState("");
  const [ctFormat, setCtFormat] = useState<
    "standard-json" | "opencode-json" | "codex-toml" | "vscode-json"
  >("standard-json");
  const [ctSkills, setCtSkills] = useState("");
  const [ctInstr, setCtInstr] = useState("");

  const logEvent = useCallback(
    (source: string, message: string, level: ActivityLog["level"] = "info") => {
      const time = new Date().toLocaleTimeString([], { hour12: false });
      setLogs((prev) => [
        { id: Date.now() + Math.random(), time, level, source, message },
        ...prev.slice(0, 199),
      ]);
    },
    []
  );

  const notify = useCallback(
    (msg: string, source = "app", level: ActivityLog["level"] = "info") => {
      setToast(msg);
      logEvent(source, msg, level);
      setTimeout(() => setToast((cur) => (cur === msg ? null : cur)), 4200);
    },
    [logEvent]
  );

  const refresh = useCallback(async () => {
    try {
      const s = await api.getStatus(activeWorkspace);
      setStatus(s);
      if (!s.initialized) return;
      const [ag, m, sk, ru, me, pr, se, sn, ws, bk, df, tc, srt, sbs, sdkList, dt, dr] = await Promise.all([
        api.getAgents(),
        api.listMcps(),
        api.listSkills(),
        api.listRules(),
        api.listMemories(),
        api.listProfiles(),
        api.listSecrets(),
        api.listSnapshots(),
        api.listWorkspaces(),
        api.getBackupStatus(),
        api.previewDiffs(activeWorkspace),
        api.getToolsCache(),
        api.getSkillRuleTargets(),
        api.listSandboxes(),
        api.listSdks(),
        api.getDisabledTools(),
        api.getDrift(),
      ]);
      setAgents(ag);
      setMcps(m);
      setSkills(sk);
      setRules(ru);
      setMemories(me);
      setProfiles(pr);
      const drafts: Record<
        string,
        { mcps: string; skills: string; rules: string; memoryTags: string }
      > = {};
      for (const p of pr) {
        drafts[p.name] = {
          mcps: p.mcps ? p.mcps.join(", ") : "*",
          skills: p.skills ? p.skills.join(", ") : "*",
          rules: p.rules ? p.rules.join(", ") : "*",
          memoryTags: p.memory_tags ? p.memory_tags.join(", ") : "*",
        };
      }
      setProfileDrafts(drafts);
      setSecrets(se);
      setSnapshots(sn);
      setWorkspaces(ws);
      setBackupStatus(bk);
      if (bk.remote_url) setBackupRemote(bk.remote_url);
      setDiffs(df);
      if (Object.keys(tc).length > 0) {
        setProbes((prev) => ({ ...tc, ...prev }));
      }
      setSkillTargets(srt.skill_targets);
      setRuleTargets(srt.rule_targets);
      setSandboxes(sbs);
      setSdks(sdkList);
      setDisabledTools(dt);
      setDrifts(dr);
      api.getGuardrails().then(setGuardrails).catch(() => {});
      api.getAuditLog(40).then(setAuditLogs).catch(() => {});
      api.getContextBudget(activeWorkspace).then(setBudget).catch(() => {});
      api.listEvals().then(setEvals).catch(() => {});
      api.listWorkflows().then(setWorkflows).catch(() => {});
      api.listHooks().then(setHooks).catch(() => {});
      api.getTelemetry().then(setTelemetry).catch(() => {});
      api.listSchedules().then(setSchedules).catch(() => {});
      api.getSkillsSettings().then((ss) => {
        setSkillsSettings(ss);
        setCentralSkillsInput(ss.central_skills_dir ?? "");
        setSyncModeInput(ss.skill_sync_mode);
      }).catch(() => {});
    } catch (e) {
      notify(String(e), "app", "error");
    }
  }, [notify, activeWorkspace]);

  useEffect(() => {
    refresh();
  }, [refresh]);

  useEffect(() => {
    if (tab === "runner" && !localModels) {
      api.discoverLocalModels().then(setLocalModels).catch(() => {});
    }
  }, [tab, localModels]);

  useEffect(() => {
    if (tab === "doctor" && status?.initialized) {
      api.runDoctor().then(setDoctorChecks).catch((e) => notify(String(e), "doctor", "error"));
      api.runSecurityAudit().then(setSecurityFindings).catch((e) => notify(String(e), "audit", "error"));
    }
  }, [tab, status?.initialized, notify]);

  useEffect(() => {
    if (selectedSkill) {
      api.readSkillContent(selectedSkill).then(setSkillContent).catch(() => setSkillContent(""));
    }
  }, [selectedSkill]);

  useEffect(() => {
    if (selectedRule) {
      const found = rules.find((r) => r.name === selectedRule);
      setRuleContent(found?.content ?? "");
    }
  }, [selectedRule, rules]);

  const handleSync = useCallback(async () => {
    setSyncing(true);
    try {
      const res = await api.syncNow(false, activeWorkspace);
      notify(
        `Synced profile '${res.profile_name}' across ${res.targets.length} agent(s)`,
        "sync",
        "ok"
      );
      setDiffOpen(false);
      await refresh();
    } catch (e) {
      notify(String(e), "sync", "error");
    } finally {
      setSyncing(false);
    }
  }, [notify, refresh, activeWorkspace]);

  const handlePreviewDiff = useCallback(async () => {
    try {
      const d = await api.previewDiffs(activeWorkspace);
      setDiffs(d);
      setDiffOpen(true);
    } catch (e) {
      notify(String(e), "diff", "error");
    }
  }, [notify, activeWorkspace]);

  const handleImport = useCallback(async () => {
    try {
      const res = await api.importTargets();
      notify(
        `Imported ${res.imported_mcps} MCP(s) and ${res.imported_skills} skill(s)`,
        "import",
        "ok"
      );
      refresh();
    } catch (e) {
      notify(String(e), "import", "error");
    }
  }, [notify, refresh]);

  const runBottomCommand = async () => {
    const raw = cmdInput.trim();
    if (!raw) return;
    setCmdInput("");
    if (raw === "/sync") return handleSync();
    if (raw === "/diff") return handlePreviewDiff();
    if (raw === "/import") return handleImport();
    if (raw === "/doctor") {
      setTab("doctor");
      return;
    }
    if (raw.startsWith("#memory ")) {
      const text = raw.slice(8).trim();
      if (text) {
        const [t, ...rest] = text.split(":");
        const title = rest.length > 0 ? t.trim() : "Quick Note";
        const body = rest.length > 0 ? rest.join(":").trim() : text;
        await api.addMemory(title, body, ["quick"]);
        notify(`Saved memory '${title}'`, "memory", "ok");
        setTab("memory");
        refresh();
      }
      return;
    }
    const matchedTab = NAV_ITEMS.find(
      (n) =>
        n.label.toLowerCase().includes(raw.replace(/^[@/]/, "").toLowerCase()) ||
        n.id === raw.replace(/^[@/]/, "").toLowerCase()
    );
    if (matchedTab) {
      setTab(matchedTab.id);
      return;
    }
    setPaletteOpen(true);
  };

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setPaletteOpen((v) => !v);
      } else if ((e.ctrlKey || e.metaKey) && e.shiftKey && e.key.toLowerCase() === "d") {
        e.preventDefault();
        handlePreviewDiff();
      } else if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "s") {
        if (tab === "skills" && selectedSkill) {
          e.preventDefault();
          api.writeSkillContent(selectedSkill, skillContent).then(() => {
            notify(`Saved ${selectedSkill}/SKILL.md`, "skill", "ok");
            refresh();
          });
        } else if (tab === "rules" && selectedRule) {
          e.preventDefault();
          api.upsertRule(selectedRule, ruleContent).then(() => {
            notify(`Saved rule '${selectedRule}'`, "rule", "ok");
            refresh();
          });
        }
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [tab, selectedSkill, skillContent, selectedRule, ruleContent, handlePreviewDiff, notify, refresh]);

  const paletteItems: PaletteItem[] = useMemo(() => {
    const nav = NAV_ITEMS.map((n) => ({
      id: `nav-${n.id}`,
      label: `Go to ${n.label}`,
      group: "Navigate",
      onSelect: () => setTab(n.id),
    }));
    const actions: PaletteItem[] = [
      { id: "act-sync", label: "Sync All Agents", hint: "/sync", group: "Actions", onSelect: handleSync },
      { id: "act-diff", label: "Preview Sync Diff", hint: "Ctrl+Shift+D", group: "Actions", onSelect: handlePreviewDiff },
      { id: "act-import", label: "Import from Installed Agents", hint: "/import", group: "Actions", onSelect: handleImport },
    ];
    const profs: PaletteItem[] = profiles.map((p) => ({
      id: `prof-${p.name}`,
      label: `Switch Profile: ${p.name}`,
      group: "Profiles",
      onSelect: async () => {
        await api.setActiveProfile(p.name);
        notify(`Switched to profile '${p.name}'`, "profile", "ok");
        refresh();
      },
    }));
    return [...actions, ...nav, ...profs];
  }, [profiles, handleSync, handlePreviewDiff, handleImport, notify, refresh]);

  const toggleMcpTarget = async (mcpKey: string, target: TargetId) => {
    const srv = mcps[mcpKey];
    if (!srv) return;
    const allTargets = agents.filter((a) => !a.is_custom).map((a) => a.id as TargetId);
    const current = srv.targets ?? allTargets;
    const next = current.includes(target)
      ? current.filter((t) => t !== target)
      : [...current, target];
    await api.setMcpTargets(mcpKey, next.length === allTargets.length ? null : next);
    refresh();
  };

  const toggleSkillTarget = async (skillName: string, target: TargetId) => {
    const allTargets = agents.filter((a) => !a.is_custom).map((a) => a.id as TargetId);
    const current = skillTargets[skillName] ?? allTargets;
    const next = current.includes(target)
      ? current.filter((t) => t !== target)
      : [...current, target];
    await api.setSkillTargets(skillName, next.length === allTargets.length ? null : next);
    refresh();
  };

  const toggleRuleTarget = async (ruleName: string, target: TargetId) => {
    const allTargets = agents.filter((a) => !a.is_custom).map((a) => a.id as TargetId);
    const current = ruleTargets[ruleName] ?? allTargets;
    const next = current.includes(target)
      ? current.filter((t) => t !== target)
      : [...current, target];
    await api.setRuleTargets(ruleName, next.length === allTargets.length ? null : next);
    refresh();
  };

  const parseCsv = (val: string) => {
    const t = val.trim();
    if (!t || t === "*") return null;
    return t.split(",").map((s) => s.trim()).filter(Boolean);
  };

  const pendingChanges = diffs.filter((d) => d.changed).length;

  const countForTab = (id: TabId): string | null => {
    if (!status) return null;
    if (id === "catalog") {
      return String(
        MCP_CATALOG.length +
          SKILL_CATALOG.length +
          RULE_CATALOG.length +
          AGENT_CATALOG.length +
          TOOL_CATALOG.length +
          SDK_CATALOG.length +
          ENV_CATALOG.length +
          SANDBOX_CATALOG.length
      );
    }
    if (id === "agents") return `${agents.filter((a) => a.detected).length}/${agents.length}`;
    if (id === "tools") {
      const totalTools = Object.values(probes).reduce((acc, p) => acc + p.tools.length, 0);
      return totalTools > 0 ? String(totalTools) : null;
    }
    if (id === "environments") return sandboxes.length > 0 ? String(sandboxes.length) : null;
    if (id === "sdks") return sdks.length > 0 ? String(sdks.length) : null;
    if (id === "mcps") return String(status.mcp_count);
    if (id === "skills") return String(status.skill_count);
    if (id === "rules") return String(status.rule_count);
    if (id === "memory") return String(status.memory_count);
    if (id === "profiles") return String(profiles.length);
    if (id === "secrets") return String(secrets.length);
    if (id === "snapshots") return String(snapshots.length);
    return null;
  };

  if (status && !status.initialized) {
    return (
      <div className="h-screen bg-[#0b0b0d] text-zinc-100 flex items-center justify-center p-6">
        <div className="max-w-md w-full t3-card rounded-2xl p-7 space-y-5">
          <div className="flex items-center gap-3">
            <div className="w-8 h-8 rounded-lg bg-zinc-800 border border-[#2d2d34] flex items-center justify-center font-mono text-xs font-bold">
              SB
            </div>
            <div>
              <h1 className="text-base font-semibold">SpecBox</h1>
              <p className="text-xs text-zinc-400">Unified AI Control Plane</p>
            </div>
          </div>
          <p className="text-sm text-zinc-400 leading-relaxed">
            Initialize your canonical store at{" "}
            <code className="text-zinc-200 font-mono text-xs">{status.store_path}</code>{" "}
            to manage MCPs, skills, configs, memory, and agent tools.
          </p>
          <button
            onClick={async () => {
              await api.initStore();
              notify("Initialized ~/.specbox", "init", "ok");
              refresh();
            }}
            className="w-full py-2.5 rounded-xl bg-zinc-100 hover:bg-white text-zinc-950 font-semibold text-sm cursor-pointer"
          >
            Initialize SpecBox
          </button>
        </div>
      </div>
    );
  }

  const activeNav = NAV_ITEMS.find((n) => n.id === tab)!;
  const workspaceLabel = activeWorkspace ? activeWorkspace.split(/[\\/]/).pop() : "Global";

  return (
    <div className="h-screen flex bg-[#0b0b0d] text-zinc-200 overflow-hidden select-none">
      {/* Left Sidebar (T3 Code Thread-list style) */}
      <aside className="w-64 bg-[#0d0d10] border-r border-[#1f1f24] flex flex-col shrink-0">
        <div className="h-12 px-3.5 flex items-center justify-between border-b border-[#1b1b20]">
          <div className="flex items-center gap-2">
            <div className="w-5 h-5 rounded-md bg-zinc-100 text-zinc-950 flex items-center justify-center text-[10px] font-bold">
              S
            </div>
            <span className="font-semibold text-sm text-zinc-100 tracking-tight">
              SpecBox
            </span>
          </div>
          <div className="flex items-center gap-1 text-zinc-500">
            <button
              onClick={handleImport}
              title="Import from installed agents"
              className="p-1.5 rounded-md hover:bg-white/5 hover:text-zinc-200 cursor-pointer"
            >
              <Download className="w-3.5 h-3.5" />
            </button>
            <button
              onClick={() => setTab("overview")}
              title="Workspaces"
              className="p-1.5 rounded-md hover:bg-white/5 hover:text-zinc-200 cursor-pointer"
            >
              <FolderPlus className="w-3.5 h-3.5" />
            </button>
          </div>
        </div>

        <div className="p-2.5">
          <div className="flex items-center gap-2 px-2.5 py-1.5 rounded-lg bg-[#141418] border border-[#222228]">
            <Search className="w-3.5 h-3.5 text-zinc-500" />
            <input
              value={sidebarFilter}
              onChange={(e) => setSidebarFilter(e.target.value)}
              placeholder="Search"
              className="w-full bg-transparent text-xs text-zinc-200 placeholder:text-zinc-500 focus:outline-none"
            />
            <button
              onClick={() => setPaletteOpen(true)}
              className="text-[10px] font-mono text-zinc-500 hover:text-zinc-300 cursor-pointer"
            >
              ⌘K
            </button>
          </div>
        </div>

        <nav className="flex-1 overflow-y-auto px-2 pb-3 space-y-3">
          {(["Workspace", "Stack", "Infra", "Ops"] as const).map((group) => {
            const items = NAV_ITEMS.filter(
              (n) =>
                n.group === group &&
                n.label.toLowerCase().includes(sidebarFilter.trim().toLowerCase())
            );
            if (items.length === 0) return null;
            return (
              <div key={group} className="space-y-0.5">
                <div className="px-2.5 pb-1 text-[10px] font-semibold uppercase tracking-wider text-zinc-600">
                  {group}
                </div>
                {items.map((item) => {
                  const active = tab === item.id;
                  const cnt = countForTab(item.id);
                  return (
                    <button
                      key={item.id}
                      onClick={() => setTab(item.id)}
                      className={`w-full text-left px-2.5 py-1.5 rounded-lg transition-colors cursor-pointer flex items-center justify-between gap-2 ${
                        active
                          ? "bg-[#1a1a22] text-zinc-100 ring-1 ring-[#2e2e38]"
                          : "text-zinc-400 hover:bg-[#141418] hover:text-zinc-200"
                      }`}
                    >
                      <div className="flex items-center gap-2 min-w-0">
                        <span
                          className={`text-[9px] font-mono font-semibold px-1.5 py-0.5 rounded shrink-0 ${item.badgeColor}`}
                        >
                          {item.code}
                        </span>
                        <span className="text-[13px] font-medium truncate">{item.label}</span>
                      </div>
                      {cnt !== null && (
                        <span className="text-[10px] font-mono text-zinc-500 shrink-0">
                          {cnt}
                        </span>
                      )}
                    </button>
                  );
                })}
              </div>
            );
          })}
        </nav>

        <div className="h-11 px-3 border-t border-[#1f1f24] flex items-center justify-between text-zinc-500">
          <div className="flex items-center gap-1">
            <button
              onClick={() => setTab("profiles")}
              title="Profiles"
              className="p-1.5 rounded-md hover:bg-white/5 hover:text-zinc-200 cursor-pointer"
            >
              <Sliders className="w-3.5 h-3.5" />
            </button>
            <button
              onClick={() => setTab("doctor")}
              title="Doctor"
              className="p-1.5 rounded-md hover:bg-white/5 hover:text-zinc-200 cursor-pointer"
            >
              <Stethoscope className="w-3.5 h-3.5" />
            </button>
            <button
              onClick={() => setConsoleOpen((v) => !v)}
              title="Activity Console"
              className="p-1.5 rounded-md hover:bg-white/5 hover:text-zinc-200 cursor-pointer"
            >
              <Terminal className="w-3.5 h-3.5" />
            </button>
          </div>
            <span className="text-[11px] font-mono text-zinc-500">
            v0.5.0 · {pendingChanges === 0 ? "Synced" : `${pendingChanges} pending`}
          </span>
        </div>
      </aside>

      {/* Center + Right */}
      <div className="flex-1 flex flex-col min-w-0 overflow-hidden">
        {/* Top Bar */}
        <header className="h-12 px-5 border-b border-[#1f1f24] bg-[#0b0b0d] flex items-center justify-between shrink-0">
          <div className="flex items-center gap-2 text-xs">
            <span
              className={`text-[10px] font-mono font-semibold px-1.5 py-0.5 rounded ${activeNav.badgeColor}`}
            >
              {activeNav.code}
            </span>
            <span className="text-zinc-400 font-medium">{workspaceLabel}</span>
            <span className="text-zinc-600">/</span>
            <span className="text-zinc-100 font-semibold">{activeNav.label}</span>
          </div>

          <div className="flex items-center gap-1.5">
            <button
              onClick={handlePreviewDiff}
              className="px-2.5 py-1 rounded-md hover:bg-white/5 text-xs text-zinc-400 hover:text-zinc-200 flex items-center gap-1.5 cursor-pointer"
            >
              <Eye className="w-3.5 h-3.5" />
              <span>Diff</span>
            </button>
            <button
              onClick={() => setConsoleOpen((v) => !v)}
              className={`p-1.5 rounded-md hover:bg-white/5 cursor-pointer ${
                consoleOpen ? "text-zinc-100 bg-white/5" : "text-zinc-500"
              }`}
              title="Toggle Activity Console"
            >
              <Terminal className="w-3.5 h-3.5" />
            </button>
            <button
              onClick={() => setRightOpen((v) => !v)}
              className={`p-1.5 rounded-md hover:bg-white/5 cursor-pointer ${
                rightOpen ? "text-zinc-100 bg-white/5" : "text-zinc-500"
              }`}
              title="Toggle Inspector Panel"
            >
              <PanelRight className="w-3.5 h-3.5" />
            </button>
          </div>
        </header>

        {/* Body */}
        <div className="flex-1 flex min-h-0 overflow-hidden">
          {/* Main Scrollable Canvas */}
          <div className="flex-1 flex flex-col min-w-0 overflow-hidden">
            <div className="flex-1 overflow-y-auto px-7 py-6 select-text">
              {tab === "overview" && status && (
                <div className="max-w-4xl mx-auto space-y-5">
                  <div className="t3-card rounded-xl p-4 flex items-center justify-between">
                    <div>
                      <div className="text-xs text-zinc-400">Active Control Plane</div>
                      <div className="text-sm font-semibold text-zinc-100 mt-0.5">
                        {workspaceLabel} · profile <span className="font-mono">{status.active_profile}</span>
                      </div>
                    </div>
                    <div className="flex items-center gap-2">
                      {!mcps["specbox"] && (
                        <button
                          onClick={async () => {
                            await api.registerSelfMcp();
                            notify("Registered 'specbox' MCP server so AI agents can query your stack", "mcp", "ok");
                            refresh();
                          }}
                          className="text-xs px-2.5 py-1 rounded-lg bg-[#1c1c21] hover:bg-[#25252c] border border-[#2c2c34] text-zinc-200 cursor-pointer"
                        >
                          + Expose SpecBox MCP to Agents
                        </button>
                      )}
                      <span
                        className={`text-xs px-2.5 py-1 rounded-full border ${
                          pendingChanges === 0
                            ? "text-emerald-400 border-emerald-500/30 bg-emerald-500/10"
                            : "text-amber-300 border-amber-500/30 bg-amber-500/10"
                        }`}
                      >
                        {pendingChanges === 0 ? "Done · In Sync" : `${pendingChanges} Pending`}
                      </span>
                    </div>
                  </div>

                  {/* T3-style Check | Result Summary Table */}
                  <div className="t3-card rounded-xl overflow-hidden">
                    <table className="w-full text-xs">
                      <thead>
                        <tr className="border-b border-[#222227] text-zinc-400">
                          <th className="text-left px-4 py-2.5 font-medium">Resource</th>
                          <th className="text-left px-4 py-2.5 font-medium">Status</th>
                        </tr>
                      </thead>
                      <tbody className="divide-y divide-[#1d1d22]">
                        <tr className="hover:bg-white/[0.02] cursor-pointer" onClick={() => setTab("mcps")}>
                          <td className="px-4 py-2.5 text-zinc-200">MCP Servers</td>
                          <td className="px-4 py-2.5 font-mono text-zinc-300">{status.mcp_count} active</td>
                        </tr>
                        <tr className="hover:bg-white/[0.02] cursor-pointer" onClick={() => setTab("skills")}>
                          <td className="px-4 py-2.5 text-zinc-200">Skills (SKILL.md)</td>
                          <td className="px-4 py-2.5 font-mono text-zinc-300">{status.skill_count} active</td>
                        </tr>
                        <tr className="hover:bg-white/[0.02] cursor-pointer" onClick={() => setTab("rules")}>
                          <td className="px-4 py-2.5 text-zinc-200">Rules & Instructions</td>
                          <td className="px-4 py-2.5 font-mono text-zinc-300">{status.rule_count} active</td>
                        </tr>
                        <tr className="hover:bg-white/[0.02] cursor-pointer" onClick={() => setTab("memory")}>
                          <td className="px-4 py-2.5 text-zinc-200">Persistent Memory</td>
                          <td className="px-4 py-2.5 font-mono text-zinc-300">{status.memory_count} entries</td>
                        </tr>
                        <tr className="hover:bg-white/[0.02] cursor-pointer" onClick={() => setTab("agents")}>
                          <td className="px-4 py-2.5 text-zinc-200">Agents</td>
                          <td className="px-4 py-2.5 font-mono text-zinc-300">
                            {agents.filter((a) => a.detected).length} detected / {agents.length} total
                          </td>
                        </tr>
                        <tr className="hover:bg-white/[0.02] cursor-pointer" onClick={() => setTab("tools")}>
                          <td className="px-4 py-2.5 text-zinc-200">Agent Tools</td>
                          <td className="px-4 py-2.5 font-mono text-zinc-300">
                            {Object.values(probes).reduce((acc, p) => acc + p.tools.length, 0)} discovered
                          </td>
                        </tr>
                      </tbody>
                    </table>
                  </div>

                  {/* T3-style inline Diff Summary Bar */}
                  <div className="t3-card rounded-xl px-4 py-3 flex items-center justify-between text-xs">
                    <div className="flex items-center gap-3 font-mono">
                      <span className="text-zinc-300">
                        {pendingChanges} changed file{pendingChanges === 1 ? "" : "s"}
                      </span>
                      <span className="text-emerald-400">+{status.mcp_count} mcps</span>
                      <span className="text-zinc-500">{status.skill_count} skills</span>
                      {drifts.length > 0 && (
                        <span className="text-amber-300">
                          · {drifts.length} drifted externally
                        </span>
                      )}
                    </div>
                    <button
                      onClick={handlePreviewDiff}
                      className="px-2.5 py-1 rounded-md bg-[#1c1c21] hover:bg-[#25252c] border border-[#2c2c34] text-zinc-200 flex items-center gap-1.5 cursor-pointer"
                    >
                      <Eye className="w-3.5 h-3.5" /> Open diff
                    </button>
                  </div>

                  {budget && (
                    <div className="t3-card rounded-xl p-4 space-y-3">
                      <div className="flex flex-wrap items-center justify-between gap-2">
                        <div>
                          <div className="text-xs font-semibold text-zinc-200">
                            Context-Window & Token Budget Analyzer
                          </div>
                          <div className="text-[11px] text-zinc-400">
                            Active profile overhead: ~{budget.total_tokens.toLocaleString()} tokens
                            (MCP tools {budget.mcp_tools_tokens} · Skills {budget.skills_tokens} · Rules {budget.rules_tokens} · Memory {budget.memory_tokens})
                          </div>
                        </div>
                        <button
                          onClick={async () => {
                            await api.upsertMcp({
                              name: "specbox-proxy",
                              command: "specbox",
                              args: ["proxy"],
                              url: null,
                              description: "Unified SpecBox MCP Gateway with guardrails, secret injection & audit log",
                            });
                            notify("Added 'specbox-proxy' MCP gateway. Run Sync to expose it to agents.", "proxy", "ok");
                            refresh();
                          }}
                          className="px-2.5 py-1 rounded-md bg-zinc-100 hover:bg-white text-zinc-950 text-[11px] font-semibold cursor-pointer"
                        >
                          + Enable Unified Proxy (`specbox proxy`)
                        </button>
                      </div>
                      {budget.items.length > 0 && (
                        <div className="grid grid-cols-1 md:grid-cols-2 gap-2">
                          {budget.items.slice(0, 6).map((b, i) => (
                            <div key={i} className="px-3 py-2 rounded-lg bg-[#0b0b0d] border border-[#222227] flex items-center justify-between text-xs">
                              <div className="min-w-0">
                                <span className="font-mono text-[10px] px-1.5 py-0.5 rounded bg-white/5 text-zinc-400 mr-2">
                                  {b.category}
                                </span>
                                <span className="font-semibold text-zinc-200">{b.name}</span>
                              </div>
                              <span className="font-mono text-[11px] text-amber-300 shrink-0">
                                ~{b.tokens} tok
                              </span>
                            </div>
                          ))}
                        </div>
                      )}
                      {budget.recommendations.length > 0 && (
                        <div className="text-[11px] text-zinc-400 space-y-0.5">
                          {budget.recommendations.map((rec, i) => (
                            <div key={i}>• {rec}</div>
                          ))}
                        </div>
                      )}
                    </div>
                  )}

                  <div className="t3-card rounded-xl p-4 flex flex-wrap items-center justify-between gap-3">
                    <div>
                      <div className="text-xs font-semibold text-zinc-200">
                        Team Sync (.specbox.toml)
                      </div>
                      <div className="text-[11px] text-zinc-400">
                        {activeWorkspace
                          ? `Share sanitized MCPs, rules, SDKs & guardrails in ${activeWorkspace}/.specbox.toml`
                          : "Select a workspace above to export or import .specbox.toml"}
                      </div>
                    </div>
                    <div className="flex gap-2">
                      <button
                        disabled={!activeWorkspace}
                        onClick={async () => {
                          const path = await api.exportTeamManifest(activeWorkspace);
                          notify(`Exported team manifest to ${path}`, "team", "ok");
                        }}
                        className="px-2.5 py-1 rounded-md bg-[#1c1c21] hover:bg-[#25252c] disabled:opacity-40 border border-[#2c2c34] text-xs text-zinc-200 cursor-pointer"
                      >
                        Export .specbox.toml
                      </button>
                      <button
                        disabled={!activeWorkspace}
                        onClick={async () => {
                          const n = await api.importTeamManifest(activeWorkspace);
                          notify(`Imported ${n} item(s) from .specbox.toml`, "team", "ok");
                          refresh();
                        }}
                        className="px-2.5 py-1 rounded-md bg-zinc-100 hover:bg-white disabled:opacity-40 text-zinc-950 text-xs font-semibold cursor-pointer"
                      >
                        Import .specbox.toml
                      </button>
                    </div>
                  </div>

                  <div className="t3-card rounded-xl p-4 space-y-3">
                    <div className="flex flex-wrap items-center justify-between gap-2">
                      <div>
                        <div className="text-xs font-semibold text-zinc-200">
                          Event Hooks & Auto-Profile Switching
                        </div>
                        <div className="text-[11px] text-zinc-400">
                          Run shell hooks on SpecBox events or auto-select profile from workspace language
                        </div>
                      </div>
                      <button
                        disabled={!activeWorkspace}
                        onClick={async () => {
                          const matched = await api.autoSwitchProfile(activeWorkspace);
                          notify(
                            matched ? `Auto-switched profile to '${matched}'` : "No matching language profile found",
                            "hooks",
                            matched ? "ok" : "info"
                          );
                          refresh();
                        }}
                        className="px-2.5 py-1 rounded-md bg-[#1c1c21] hover:bg-[#25252c] disabled:opacity-40 border border-[#2c2c34] text-xs text-zinc-200 cursor-pointer"
                      >
                        Auto-Switch Profile
                      </button>
                    </div>
                    <div className="flex flex-wrap gap-2">
                      <select
                        value={hkEvent}
                        onChange={(e) => setHkEvent(e.target.value as HookEvent)}
                        className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs"
                      >
                        <option value="post-sync">post-sync</option>
                        <option value="guardrail-deny">guardrail-deny</option>
                        <option value="pre-tool-call">pre-tool-call</option>
                        <option value="post-tool-call">post-tool-call</option>
                      </select>
                      <input
                        value={hkCmd}
                        onChange={(e) => setHkCmd(e.target.value)}
                        placeholder="Shell command (e.g. specbox budget)"
                        className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs font-mono flex-1 min-w-48"
                      />
                      <button
                        onClick={async () => {
                          if (!hkCmd.trim()) return;
                          await api.saveHook({
                            id: `hook-${Date.now()}`,
                            event: hkEvent,
                            command: hkCmd.trim(),
                            enabled: true,
                          });
                          setHkCmd("");
                          notify("Saved event hook", "hooks", "ok");
                          refresh();
                        }}
                        className="px-3 py-1.5 rounded-lg bg-zinc-100 text-zinc-950 text-xs font-semibold cursor-pointer"
                      >
                        + Add Hook
                      </button>
                    </div>
                    {hooks.length > 0 && (
                      <div className="flex flex-wrap gap-1.5">
                        {hooks.map((h) => (
                          <span
                            key={h.id}
                            className="px-2 py-0.5 rounded bg-[#0b0b0d] border border-[#25252b] text-[11px] font-mono flex items-center gap-1.5"
                          >
                            <span className="text-sky-300">{h.event}</span>
                            <span className="text-zinc-300">{h.command}</span>
                            <button
                              onClick={async () => {
                                await api.deleteHook(h.id);
                                refresh();
                              }}
                              className="text-zinc-500 hover:text-rose-400 cursor-pointer"
                            >
                              ×
                            </button>
                          </span>
                        ))}
                      </div>
                    )}
                  </div>

                  <div className="t3-card rounded-xl p-4 space-y-3">
                    <div className="flex flex-wrap items-center justify-between gap-2">
                      <div>
                        <div className="text-xs font-semibold text-zinc-200">
                          Project Scanner & Smart Onboarding (`specbox scan`)
                        </div>
                        <div className="text-[11px] text-zinc-400">
                          Detect stacks, `.env.example` keys, and recommended MCPs/Rules/Skills for the active workspace
                        </div>
                      </div>
                      <button
                        disabled={!activeWorkspace}
                        onClick={async () => {
                          const rep = await api.scanProject(activeWorkspace);
                          setScanReport(rep);
                          notify(`Scanned ${rep.detected_stacks.join(", ") || "workspace"}`, "scan", "ok");
                        }}
                        className="px-3 py-1 rounded-md bg-zinc-100 hover:bg-white disabled:opacity-40 text-zinc-950 text-xs font-semibold cursor-pointer"
                      >
                        Scan Workspace
                      </button>
                    </div>
                    {scanReport && (
                      <div className="space-y-2 text-xs">
                        <div className="flex flex-wrap gap-1.5">
                          {scanReport.detected_stacks.map((s) => (
                            <span key={s} className="px-2 py-0.5 rounded bg-sky-500/15 text-sky-300 font-mono text-[11px]">
                              {s}
                            </span>
                          ))}
                          {scanReport.env_keys_found.map((k) => (
                            <span key={k} className="px-2 py-0.5 rounded bg-amber-500/15 text-amber-300 font-mono text-[11px]">
                              env: {k}
                            </span>
                          ))}
                        </div>
                        <div className="flex items-center justify-between gap-2">
                          <div className="text-[11px] text-zinc-400 font-mono">
                            Recommended MCPs: {scanReport.recommended_mcps.join(", ")} · Rules: {scanReport.recommended_rules.join(", ")}
                          </div>
                          <button
                            onClick={async () => {
                              let added = 0;
                              for (const name of scanReport.recommended_mcps) {
                                const preset = MCP_CATALOG.find((m) => m.name === name);
                                if (preset && !mcps[preset.name]) {
                                  await api.upsertMcp({
                                    name: preset.name,
                                    command: preset.command,
                                    args: preset.args,
                                    env: preset.env,
                                    url: null,
                                    description: preset.description,
                                  });
                                  added++;
                                }
                              }
                              for (const rName of scanReport.recommended_rules) {
                                const preset = RULE_CATALOG.find((r) => r.name === rName);
                                if (preset && !rules.some((r) => r.name === preset.name)) {
                                  await api.upsertRule(preset.name, preset.content);
                                  added++;
                                }
                              }
                              notify(`Installed ${added} recommended item(s)`, "scan", "ok");
                              refresh();
                            }}
                            className="px-2.5 py-1 rounded bg-[#1c1c21] hover:bg-[#25252c] border border-[#2c2c34] text-[11px] text-zinc-200 shrink-0 cursor-pointer"
                          >
                            + Install Recommended Stack
                          </button>
                        </div>
                      </div>
                    )}
                  </div>

                  <ResourceGraphCard />

                  <div className="t3-card rounded-xl p-4 space-y-3">
                    <div className="text-xs font-semibold text-zinc-200">
                      Scheduled Automations
                    </div>
                    <div className="flex flex-wrap gap-2">
                      <input
                        value={schName}
                        onChange={(e) => setSchName(e.target.value)}
                        placeholder="Job name (e.g. Nightly Evals)"
                        className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs flex-1 min-w-40"
                      />
                      <select
                        value={schAction}
                        onChange={(e) => setSchAction(e.target.value)}
                        className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs"
                      >
                        <option value="eval">Run Evals</option>
                        <option value="ci">Run CI Gate</option>
                        <option value="drift">Check Drift</option>
                        <option value="sync">Sync Agents</option>
                      </select>
                      <input
                        value={schMins}
                        onChange={(e) => setSchMins(e.target.value)}
                        placeholder="Mins"
                        className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs w-20 font-mono"
                      />
                      <button
                        onClick={async () => {
                          if (!schName.trim()) return;
                          await api.saveSchedule({
                            id: `sch-${Date.now()}`,
                            name: schName.trim(),
                            action: schAction,
                            target: null,
                            interval_mins: Number(schMins) || 60,
                            enabled: true,
                          });
                          setSchName("");
                          notify("Saved scheduled job", "schedule", "ok");
                          refresh();
                        }}
                        className="px-3 py-1.5 rounded-lg bg-[#1c1c21] border border-[#2a2a32] text-xs cursor-pointer"
                      >
                        + Add Job
                      </button>
                    </div>
                    {schedules.length > 0 && (
                      <div className="space-y-1.5">
                        {schedules.map((j) => (
                          <div key={j.id} className="px-3 py-2 rounded-lg bg-[#0b0b0d] border border-[#222227] flex items-center justify-between text-xs">
                            <div>
                              <span className="font-semibold text-zinc-200">{j.name}</span>{" "}
                              <span className="font-mono text-zinc-500">[{j.action} every {j.interval_mins}m]</span>
                              {j.last_status && <span className="ml-2 text-zinc-400 font-mono">· {j.last_status}</span>}
                            </div>
                            <div className="flex items-center gap-2">
                              <button
                                onClick={async () => {
                                  const res = await api.runScheduleNow(j.id);
                                  notify(res.detail, "schedule", res.ok ? "ok" : "warn");
                                  refresh();
                                }}
                                className="px-2.5 py-0.5 rounded bg-zinc-100 text-zinc-950 text-[11px] font-semibold cursor-pointer"
                              >
                                Run Now
                              </button>
                              <button
                                onClick={async () => {
                                  await api.deleteSchedule(j.id);
                                  refresh();
                                }}
                                className="text-rose-400 cursor-pointer"
                              >
                                ×
                              </button>
                            </div>
                          </div>
                        ))}
                      </div>
                    )}
                  </div>
                </div>
              )}

              {tab === "agents" && (
                <div className="max-w-4xl mx-auto space-y-4">
                  <div className="t3-card rounded-xl p-4 space-y-2.5">
                    <div className="text-xs font-semibold text-zinc-200">Add Custom Agent Adapter</div>
                    <div className="flex flex-wrap gap-2">
                      <input
                        value={ctId}
                        onChange={(e) => setCtId(e.target.value)}
                        placeholder="ID (e.g. zed)"
                        className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs w-28"
                      />
                      <input
                        value={ctName}
                        onChange={(e) => setCtName(e.target.value)}
                        placeholder="Display Name"
                        className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs flex-1 min-w-32"
                      />
                      <input
                        value={ctPath}
                        onChange={(e) => setCtPath(e.target.value)}
                        placeholder="MCP Config Path"
                        className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs flex-1 min-w-44"
                      />
                      <select
                        value={ctFormat}
                        onChange={(e) => setCtFormat(e.target.value as typeof ctFormat)}
                        className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs"
                      >
                        <option value="standard-json">Standard JSON (mcpServers)</option>
                        <option value="opencode-json">OpenCode JSON (mcp)</option>
                        <option value="codex-toml">Codex TOML (mcp_servers)</option>
                        <option value="vscode-json">VS Code JSON (servers)</option>
                      </select>
                      <input
                        value={ctSkills}
                        onChange={(e) => setCtSkills(e.target.value)}
                        placeholder="Skills Dir (opt)"
                        className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs flex-1 min-w-32"
                      />
                      <input
                        value={ctInstr}
                        onChange={(e) => setCtInstr(e.target.value)}
                        placeholder="Instructions MD (opt)"
                        className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs flex-1 min-w-32"
                      />
                      <button
                        onClick={async () => {
                          if (!ctId.trim() || !ctName.trim() || !ctPath.trim()) {
                            return notify("ID, Name, and MCP Config Path are required", "agent", "warn");
                          }
                          await api.addCustomTarget({
                            id: ctId.trim(),
                            displayName: ctName.trim(),
                            mcpConfigPath: ctPath.trim(),
                            mcpFormat: ctFormat,
                            skillsDir: ctSkills.trim() || null,
                            instructionsFile: ctInstr.trim() || null,
                          });
                          setCtId("");
                          setCtName("");
                          setCtPath("");
                          setCtSkills("");
                          setCtInstr("");
                          notify("Added custom agent adapter", "agent", "ok");
                          refresh();
                        }}
                        className="px-3.5 py-1.5 rounded-lg bg-zinc-100 hover:bg-white text-zinc-950 text-xs font-semibold cursor-pointer"
                      >
                      Add Agent
                      </button>
                    </div>
                  </div>

                  <div className="t3-card rounded-xl p-3 flex flex-wrap items-center justify-between gap-2">
                    <div className="text-xs text-zinc-300">
                      <span className="font-semibold">{agents.filter((a) => a.enabled).length}</span> / {agents.length} agents enabled ·{" "}
                      <span className="text-emerald-400">{agents.filter((a) => a.detected).length} detected</span>
                    </div>
                    <div className="flex flex-wrap gap-1.5">
                      <button
                        onClick={async () => {
                          try {
                            for (const a of agents) {
                              const next = a.detected;
                              if (a.enabled !== next) {
                                if (a.is_custom) await api.setCustomTargetEnabled(a.id, next);
                                else await api.setTargetEnabled(a.id as TargetId, next);
                              }
                            }
                            notify("Enabled all detected coding agents", "agent", "ok");
                            refresh();
                          } catch (e) {
                            notify(String(e), "agent", "error");
                          }
                        }}
                        className="px-2.5 py-1 rounded-md bg-[#1c1c21] hover:bg-[#25252c] border border-[#2a2a32] text-xs cursor-pointer"
                      >
                        Enable Detected
                      </button>
                      <button
                        onClick={async () => {
                          try {
                            for (const a of agents) {
                              if (!a.enabled) {
                                if (a.is_custom) await api.setCustomTargetEnabled(a.id, true);
                                else await api.setTargetEnabled(a.id as TargetId, true);
                              }
                            }
                            notify("Enabled all coding agents", "agent", "ok");
                            refresh();
                          } catch (e) {
                            notify(String(e), "agent", "error");
                          }
                        }}
                        className="px-2.5 py-1 rounded-md bg-[#1c1c21] hover:bg-[#25252c] border border-[#2a2a32] text-xs cursor-pointer"
                      >
                        Enable All
                      </button>
                      <button
                        onClick={async () => {
                          try {
                            for (const a of agents) {
                              if (a.enabled) {
                                if (a.is_custom) await api.setCustomTargetEnabled(a.id, false);
                                else await api.setTargetEnabled(a.id as TargetId, false);
                              }
                            }
                            notify("Disabled all coding agents", "agent", "info");
                            refresh();
                          } catch (e) {
                            notify(String(e), "agent", "error");
                          }
                        }}
                        className="px-2.5 py-1 rounded-md bg-[#1c1c21] hover:bg-[#25252c] border border-[#2a2a32] text-xs cursor-pointer"
                      >
                        Disable All
                      </button>
                    </div>
                  </div>

                  <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
                    {agents.map((a) => (
                      <div key={a.id} className="p-4 rounded-xl t3-card flex flex-col justify-between gap-3">
                        <div className="flex items-start justify-between gap-2">
                          <div className="min-w-0">
                            <div className="font-semibold text-sm flex items-center gap-2 flex-wrap">
                              {a.display_name}
                              {a.is_custom && (
                                <span className="text-[10px] px-1.5 py-0.5 rounded bg-white/10 text-zinc-300">
                                  custom
                                </span>
                              )}
                              <span
                                className={`text-[10px] px-2 py-0.5 rounded-full border ${
                                  a.detected
                                    ? "text-emerald-400 border-emerald-500/30 bg-emerald-500/10"
                                    : "text-zinc-500 border-[#27272d]"
                                }`}
                              >
                                {a.detected ? "detected" : "not found"}
                              </span>
                            </div>
                            <div className="text-[11px] font-mono text-zinc-500 mt-1.5 break-all">
                              {a.mcp_config_path}
                            </div>
                          </div>
                          <div className="flex items-center gap-1 shrink-0">
                            <button
                              onClick={async () => {
                                try {
                                  const content = await api.readFilePreview(a.mcp_config_path);
                                  setInspectedAgent({
                                    name: a.display_name,
                                    path: a.mcp_config_path,
                                    content,
                                  });
                                } catch (e) {
                                  notify(`Could not read config: ${e}`, "agent", "warn");
                                }
                              }}
                              className="p-1.5 rounded-md hover:bg-white/10 text-zinc-400 cursor-pointer"
                              title="Inspect config"
                            >
                              <FileCode2 className="w-3.5 h-3.5" />
                            </button>
                            <button
                              onClick={() => api.openPathInOs(a.mcp_config_path)}
                              className="p-1.5 rounded-md hover:bg-white/10 text-zinc-400 cursor-pointer"
                              title="Open in OS editor"
                            >
                              <ExternalLink className="w-3.5 h-3.5" />
                            </button>
                            {a.cli_installed && (
                              <button
                                onClick={() => api.launchAgent(a.slug)}
                                className="p-1.5 rounded-md hover:bg-white/10 text-zinc-300 cursor-pointer"
                                title="Launch agent"
                              >
                                <Rocket className="w-3.5 h-3.5" />
                              </button>
                            )}
                            <button
                              onClick={async () => {
                                try {
                                  if (a.is_custom) {
                                    await api.setCustomTargetEnabled(a.id, !a.enabled);
                                  } else {
                                    await api.setTargetEnabled(a.id as TargetId, !a.enabled);
                                  }
                                  notify(`${a.display_name} ${!a.enabled ? "enabled" : "disabled"}`, "agent", "ok");
                                  refresh();
                                } catch (e) {
                                  notify(`Failed to toggle ${a.display_name}: ${String(e)}`, "agent", "error");
                                }
                              }}
                              className={`px-2.5 py-1 rounded-md text-xs font-medium cursor-pointer border ${
                                a.enabled
                                  ? "bg-white/10 text-zinc-100 border-[#34343c]"
                                  : "bg-transparent text-zinc-500 border-[#25252b]"
                              }`}
                            >
                              {a.enabled ? "Enabled" : "Disabled"}
                            </button>
                            {a.is_custom && (
                              <button
                                onClick={async () => {
                                  await api.removeCustomTarget(a.id);
                                  refresh();
                                }}
                                className="p-1.5 rounded-md hover:bg-rose-500/15 text-rose-400 cursor-pointer"
                              >
                                <Trash2 className="w-3.5 h-3.5" />
                              </button>
                            )}
                          </div>
                        </div>
                      </div>
                    ))}
                  </div>

                  {inspectedAgent && (
                    <div className="p-4 rounded-xl t3-card space-y-2">
                      <div className="flex items-center justify-between">
                        <div className="text-xs font-mono text-zinc-300">
                          {inspectedAgent.name}: {inspectedAgent.path}
                        </div>
                        <button
                          onClick={() => setInspectedAgent(null)}
                          className="text-xs text-zinc-400 hover:text-white cursor-pointer"
                        >
                          Close
                        </button>
                      </div>
                      <pre className="p-3 rounded-lg bg-[#0b0b0d] border border-[#222227] text-xs font-mono text-zinc-300 overflow-x-auto max-h-64">
                        {inspectedAgent.content}
                      </pre>
                    </div>
                  )}
                </div>
              )}

              {tab === "tools" && (
                <div className="max-w-4xl mx-auto space-y-4">
                  <div className="p-3.5 rounded-xl t3-card flex flex-wrap items-center justify-between gap-3">
                    <input
                      value={toolSearch}
                      onChange={(e) => setToolSearch(e.target.value)}
                      placeholder="Filter tools by name, MCP server, or description..."
                      className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs flex-1 min-w-56"
                    />
                    <button
                      disabled={probingAll}
                      onClick={async () => {
                        const enabledMcps = Object.entries(mcps).filter(([, s]) => s.enabled);
                        if (enabledMcps.length === 0) {
                          return notify("No enabled MCPs to probe", "tools", "warn");
                        }
                        setProbingAll(true);
                        try {
                          const results = await Promise.all(
                            enabledMcps.map(([name]) => api.checkMcp(name))
                          );
                          const next: Record<string, ProbeResult> = { ...probes };
                          let total = 0;
                          for (const r of results) {
                            next[r.name] = r;
                            total += r.tools.length;
                          }
                          setProbes(next);
                          notify(
                            `Discovered ${total} tool(s) across ${results.length} MCP(s)`,
                            "tools",
                            "ok"
                          );
                        } finally {
                          setProbingAll(false);
                        }
                      }}
                      className="px-3.5 py-1.5 rounded-lg bg-zinc-100 hover:bg-white disabled:opacity-50 text-zinc-950 text-xs font-semibold flex items-center gap-1.5 cursor-pointer"
                    >
                      <RefreshCw className={`w-3.5 h-3.5 ${probingAll ? "animate-spin" : ""}`} />
                      {probingAll ? "Discovering..." : "Discover Tools"}
                    </button>
                  </div>

                  {(() => {
                    const allTools = Object.entries(probes).flatMap(([mcpName, probe]) => {
                      const srv = mcps[mcpName];
                      const targetLabels = srv?.targets
                        ? srv.targets.join(", ")
                        : "all enabled agents";
                      return probe.tools.map((t) => ({
                        mcpName,
                        toolName: t.name,
                        description: t.description || "",
                        targets: targetLabels,
                      }));
                    });
                    const q = toolSearch.trim().toLowerCase();
                    const filtered = allTools.filter(
                      (t) =>
                        !q ||
                        t.toolName.toLowerCase().includes(q) ||
                        t.mcpName.toLowerCase().includes(q) ||
                        t.description.toLowerCase().includes(q)
                    );

                    if (allTools.length === 0) {
                      return (
                        <div className="p-10 text-center t3-card rounded-xl space-y-2">
                          <Wrench className="w-6 h-6 text-zinc-500 mx-auto" />
                          <div className="text-sm font-medium text-zinc-200">
                            No agent tools discovered yet
                          </div>
                          <p className="text-xs text-zinc-500">
                            Click <strong>Discover Tools</strong> above to query{" "}
                            <code className="font-mono">tools/list</code> from your enabled MCP servers.
                          </p>
                        </div>
                      );
                    }

                    return (
                      <div className="t3-card rounded-xl overflow-hidden">
                        <table className="w-full text-xs">
                          <thead>
                            <tr className="border-b border-[#222227] text-zinc-400">
                              <th className="text-left px-4 py-2.5 font-medium">Tool</th>
                              <th className="text-left px-4 py-2.5 font-medium">MCP</th>
                              <th className="text-left px-4 py-2.5 font-medium">Description</th>
                              <th className="text-left px-4 py-2.5 font-medium">Available To</th>
                              <th className="text-right px-4 py-2.5 font-medium">Permission</th>
                            </tr>
                          </thead>
                          <tbody className="divide-y divide-[#1d1d22]">
                            {filtered.map((t) => {
                              const toolKey = `${t.mcpName}:${t.toolName}`;
                              const isDisabled = disabledTools.includes(toolKey);
                              return (
                                <tr key={toolKey} className="hover:bg-white/[0.02]">
                                  <td className={`px-4 py-2.5 font-mono font-semibold ${isDisabled ? "text-zinc-500 line-through" : "text-zinc-100"}`}>
                                    {t.toolName}
                                  </td>
                                  <td className="px-4 py-2.5 font-mono text-zinc-300">{t.mcpName}</td>
                                  <td className="px-4 py-2.5 text-zinc-400 max-w-md truncate">
                                    {t.description || "—"}
                                  </td>
                                  <td className="px-4 py-2.5 font-mono text-zinc-500">
                                    {t.targets}
                                  </td>
                                  <td className="px-4 py-2.5 text-right space-x-1.5">
                                    <button
                                      onClick={() => {
                                        setPgMcp(t.mcpName);
                                        setPgTool(t.toolName);
                                        setPgArgs("{}");
                                      }}
                                      className="px-2 py-0.5 rounded text-[11px] border border-[#2c2c34] bg-[#1c1c21] text-zinc-200 hover:bg-[#25252c] cursor-pointer"
                                    >
                                      Test
                                    </button>
                                    <button
                                      onClick={async () => {
                                        await api.setToolEnabled(t.mcpName, t.toolName, isDisabled);
                                        refresh();
                                      }}
                                      className={`px-2 py-0.5 rounded text-[11px] border cursor-pointer ${
                                        isDisabled
                                          ? "border-rose-500/30 bg-rose-500/10 text-rose-300"
                                          : "border-emerald-500/30 bg-emerald-500/10 text-emerald-300"
                                      }`}
                                    >
                                      {isDisabled ? "Blocked" : "Allowed"}
                                    </button>
                                  </td>
                                </tr>
                              );
                            })}
                          </tbody>
                        </table>
                      </div>
                    );
                  })()}

                  <div className="t3-card rounded-xl p-4 space-y-3">
                    <div className="flex items-center justify-between">
                      <div>
                        <div className="text-xs font-semibold text-zinc-200">
                          Interactive MCP Tool Playground (tools/call)
                        </div>
                        <div className="text-[11px] text-zinc-400">
                          Execute live JSON-RPC tools/call with keyring secret injection, guardrails & output redaction
                        </div>
                      </div>
                      {pgResult && (
                        <span className={`text-[11px] font-mono ${pgResult.ok ? "text-emerald-400" : "text-rose-400"}`}>
                          {pgResult.ok ? "✓ OK" : "✗ Error"} · {pgResult.duration_ms}ms · {pgResult.policy_status}
                        </span>
                      )}
                    </div>
                    <div className="grid grid-cols-1 md:grid-cols-3 gap-2">
                      <select
                        value={pgMcp}
                        onChange={(e) => setPgMcp(e.target.value)}
                        className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs"
                      >
                        <option value="">Select MCP server...</option>
                        {Object.keys(mcps).map((name) => (
                          <option key={name} value={name}>{name}</option>
                        ))}
                      </select>
                      <input
                        value={pgTool}
                        onChange={(e) => setPgTool(e.target.value)}
                        placeholder="Tool name (e.g. list_directory)"
                        className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs font-mono"
                      />
                      <button
                        disabled={pgRunning || !pgMcp || !pgTool.trim()}
                        onClick={async () => {
                          setPgRunning(true);
                          try {
                            const parsed = JSON.parse(pgArgs || "{}");
                            const res = await api.callMcpTool(pgMcp, pgTool.trim(), parsed);
                            setPgResult(res);
                            api.getAuditLog(40).then(setAuditLogs).catch(() => {});
                          } catch (e) {
                            notify(`Tool call error: ${String(e)}`, "tools", "error");
                          } finally {
                            setPgRunning(false);
                          }
                        }}
                        className="px-3 py-1.5 rounded-lg bg-zinc-100 hover:bg-white disabled:opacity-40 text-zinc-950 text-xs font-semibold cursor-pointer"
                      >
                        {pgRunning ? "Running..." : "Run tools/call"}
                      </button>
                    </div>
                    {(() => {
                      const schema = probes[pgMcp]?.tools.find((t) => t.name === pgTool)?.input_schema as
                        | { properties?: Record<string, { type?: string; description?: string; enum?: string[] }>; required?: string[] }
                        | undefined;
                      const props = schema?.properties;
                      if (!props || Object.keys(props).length === 0) return null;
                      let currentObj: Record<string, unknown> = {};
                      try {
                        currentObj = JSON.parse(pgArgs || "{}") || {};
                      } catch {
                        currentObj = {};
                      }
                      const reqSet = new Set(schema?.required ?? []);
                      return (
                        <div className="grid grid-cols-1 md:grid-cols-2 gap-2 p-3 rounded-lg bg-[#0b0b0d] border border-[#222227]">
                          {Object.entries(props).map(([key, prop]) => {
                            const val = currentObj[key];
                            const setField = (nextVal: unknown) => {
                              const updated = { ...currentObj, [key]: nextVal };
                              setPgArgs(JSON.stringify(updated, null, 2));
                            };
                            return (
                              <div key={key} className="space-y-1">
                                <label className="text-[11px] font-mono text-zinc-300 flex items-center gap-1">
                                  <span>{key}</span>
                                  {reqSet.has(key) && <span className="text-rose-400">*</span>}
                                  {prop.type && <span className="text-zinc-500">({prop.type})</span>}
                                </label>
                                {prop.enum ? (
                                  <select
                                    value={String(val ?? "")}
                                    onChange={(e) => setField(e.target.value)}
                                    className="w-full px-2 py-1 rounded bg-[#141418] border border-[#25252b] text-xs font-mono"
                                  >
                                    <option value="">Select...</option>
                                    {prop.enum.map((opt) => (
                                      <option key={opt} value={opt}>{opt}</option>
                                    ))}
                                  </select>
                                ) : prop.type === "boolean" ? (
                                  <input
                                    type="checkbox"
                                    checked={Boolean(val)}
                                    onChange={(e) => setField(e.target.checked)}
                                  />
                                ) : (
                                  <input
                                    value={val === undefined ? "" : String(val)}
                                    onChange={(e) =>
                                      setField(
                                        prop.type === "number" || prop.type === "integer"
                                          ? Number(e.target.value)
                                          : e.target.value
                                      )
                                    }
                                    placeholder={prop.description || key}
                                    className="w-full px-2 py-1 rounded bg-[#141418] border border-[#25252b] text-xs font-mono"
                                  />
                                )}
                              </div>
                            );
                          })}
                        </div>
                      );
                    })()}
                    <textarea
                      value={pgArgs}
                      onChange={(e) => setPgArgs(e.target.value)}
                      rows={3}
                      placeholder='{"path": "."}'
                      className="w-full px-3 py-2 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs font-mono text-zinc-200"
                    />
                    {pgResult && (
                      <pre className="p-3 rounded-lg bg-[#0b0b0d] border border-[#222227] text-[11px] font-mono text-zinc-300 overflow-x-auto max-h-56">
                        {pgResult.raw_text}
                        {pgResult.stderr ? `\n\n[stderr]\n${pgResult.stderr}` : ""}
                      </pre>
                    )}
                  </div>

                  {guardrails && (
                    <div className="t3-card rounded-xl p-4 space-y-3">
                      <div className="flex items-center justify-between">
                        <div className="text-xs font-semibold text-zinc-200">
                          Guardrails & Tool Approval Policies
                        </div>
                        <label className="flex items-center gap-1.5 text-xs text-zinc-300 cursor-pointer">
                          <input
                            type="checkbox"
                            checked={guardrails.redact_secrets}
                            onChange={async (e) => {
                              const next = { ...guardrails, redact_secrets: e.target.checked };
                              setGuardrails(next);
                              await api.saveGuardrails(next);
                            }}
                          />
                          Redact secrets in outputs
                        </label>
                      </div>
                      <div className="flex flex-wrap gap-2">
                        <input
                          value={newRulePat}
                          onChange={(e) => setNewRulePat(e.target.value)}
                          placeholder="Pattern (e.g. filesystem:delete_* or postgres:*)"
                          className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs flex-1 min-w-48 font-mono"
                        />
                        <select
                          value={newRuleAct}
                          onChange={(e) => setNewRuleAct(e.target.value as ToolPolicyAction)}
                          className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs"
                        >
                          <option value="allow">Allow</option>
                          <option value="confirm">Confirm</option>
                          <option value="deny">Deny</option>
                        </select>
                        <button
                          onClick={async () => {
                            if (!newRulePat.trim()) return;
                            const next: GuardrailsConfig = {
                              ...guardrails,
                              rules: [
                                ...guardrails.rules,
                                { pattern: newRulePat.trim(), action: newRuleAct, reason: null },
                              ],
                            };
                            setGuardrails(next);
                            await api.saveGuardrails(next);
                            setNewRulePat("");
                            notify("Saved guardrail policy rule", "guardrails", "ok");
                          }}
                          className="px-3 py-1.5 rounded-lg bg-[#1c1c21] border border-[#2a2a32] text-xs cursor-pointer"
                        >
                          + Add Rule
                        </button>
                      </div>
                      {guardrails.rules.length > 0 && (
                        <div className="flex flex-wrap gap-1.5">
                          {guardrails.rules.map((r, i) => (
                            <span
                              key={i}
                              className="px-2 py-0.5 rounded bg-[#0b0b0d] border border-[#25252b] text-[11px] font-mono flex items-center gap-1.5"
                            >
                              <span className="text-zinc-200">{r.pattern}</span>
                              <span className={r.action === "deny" ? "text-rose-400" : r.action === "confirm" ? "text-amber-300" : "text-emerald-400"}>
                                {r.action}
                              </span>
                              <button
                                onClick={async () => {
                                  const next = {
                                    ...guardrails,
                                    rules: guardrails.rules.filter((_, idx) => idx !== i),
                                  };
                                  setGuardrails(next);
                                  await api.saveGuardrails(next);
                                }}
                                className="text-zinc-500 hover:text-rose-400 cursor-pointer"
                              >
                                ×
                              </button>
                            </span>
                          ))}
                        </div>
                      )}
                    </div>
                  )}

                  {auditLogs.length > 0 && (
                    <div className="t3-card rounded-xl overflow-hidden">
                      <div className="px-4 py-2.5 border-b border-[#222227] flex items-center justify-between">
                        <span className="text-xs font-semibold text-zinc-200">
                          MCP Tool Call Audit Trail ({auditLogs.length})
                        </span>
                        <button
                          onClick={() => api.getAuditLog(40).then(setAuditLogs)}
                          className="text-[11px] text-zinc-400 hover:text-zinc-200 cursor-pointer"
                        >
                          Refresh
                        </button>
                      </div>
                      <div className="divide-y divide-[#1d1d22] max-h-56 overflow-y-auto">
                        {auditLogs.map((a, i) => (
                          <div key={i} className="px-4 py-2 text-xs flex items-center justify-between gap-3">
                            <div className="min-w-0 truncate">
                              <span className="font-mono text-[10px] px-1.5 py-0.5 rounded bg-white/5 text-zinc-400 mr-2">
                                {a.source}
                              </span>
                              <span className="font-mono font-semibold text-zinc-200">
                                {a.mcp}:{a.tool}
                              </span>{" "}
                              <span className="text-zinc-500">{a.detail}</span>
                            </div>
                            <span className={`font-mono text-[11px] shrink-0 ${a.status === "ok" ? "text-emerald-400" : "text-rose-400"}`}>
                              {a.status} · {a.duration_ms}ms
                            </span>
                          </div>
                        ))}
                      </div>
                    </div>
                  )}

                  {telemetry && telemetry.total_calls > 0 && (
                    <div className="t3-card rounded-xl p-4 space-y-3">
                      <div className="flex flex-wrap items-center justify-between gap-2">
                        <div className="text-xs font-semibold text-zinc-200">
                          Latency & Reliability Telemetry
                        </div>
                        <div className="text-[11px] font-mono text-zinc-400">
                          {telemetry.total_calls} calls · {telemetry.ok_count} ok · {telemetry.error_count} err · {telemetry.denied_count} denied · avg {telemetry.avg_latency_ms}ms · p95 {telemetry.p95_latency_ms}ms
                        </div>
                      </div>
                      <div className="grid grid-cols-1 md:grid-cols-2 gap-2">
                        {telemetry.by_mcp.map((m) => (
                          <div key={m.mcp} className="px-3 py-2 rounded-lg bg-[#0b0b0d] border border-[#222227] flex items-center justify-between text-xs">
                            <span className="font-mono font-semibold text-zinc-200">{m.mcp}</span>
                            <span className="font-mono text-[11px] text-zinc-400">
                              {m.calls} calls · {m.ok_count}/{m.calls} ok · avg {m.avg_latency_ms}ms · p95 {m.p95_latency_ms}ms
                            </span>
                          </div>
                        ))}
                      </div>
                    </div>
                  )}

                  <div className="t3-card rounded-xl p-4 space-y-3">
                    <div>
                      <div className="text-xs font-semibold text-zinc-200">
                        Multi-Step Tool Workflows (Composite Proxy Tools)
                      </div>
                      <div className="text-[11px] text-zinc-400">
                        Chain tools with <code className="font-mono">{`{{prev}}`}</code> piping; saved workflows are exposed as <code className="font-mono">workflow__&lt;id&gt;</code> in <code className="font-mono">specbox proxy</code>
                      </div>
                    </div>
                    <div className="flex flex-wrap gap-2">
                      <input
                        value={wfName}
                        onChange={(e) => setWfName(e.target.value)}
                        placeholder="Workflow name (e.g. inspect-repo)"
                        className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs flex-1 min-w-44"
                      />
                      <button
                        onClick={async () => {
                          if (!wfName.trim()) return;
                          try {
                            const steps = JSON.parse(wfStepsJson);
                            const id = wfName.trim().toLowerCase().replace(/[^a-z0-9_-]/g, "-");
                            await api.saveWorkflow({ id, name: wfName.trim(), description: `${steps.length} step(s)`, steps });
                            setWfName("");
                            notify(`Saved workflow '${id}'`, "workflow", "ok");
                            refresh();
                          } catch (e) {
                            notify(`Invalid steps JSON: ${String(e)}`, "workflow", "error");
                          }
                        }}
                        className="px-3 py-1.5 rounded-lg bg-[#1c1c21] border border-[#2a2a32] text-xs cursor-pointer"
                      >
                        + Save Workflow
                      </button>
                    </div>
                    <textarea
                      value={wfStepsJson}
                      onChange={(e) => setWfStepsJson(e.target.value)}
                      rows={2}
                      className="w-full px-3 py-2 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs font-mono text-zinc-200"
                    />
                    {workflows.length > 0 && (
                      <div className="space-y-1.5">
                        {workflows.map((w) => (
                          <div key={w.id} className="px-3 py-2 rounded-lg bg-[#0b0b0d] border border-[#222227] flex items-center justify-between text-xs">
                            <div>
                              <span className="font-semibold text-zinc-200">{w.name}</span>{" "}
                              <span className="font-mono text-zinc-500">workflow__{w.id} ({w.steps.length} steps)</span>
                            </div>
                            <div className="flex items-center gap-2">
                              <button
                                onClick={async () => {
                                  const res = await api.runWorkflow(w.id);
                                  setWfRunResult(res);
                                  notify(`Workflow '${w.name}': ${res.ok ? "OK" : "failed"} (${res.total_duration_ms}ms)`, "workflow", res.ok ? "ok" : "warn");
                                }}
                                className="px-2.5 py-1 rounded bg-zinc-100 text-zinc-950 text-[11px] font-semibold cursor-pointer"
                              >
                                Run
                              </button>
                              <button
                                onClick={async () => {
                                  await api.deleteWorkflow(w.id);
                                  refresh();
                                }}
                                className="text-rose-400 hover:text-rose-300 cursor-pointer"
                              >
                                ×
                              </button>
                            </div>
                          </div>
                        ))}
                      </div>
                    )}
                    {wfRunResult && (
                      <pre className="p-3 rounded-lg bg-[#0b0b0d] border border-[#222227] text-[11px] font-mono text-zinc-300 overflow-x-auto max-h-40">
                        {wfRunResult.final_output}
                      </pre>
                    )}
                  </div>

                  <div className="t3-card rounded-xl p-4 space-y-3">
                    <div className="flex items-center justify-between">
                      <div>
                        <div className="text-xs font-semibold text-zinc-200">
                          MCP Eval & Regression Suite
                        </div>
                        <div className="text-[11px] text-zinc-400">
                          Verify MCP tools return expected outputs within latency budgets
                        </div>
                      </div>
                      <button
                        disabled={evals.length === 0}
                        onClick={async () => {
                          const res = await api.runEvals();
                          setEvalResults(res);
                          const passed = res.filter((r) => r.passed).length;
                          notify(`Evals: ${passed}/${res.length} passed`, "eval", passed === res.length ? "ok" : "warn");
                        }}
                        className="px-3 py-1.5 rounded-lg bg-zinc-100 hover:bg-white disabled:opacity-40 text-zinc-950 text-xs font-semibold cursor-pointer"
                      >
                        Run All Evals ({evals.length})
                      </button>
                    </div>
                    <div className="flex flex-wrap gap-2">
                      <input
                        value={evName}
                        onChange={(e) => setEvName(e.target.value)}
                        placeholder="Eval name"
                        className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs w-36"
                      />
                      <input
                        value={evMcp}
                        onChange={(e) => setEvMcp(e.target.value)}
                        placeholder="MCP"
                        className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs font-mono w-28"
                      />
                      <input
                        value={evTool}
                        onChange={(e) => setEvTool(e.target.value)}
                        placeholder="Tool"
                        className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs font-mono w-32"
                      />
                      <input
                        value={evContains}
                        onChange={(e) => setEvContains(e.target.value)}
                        placeholder="Expect output contains (opt)"
                        className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs flex-1 min-w-36"
                      />
                      <button
                        onClick={async () => {
                          if (!evName.trim() || !evMcp.trim() || !evTool.trim()) return;
                          await api.saveEval({
                            id: `eval-${Date.now()}`,
                            name: evName.trim(),
                            mcp: evMcp.trim(),
                            tool: evTool.trim(),
                            arguments: {},
                            expect_ok: true,
                            expect_contains: evContains.trim() || null,
                            max_latency_ms: 5000,
                          });
                          setEvName("");
                          setEvMcp("");
                          setEvTool("");
                          setEvContains("");
                          notify("Saved eval case", "eval", "ok");
                          refresh();
                        }}
                        className="px-3 py-1.5 rounded-lg bg-[#1c1c21] border border-[#2a2a32] text-xs cursor-pointer"
                      >
                        + Add Eval
                      </button>
                    </div>
                    {evalResults.length > 0 && (
                      <div className="space-y-1">
                        {evalResults.map((r) => (
                          <div key={r.id} className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#222227] flex items-center justify-between text-xs">
                            <span className="font-semibold text-zinc-200">{r.name}</span>
                            <span className={`font-mono text-[11px] ${r.passed ? "text-emerald-400" : "text-rose-400"}`}>
                              {r.passed ? "✓ PASS" : "✗ FAIL"} · {r.detail}
                            </span>
                          </div>
                        ))}
                      </div>
                    )}
                  </div>
                </div>
              )}

              {tab === "environments" && (
                <div className="max-w-4xl mx-auto space-y-4">
                  <div className="p-4 rounded-xl t3-card space-y-3">
                    <div className="flex items-center justify-between">
                      <div>
                        <div className="text-sm font-semibold text-zinc-100">
                          Sandboxes & Development Environments
                        </div>
                        <div className="text-xs text-zinc-400">
                          Manage Docker containers, WSL distros, Git worktrees, and local dev sandboxes
                        </div>
                      </div>
                      <button
                        onClick={async () => {
                          const rep = await api.detectEnvs();
                          setEnvDiscovery(rep);
                          notify(
                            `Detected ${rep.runtimes.filter((r) => r.available).length} runtimes and ${rep.discovered_sandboxes.length} sandbox(es)`,
                            "env",
                            "ok"
                          );
                        }}
                        className="px-3 py-1.5 rounded-lg bg-zinc-100 hover:bg-white text-zinc-950 text-xs font-semibold cursor-pointer"
                      >
                        Auto-Detect Environments
                      </button>
                    </div>

                    <div className="flex flex-wrap gap-2">
                      <input
                        value={sbId}
                        onChange={(e) => setSbId(e.target.value)}
                        placeholder="ID (e.g. api-docker)"
                        className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs w-32"
                      />
                      <input
                        value={sbName}
                        onChange={(e) => setSbName(e.target.value)}
                        placeholder="Name"
                        className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs flex-1 min-w-28"
                      />
                      <select
                        value={sbKind}
                        onChange={(e) => setSbKind(e.target.value as EnvKind)}
                        className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs"
                      >
                        <option value="local">Local</option>
                        <option value="docker">Docker</option>
                        <option value="wsl">WSL</option>
                        <option value="worktree">Git Worktree</option>
                        <option value="devcontainer">DevContainer</option>
                        <option value="custom">Custom</option>
                      </select>
                      <input
                        value={sbTarget}
                        onChange={(e) => setSbTarget(e.target.value)}
                        placeholder="Image / Distro / Runtime"
                        className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs flex-1 min-w-32"
                      />
                      <input
                        value={sbPath}
                        onChange={(e) => setSbPath(e.target.value)}
                        placeholder="Path (opt)"
                        className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs flex-1 min-w-32"
                      />
                      <button
                        onClick={async () => {
                          if (!sbId.trim() || !sbName.trim()) return;
                          await api.saveSandbox({
                            id: sbId.trim(),
                            name: sbName.trim(),
                            kind: sbKind,
                            target: sbTarget.trim() || null,
                            path: sbPath.trim() || null,
                            notes: null,
                          });
                          setSbId("");
                          setSbName("");
                          setSbTarget("");
                          setSbPath("");
                          notify(`Saved sandbox '${sbId}'`, "env", "ok");
                          refresh();
                        }}
                        className="px-3 py-1.5 rounded-lg bg-[#1c1c21] border border-[#2a2a32] text-xs cursor-pointer"
                      >
                        + Add Sandbox
                      </button>
                    </div>
                  </div>

                  {envDiscovery && (
                    <div className="t3-card rounded-xl p-4 space-y-3">
                      <div className="flex items-center justify-between">
                        <div className="text-xs font-semibold text-zinc-300">
                          Detected Runtimes & Language Toolchains
                        </div>
                        <div className="text-[11px] font-mono text-zinc-500">
                          {envDiscovery.runtimes.filter((r) => r.available).length} / {envDiscovery.runtimes.length} available
                        </div>
                      </div>
                      <div className="flex flex-wrap gap-2">
                        {[...envDiscovery.runtimes]
                          .sort((a, b) => Number(b.available) - Number(a.available))
                          .map((r) => (
                          <span
                            key={r.name}
                            className={`text-xs px-2.5 py-1 rounded-md border font-mono ${
                              r.available
                                ? "border-emerald-500/30 bg-emerald-500/10 text-emerald-300"
                                : "border-[#27272d] text-zinc-500"
                            }`}
                          >
                            {r.name}: {r.available ? r.version || "ready" : "missing"}
                          </span>
                        ))}
                      </div>
                      {envDiscovery.discovered_sandboxes.length > 0 && (
                        <div className="space-y-1.5 pt-2 border-t border-[#222227]">
                          <div className="text-xs font-semibold text-zinc-300">
                            Discovered Containers & WSL Distros
                          </div>
                          {envDiscovery.discovered_sandboxes.map((d) => (
                            <div
                              key={d.id}
                              className="flex items-center justify-between px-3 py-2 rounded-lg bg-[#0b0b0d] border border-[#222227] text-xs"
                            >
                              <div>
                                <span className="font-semibold text-zinc-200">{d.name}</span>{" "}
                                <span className="font-mono text-zinc-500">
                                  ({d.kind}) {d.target}
                                </span>
                              </div>
                              <button
                                onClick={async () => {
                                  await api.saveSandbox({
                                    id: d.id,
                                    name: d.name,
                                    kind: d.kind,
                                    path: d.path ?? null,
                                    target: d.target ?? null,
                                    notes: d.notes ?? null,
                                  });
                                  notify(`Added '${d.name}' to SpecBox`, "env", "ok");
                                  refresh();
                                }}
                                className="px-2.5 py-1 rounded bg-[#1c1c21] border border-[#2a2a32] text-[11px] cursor-pointer"
                              >
                                Import
                              </button>
                            </div>
                          ))}
                        </div>
                      )}
                    </div>
                  )}

                  <div className="space-y-2">
                    <div className="flex items-center gap-2">
                      <input
                        value={sbExecCmd}
                        onChange={(e) => setSbExecCmd(e.target.value)}
                        placeholder="Command for sandbox Exec (e.g. uname -a)"
                        className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs font-mono flex-1"
                      />
                    </div>
                    {sandboxes.map((s) => {
                      const out = sbActionOut[s.id];
                      return (
                        <div key={s.id} className="p-4 rounded-xl t3-card space-y-2.5">
                          <div className="flex flex-wrap items-center justify-between gap-2">
                            <div>
                              <div className="text-sm font-semibold flex items-center gap-2">
                                {s.name}
                                <span className="text-[10px] px-2 py-0.5 rounded bg-white/5 border border-[#27272d] font-mono text-zinc-300">
                                  {s.kind}
                                </span>
                              </div>
                              <div className="text-xs font-mono text-zinc-500 mt-0.5">
                                {s.target || "-"} {s.path ? `· ${s.path}` : ""} {s.notes ? `· ${s.notes}` : ""}
                              </div>
                            </div>
                            <div className="flex items-center gap-1.5">
                              {(["status", "start", "stop", "exec"] as const).map((act) => (
                                <button
                                  key={act}
                                  onClick={async () => {
                                    const res = await api.sandboxAction(
                                      s.id,
                                      act,
                                      act === "exec" ? sbExecCmd : null
                                    );
                                    setSbActionOut((prev) => ({ ...prev, [s.id]: res }));
                                    notify(`${s.name} ${act}: ${res.ok ? "OK" : "failed"}`, "sandbox", res.ok ? "ok" : "warn");
                                  }}
                                  className="px-2 py-1 rounded bg-[#1c1c21] hover:bg-[#25252c] border border-[#2a2a32] text-[11px] font-mono text-zinc-200 cursor-pointer"
                                >
                                  {act}
                                </button>
                              ))}
                              <button
                                onClick={async () => {
                                  await api.deleteSandbox(s.id);
                                  refresh();
                                }}
                                className="p-1.5 text-rose-400 hover:bg-rose-500/15 rounded-lg cursor-pointer"
                              >
                                <Trash2 className="w-3.5 h-3.5" />
                              </button>
                            </div>
                          </div>
                          {out && (
                            <pre className={`p-2.5 rounded-lg bg-[#0b0b0d] border text-[11px] font-mono overflow-x-auto max-h-36 ${out.ok ? "border-emerald-500/30 text-emerald-300" : "border-rose-500/30 text-rose-300"}`}>
                              $ {out.action}{"\n"}{out.output}
                            </pre>
                          )}
                        </div>
                      );
                    })}
                  </div>

                  <div className="t3-card rounded-xl p-4 space-y-3">
                    <div className="flex flex-wrap items-center justify-between gap-2">
                      <div>
                        <div className="text-xs font-semibold text-zinc-200">
                          Profile A/B Comparator
                        </div>
                        <div className="text-[11px] text-zinc-400">
                          Compare token budget, MCPs, skills, and rules between two profiles side-by-side
                        </div>
                      </div>
                      <div className="flex items-center gap-2">
                        <select
                          value={cmpA}
                          onChange={(e) => setCmpA(e.target.value)}
                          className="px-2.5 py-1 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs"
                        >
                          {profiles.map((p) => (
                            <option key={p.name} value={p.name}>{p.name}</option>
                          ))}
                        </select>
                        <span className="text-xs text-zinc-500">vs</span>
                        <select
                          value={cmpB}
                          onChange={(e) => setCmpB(e.target.value)}
                          className="px-2.5 py-1 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs"
                        >
                          {profiles.map((p) => (
                            <option key={p.name} value={p.name}>{p.name}</option>
                          ))}
                        </select>
                        <button
                          onClick={async () => {
                            const res = await api.compareProfiles(cmpA, cmpB);
                            setCmpResult(res);
                          }}
                          className="px-3 py-1 rounded-lg bg-zinc-100 hover:bg-white text-zinc-950 text-xs font-semibold cursor-pointer"
                        >
                          Compare
                        </button>
                        <button
                          onClick={async () => {
                            const json = await api.exportStarterPack(cmpA);
                            await navigator.clipboard?.writeText(json);
                            notify(`Copied Starter Pack JSON for '${cmpA}'`, "pack", "ok");
                          }}
                          className="px-2.5 py-1 rounded-lg bg-[#1c1c21] hover:bg-[#25252c] border border-[#2a2a32] text-xs cursor-pointer"
                        >
                          Copy Starter Pack
                        </button>
                      </div>
                    </div>
                    {cmpResult && (
                      <div className="grid grid-cols-1 md:grid-cols-3 gap-2 text-xs">
                        <div className="p-2.5 rounded-lg bg-[#0b0b0d] border border-[#222227]">
                          <div className="text-zinc-400">{cmpResult.profile_a}</div>
                          <div className="font-mono font-semibold text-zinc-100">~{cmpResult.tokens_a} tokens</div>
                          <div className="text-[11px] text-zinc-500 mt-1">
                            Only here MCPs: {cmpResult.mcps_only_in_a.join(", ") || "none"}
                          </div>
                        </div>
                        <div className="p-2.5 rounded-lg bg-[#0b0b0d] border border-[#222227]">
                          <div className="text-zinc-400">{cmpResult.profile_b}</div>
                          <div className="font-mono font-semibold text-zinc-100">~{cmpResult.tokens_b} tokens</div>
                          <div className="text-[11px] text-zinc-500 mt-1">
                            Only here MCPs: {cmpResult.mcps_only_in_b.join(", ") || "none"}
                          </div>
                        </div>
                        <div className="p-2.5 rounded-lg bg-[#0b0b0d] border border-[#222227]">
                          <div className="text-zinc-400">Token Delta (B − A)</div>
                          <div className={`font-mono font-semibold ${cmpResult.token_delta <= 0 ? "text-emerald-400" : "text-amber-300"}`}>
                            {cmpResult.token_delta >= 0 ? `+${cmpResult.token_delta}` : cmpResult.token_delta} tokens
                          </div>
                          <div className="text-[11px] text-zinc-500 mt-1">
                            Rules Δ: +{cmpResult.rules_only_in_b.length} / -{cmpResult.rules_only_in_a.length}
                          </div>
                        </div>
                      </div>
                    )}
                  </div>
                </div>
              )}

              {tab === "sdks" && (
                <div className="max-w-4xl mx-auto space-y-4">
                  <div className="p-4 rounded-xl t3-card space-y-3">
                    <div className="flex items-center justify-between">
                      <div>
                        <div className="text-sm font-semibold text-zinc-100">AI & MCP SDKs</div>
                        <div className="text-xs text-zinc-400">
                          Track SDKs used across your projects and expose them to AI agents
                        </div>
                      </div>
                      <button
                        onClick={async () => {
                          const found = await api.detectSdks(activeWorkspace);
                          for (const s of found) {
                            await api.saveSdk({
                              id: s.id,
                              name: s.name,
                              language: s.language,
                              package: s.package,
                              envKey: s.env_key ?? null,
                              notes: s.notes ?? null,
                            });
                          }
                          notify(`Detected and saved ${found.length} SDK(s)`, "sdk", "ok");
                          refresh();
                        }}
                        className="px-3 py-1.5 rounded-lg bg-zinc-100 hover:bg-white text-zinc-950 text-xs font-semibold cursor-pointer"
                      >
                        Detect Workspace SDKs
                      </button>
                    </div>

                    <div className="flex flex-wrap gap-1.5">
                      {SDK_CATALOG.map((preset) => {
                        const exists = sdks.some((s) => s.id === preset.id);
                        return (
                          <button
                            key={preset.id}
                            disabled={exists}
                            onClick={async () => {
                              await api.saveSdk({
                                id: preset.id,
                                name: preset.name,
                                language: preset.language,
                                package: preset.package,
                                envKey: preset.envKey ?? null,
                                notes: null,
                              });
                              notify(`Added SDK '${preset.name}'`, "sdk", "ok");
                              refresh();
                            }}
                            className={`px-2 py-0.5 rounded text-[11px] border font-mono ${
                              exists
                                ? "bg-emerald-500/10 border-emerald-500/30 text-emerald-400"
                                : "bg-[#0b0b0d] border-[#25252b] text-zinc-300 cursor-pointer"
                            }`}
                          >
                            {exists ? `✓ ${preset.package}` : `+ ${preset.package}`}
                          </button>
                        );
                      })}
                    </div>

                    <div className="flex flex-wrap gap-2 pt-1">
                      <input
                        value={sdkId}
                        onChange={(e) => setSdkId(e.target.value)}
                        placeholder="ID"
                        className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs w-24"
                      />
                      <input
                        value={sdkName}
                        onChange={(e) => setSdkName(e.target.value)}
                        placeholder="Name"
                        className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs flex-1 min-w-28"
                      />
                      <input
                        value={sdkPkg}
                        onChange={(e) => setSdkPkg(e.target.value)}
                        placeholder="Package (e.g. openai)"
                        className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs flex-1 min-w-32"
                      />
                      <select
                        value={sdkLang}
                        onChange={(e) => setSdkLang(e.target.value as SdkLanguage)}
                        className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs"
                      >
                        {LANGUAGE_OPTIONS.map((lang) => (
                          <option key={lang.id} value={lang.id}>
                            {lang.label}
                          </option>
                        ))}
                      </select>
                      <input
                        value={sdkEnvKey}
                        onChange={(e) => setSdkEnvKey(e.target.value)}
                        placeholder="Env key (opt)"
                        className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs w-32"
                      />
                      <button
                        onClick={async () => {
                          if (!sdkId.trim() || !sdkName.trim() || !sdkPkg.trim()) return;
                          await api.saveSdk({
                            id: sdkId.trim(),
                            name: sdkName.trim(),
                            language: sdkLang,
                            package: sdkPkg.trim(),
                            envKey: sdkEnvKey.trim() || null,
                            notes: null,
                          });
                          setSdkId("");
                          setSdkName("");
                          setSdkPkg("");
                          setSdkEnvKey("");
                          refresh();
                        }}
                        className="px-3 py-1.5 rounded-lg bg-[#1c1c21] border border-[#2a2a32] text-xs cursor-pointer"
                      >
                        + Add SDK
                      </button>
                    </div>
                  </div>

                  <div className="space-y-2">
                    {sdks.map((s) => (
                      <div key={s.id} className="p-4 rounded-xl t3-card flex items-center justify-between">
                        <div>
                          <div className="text-sm font-semibold flex items-center gap-2">
                            {s.name}
                            <span className="text-[10px] px-2 py-0.5 rounded bg-white/5 border border-[#27272d] font-mono text-zinc-300">
                              {s.language}
                            </span>
                          </div>
                          <div className="text-xs font-mono text-zinc-500 mt-0.5">
                            {s.package} {s.env_key ? `· env: ${s.env_key}` : ""} {s.notes ? `· ${s.notes}` : ""}
                          </div>
                        </div>
                        <button
                          onClick={async () => {
                            await api.deleteSdk(s.id);
                            refresh();
                          }}
                          className="p-1.5 text-rose-400 hover:bg-rose-500/15 rounded-lg cursor-pointer"
                        >
                          <Trash2 className="w-3.5 h-3.5" />
                        </button>
                      </div>
                    ))}
                  </div>
                </div>
              )}

              {tab === "mcps" && (
                <div className="max-w-4xl mx-auto space-y-4">
                  <div className="flex items-center justify-between">
                    <div className="flex gap-1 p-1 rounded-lg bg-[#131316] border border-[#222227]">
                      <button
                        onClick={() => setMcpView("list")}
                        className={`px-3 py-1 rounded-md text-xs font-medium cursor-pointer ${
                          mcpView === "list" ? "bg-[#222228] text-zinc-100" : "text-zinc-400"
                        }`}
                      >
                        Servers & Tools
                      </button>
                      <button
                        onClick={() => setMcpView("matrix")}
                        className={`px-3 py-1 rounded-md text-xs font-medium flex items-center gap-1.5 cursor-pointer ${
                          mcpView === "matrix" ? "bg-[#222228] text-zinc-100" : "text-zinc-400"
                        }`}
                      >
                        <Layers className="w-3.5 h-3.5" /> Agent Matrix
                      </button>
                    </div>
                    {Object.keys(mcps).length > 0 && (
                      <div className="flex items-center gap-1.5">
                        <button
                          onClick={async () => {
                            await Promise.all(Object.keys(mcps).map((k) => api.setMcpEnabled(k, true)));
                            notify("Enabled all MCP servers", "mcp", "ok");
                            refresh();
                          }}
                          className="px-2.5 py-1 rounded-md bg-[#1c1c21] border border-[#2a2a32] text-xs text-zinc-300 cursor-pointer"
                        >
                          Enable All
                        </button>
                        <button
                          onClick={async () => {
                            await Promise.all(Object.keys(mcps).map((k) => api.setMcpEnabled(k, false)));
                            notify("Disabled all MCP servers", "mcp", "info");
                            refresh();
                          }}
                          className="px-2.5 py-1 rounded-md bg-[#1c1c21] border border-[#2a2a32] text-xs text-zinc-400 cursor-pointer"
                        >
                          Disable All
                        </button>
                      </div>
                    )}
                  </div>

                  <div className="p-3.5 rounded-xl t3-card flex flex-wrap gap-2">
                    <input
                      value={mcpName}
                      onChange={(e) => setMcpName(e.target.value)}
                      placeholder="Name (e.g. github)"
                      className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs flex-1 min-w-32"
                    />
                    <input
                      value={mcpCmd}
                      onChange={(e) => setMcpCmd(e.target.value)}
                      placeholder="Command (e.g. npx)"
                      className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs flex-1 min-w-32"
                    />
                    <input
                      value={mcpArgs}
                      onChange={(e) => setMcpArgs(e.target.value)}
                      placeholder="Args (space-separated)"
                      className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs flex-1 min-w-40"
                    />
                    <input
                      value={mcpUrl}
                      onChange={(e) => setMcpUrl(e.target.value)}
                      placeholder="Or Remote URL"
                      className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs flex-1 min-w-40"
                    />
                    <button
                      onClick={async () => {
                        if (!mcpName.trim()) return notify("Name required", "mcp", "warn");
                        await api.upsertMcp({
                          name: mcpName.trim(),
                          command: mcpCmd.trim() || null,
                          args: mcpArgs.trim() ? mcpArgs.trim().split(/\s+/) : [],
                          url: mcpUrl.trim() || null,
                          description: null,
                        });
                        setMcpName("");
                        setMcpCmd("");
                        setMcpArgs("");
                        setMcpUrl("");
                        notify(`Saved MCP '${mcpName}'`, "mcp", "ok");
                        refresh();
                      }}
                      className="px-3.5 py-1.5 rounded-lg bg-zinc-100 hover:bg-white text-zinc-950 text-xs font-semibold flex items-center gap-1 cursor-pointer"
                    >
                      <Plus className="w-3.5 h-3.5" /> Add
                    </button>
                  </div>

                  {mcpView === "list" ? (
                    <div className="space-y-3">
                      <div className="p-3 rounded-xl t3-card flex flex-wrap items-center gap-2">
                        <span className="text-[11px] text-zinc-500 mr-1">Presets:</span>
                        {MCP_CATALOG.map((preset) => {
                          const installed = Boolean(mcps[preset.name]);
                          return (
                            <button
                              key={preset.name}
                              disabled={installed}
                              onClick={async () => {
                                await api.upsertMcp({
                                  name: preset.name,
                                  command: preset.command,
                                  args: preset.args,
                                  env: preset.env ?? {},
                                  url: null,
                                  headers: {},
                                  description: preset.description,
                                });
                                notify(`Installed MCP preset '${preset.name}'`, "catalog", "ok");
                                refresh();
                              }}
                              className={`px-2 py-0.5 rounded-md text-xs border font-mono ${
                                installed
                                  ? "bg-emerald-500/10 border-emerald-500/30 text-emerald-400"
                                  : "bg-[#0b0b0d] border-[#25252b] hover:border-zinc-500 text-zinc-300 cursor-pointer"
                              }`}
                            >
                              {installed ? `✓ ${preset.name}` : `+ ${preset.name}`}
                            </button>
                          );
                        })}
                      </div>

                      {Object.entries(mcps).map(([name, srv]) => {
                        const probe = probes[name];
                        const isProbing = probingName === name;
                        return (
                          <div key={name} className="p-4 rounded-xl t3-card space-y-2">
                            <div className="flex items-center justify-between gap-4">
                              <div className="min-w-0">
                                <div className="text-sm font-semibold flex items-center gap-2">
                                  {name}
                                  <span
                                    className={`text-[10px] px-2 py-0.5 rounded-full border ${
                                      srv.enabled
                                        ? "text-emerald-400 border-emerald-500/30 bg-emerald-500/10"
                                        : "text-zinc-500 border-[#27272d]"
                                    }`}
                                  >
                                    {srv.enabled ? "enabled" : "disabled"}
                                  </span>
                                </div>
                                <div className="text-xs font-mono text-zinc-500 truncate mt-0.5">
                                  {srv.url || [srv.command, ...srv.args].join(" ")}
                                </div>
                              </div>
                              <div className="flex items-center gap-1.5 shrink-0">
                                <button
                                  onClick={() => setEditingMcp(name)}
                                  className="px-2.5 py-1 rounded-md bg-[#1c1c21] hover:bg-[#25252c] border border-[#2a2a32] text-xs flex items-center gap-1 cursor-pointer"
                                >
                                  <Pencil className="w-3 h-3" /> Edit
                                </button>
                                <button
                                  disabled={isProbing}
                                  onClick={async () => {
                                    setProbingName(name);
                                    try {
                                      const res = await api.checkMcp(name);
                                      setProbes((p) => ({ ...p, [name]: res }));
                                      notify(
                                        `${res.ok ? "✓" : "✗"} ${res.name} (${res.latency_ms}ms): ${res.detail}`,
                                        "probe",
                                        res.ok ? "ok" : "warn"
                                      );
                                    } finally {
                                      setProbingName(null);
                                    }
                                  }}
                                  className="px-2.5 py-1 rounded-md bg-[#1c1c21] hover:bg-[#25252c] border border-[#2a2a32] text-xs flex items-center gap-1 cursor-pointer disabled:opacity-50"
                                >
                                  <Play className="w-3 h-3" />
                                  {isProbing ? "..." : "Probe"}
                                </button>
                                <button
                                  onClick={async () => {
                                    await api.setMcpEnabled(name, !srv.enabled);
                                    refresh();
                                  }}
                                  className="px-2.5 py-1 rounded-md bg-[#1c1c21] hover:bg-[#25252c] border border-[#2a2a32] text-xs cursor-pointer"
                                >
                                  {srv.enabled ? "Disable" : "Enable"}
                                </button>
                                <button
                                  onClick={async () => {
                                    await api.removeMcp(name);
                                    refresh();
                                  }}
                                  className="p-1.5 rounded-md hover:bg-rose-500/15 text-rose-400 cursor-pointer"
                                >
                                  <Trash2 className="w-3.5 h-3.5" />
                                </button>
                              </div>
                            </div>

                            {probe && (
                              <div className="pt-2 border-t border-[#222227] text-xs">
                                <div className={probe.ok ? "text-emerald-400" : "text-rose-400"}>
                                  {probe.detail} ({probe.latency_ms}ms)
                                </div>
                                {probe.tools.length > 0 && (
                                  <div className="flex flex-wrap gap-1.5 mt-2">
                                    {probe.tools.map((t) => (
                                      <span
                                        key={t.name}
                                        title={t.description || ""}
                                        className="inline-flex items-center gap-1 px-2 py-0.5 rounded bg-[#0b0b0d] border border-[#25252b] text-[11px] font-mono text-zinc-300"
                                      >
                                        <Wrench className="w-2.5 h-2.5 text-zinc-500" /> {t.name}
                                      </span>
                                    ))}
                                  </div>
                                )}
                              </div>
                            )}
                          </div>
                        );
                      })}
                    </div>
                  ) : (
                    <div className="overflow-x-auto rounded-xl t3-card">
                      <table className="w-full text-xs">
                        <thead>
                          <tr className="border-b border-[#222227] text-zinc-400">
                            <th className="text-left p-3 font-medium">MCP Server</th>
                            {agents
                              .filter((a) => !a.is_custom)
                              .map((a) => (
                                <th key={a.id} className="p-3 font-medium text-center">
                                  {a.display_name}
                                </th>
                              ))}
                          </tr>
                        </thead>
                        <tbody className="divide-y divide-[#1d1d22]">
                          {Object.entries(mcps).map(([name, srv]) => (
                            <tr key={name} className="hover:bg-white/[0.02]">
                              <td className="p-3 font-semibold">{name}</td>
                              {agents
                                .filter((a) => !a.is_custom)
                                .map((a) => {
                                  const active = !srv.targets || srv.targets.includes(a.id as TargetId);
                                  return (
                                    <td key={a.id} className="p-3 text-center">
                                      <input
                                        type="checkbox"
                                        checked={active}
                                        onChange={() => toggleMcpTarget(name, a.id as TargetId)}
                                        className="accent-zinc-200 cursor-pointer"
                                      />
                                    </td>
                                  );
                                })}
                            </tr>
                          ))}
                        </tbody>
                      </table>
                    </div>
                  )}
                </div>
              )}

              {tab === "skills" && (() => {
                const sq = skillSearch.trim().toLowerCase();
                const filteredSkills = skills.filter((s) => {
                  if (skillFilter === "enabled" && !s.enabled) return false;
                  if (skillFilter === "disabled" && s.enabled) return false;
                  if (!sq) return true;
                  return (
                    s.name.toLowerCase().includes(sq) ||
                    (s.description || "").toLowerCase().includes(sq)
                  );
                });
                const enabledCount = skills.filter((s) => s.enabled).length;
                const activeSkillObj = skills.find((s) => s.name === selectedSkill);

                return (
                  <div className="space-y-4 h-full flex flex-col">
                    {/* Unified Slim Toolbar */}
                    <div className="flex flex-wrap items-center justify-between gap-2.5">
                      <div className="flex items-center gap-1 p-1 rounded-lg bg-[#131316] border border-[#222227]">
                        {(
                          [
                            ["editor", "Skills"],
                            ["matrix", "Agent Matrix"],
                            ["install", "Add / Install"],
                            ["settings", "Folder & Sync"],
                          ] as const
                        ).map(([id, label]) => (
                          <button
                            key={id}
                            onClick={() => setSkillView(id)}
                            className={`px-3 py-1 rounded-md text-xs font-medium cursor-pointer transition-colors ${
                              skillView === id
                                ? "bg-[#222228] text-zinc-100"
                                : "text-zinc-400 hover:text-zinc-200"
                            }`}
                          >
                            {label}
                          </button>
                        ))}
                      </div>

                      <div className="flex items-center gap-2">
                        <span className="text-[11px] font-mono text-zinc-400 px-2.5 py-1 rounded-md bg-[#131316] border border-[#222227]">
                          {enabledCount} / {skills.length} enabled
                        </span>
                        {skillsSettings && (
                          <button
                            onClick={() => api.openPathInOs(skillsSettings.skills_dir)}
                            className="px-2.5 py-1 rounded-md bg-[#131316] hover:bg-[#1c1c21] border border-[#222227] text-xs text-zinc-300 flex items-center gap-1.5 cursor-pointer"
                            title={skillsSettings.skills_dir}
                          >
                            <ExternalLink className="w-3.5 h-3.5" /> Open Folder
                          </button>
                        )}
                        <button
                          onClick={() => setSkillView("install")}
                          className="px-3 py-1 rounded-md bg-zinc-100 hover:bg-white text-zinc-950 text-xs font-semibold flex items-center gap-1 cursor-pointer"
                        >
                          <Plus className="w-3.5 h-3.5" /> Add Skill
                        </button>
                      </div>
                    </div>

                    {/* MATRIX VIEW */}
                    {skillView === "matrix" && (
                      <div className="overflow-x-auto rounded-xl t3-card">
                        {skills.length === 0 ? (
                          <div className="p-10 text-center text-xs text-zinc-500">
                            No skills yet. Click <strong>Add Skill</strong> to create or install one.
                          </div>
                        ) : (
                          <table className="w-full text-xs">
                            <thead>
                              <tr className="border-b border-[#222227] text-zinc-400">
                                <th className="text-left p-3 font-medium">Skill</th>
                                {agents.filter((a) => !a.is_custom).map((a) => (
                                  <th key={a.id} className="p-3 font-medium text-center whitespace-nowrap">
                                    {a.display_name}
                                  </th>
                                ))}
                              </tr>
                            </thead>
                            <tbody className="divide-y divide-[#1d1d22]">
                              {skills.map((s) => (
                                <tr key={s.name} className="hover:bg-white/[0.02]">
                                  <td className="p-3">
                                    <div className="font-semibold text-zinc-100">{s.name}</div>
                                    {s.description && (
                                      <div className="text-[11px] text-zinc-500 truncate max-w-xs">
                                        {s.description}
                                      </div>
                                    )}
                                  </td>
                                  {agents.filter((a) => !a.is_custom).map((a) => {
                                    const list = skillTargets[s.name];
                                    const active = !list || list.includes(a.id as TargetId);
                                    return (
                                      <td key={a.id} className="p-3 text-center">
                                        <input
                                          type="checkbox"
                                          checked={active}
                                          onChange={() => toggleSkillTarget(s.name, a.id as TargetId)}
                                          className="accent-zinc-200 cursor-pointer"
                                        />
                                      </td>
                                    );
                                  })}
                                </tr>
                              ))}
                            </tbody>
                          </table>
                        )}
                      </div>
                    )}

                    {/* ADD / INSTALL VIEW */}
                    {skillView === "install" && (
                      <div className="max-w-4xl space-y-4">
                        <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
                          <div className="p-4 rounded-xl t3-card space-y-3">
                            <div>
                              <div className="text-sm font-semibold text-zinc-100">Create Blank Skill</div>
                              <div className="text-xs text-zinc-400">
                                Creates a new <code className="font-mono">SKILL.md</code> in your central folder
                              </div>
                            </div>
                            <input
                              value={newSkillName}
                              onChange={(e) => setNewSkillName(e.target.value)}
                              placeholder="Skill name (e.g. api-reviewer)"
                              className="w-full px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs"
                            />
                            <input
                              value={newSkillDesc}
                              onChange={(e) => setNewSkillDesc(e.target.value)}
                              placeholder="Short description (optional)"
                              className="w-full px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs"
                            />
                            <button
                              disabled={!newSkillName.trim()}
                              onClick={async () => {
                                try {
                                  const name = newSkillName.trim();
                                  await api.createSkill(name, newSkillDesc.trim() || null);
                                  setSelectedSkill(name);
                                  setNewSkillName("");
                                  setNewSkillDesc("");
                                  setSkillView("editor");
                                  notify(`Created skill '${name}'`, "skill", "ok");
                                  refresh();
                                } catch (e) {
                                  notify(String(e), "skill", "error");
                                }
                              }}
                              className="px-3.5 py-1.5 rounded-lg bg-zinc-100 hover:bg-white disabled:opacity-40 text-zinc-950 text-xs font-semibold cursor-pointer"
                            >
                              Create Skill
                            </button>
                          </div>

                          <div className="p-4 rounded-xl t3-card space-y-3">
                            <div>
                              <div className="text-sm font-semibold text-zinc-100">Install via npx or Git</div>
                              <div className="text-xs text-zinc-400">
                                Download skills from npm, <code className="font-mono">owner/repo</code>, or any Git URL
                              </div>
                            </div>
                            <div className="flex gap-2">
                              <input
                                value={npxSkillPkg}
                                onChange={(e) => setNpxSkillPkg(e.target.value)}
                                placeholder="npx package or owner/repo"
                                className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs font-mono flex-1"
                              />
                              <button
                                disabled={npxInstalling || !npxSkillPkg.trim()}
                                onClick={async () => {
                                  setNpxInstalling(true);
                                  try {
                                    const installed = await api.installSkillNpx(npxSkillPkg.trim(), null);
                                    setNpxSkillPkg("");
                                    setSelectedSkill(installed);
                                    setSkillView("editor");
                                    notify(`Installed '${installed}' via npx`, "skill", "ok");
                                    refresh();
                                  } catch (e) {
                                    notify(`npx install failed: ${String(e)}`, "skill", "error");
                                  } finally {
                                    setNpxInstalling(false);
                                  }
                                }}
                                className="px-3 py-1.5 rounded-lg bg-zinc-100 hover:bg-white disabled:opacity-40 text-zinc-950 text-xs font-semibold shrink-0 cursor-pointer"
                              >
                                {npxInstalling ? "..." : "npx Install"}
                              </button>
                            </div>
                            <div className="flex gap-2">
                              <input
                                value={gitSkillUrl}
                                onChange={(e) => setGitSkillUrl(e.target.value)}
                                placeholder="https://github.com/org/repo.git"
                                className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs flex-1"
                              />
                              <input
                                value={gitSkillPath}
                                onChange={(e) => setGitSkillPath(e.target.value)}
                                placeholder="Subpath"
                                className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs w-20"
                              />
                              <button
                                disabled={!gitSkillUrl.trim()}
                                onClick={async () => {
                                  try {
                                    const installed = await api.installSkillGit(
                                      gitSkillUrl.trim(),
                                      gitSkillPath.trim() || null,
                                      null
                                    );
                                    setGitSkillUrl("");
                                    setGitSkillPath("");
                                    setSelectedSkill(installed);
                                    setSkillView("editor");
                                    notify(`Installed '${installed}' from Git`, "skill", "ok");
                                    refresh();
                                  } catch (e) {
                                    notify(String(e), "skill", "error");
                                  }
                                }}
                                className="px-3 py-1.5 rounded-lg bg-[#1c1c21] hover:bg-[#25252c] disabled:opacity-40 border border-[#2a2a32] text-xs shrink-0 cursor-pointer"
                              >
                                Git Clone
                              </button>
                            </div>
                          </div>
                        </div>

                        <div className="p-4 rounded-xl t3-card space-y-3">
                          <div className="text-sm font-semibold text-zinc-100">Curated Skill Templates</div>
                          <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-2.5">
                            {SKILL_CATALOG.map((preset) => {
                              const exists = skills.some((s) => s.name === preset.name);
                              return (
                                <div
                                  key={preset.name}
                                  className="p-3 rounded-lg bg-[#0b0b0d] border border-[#222227] flex flex-col justify-between gap-2.5"
                                >
                                  <div>
                                    <div className="text-xs font-semibold font-mono text-zinc-100">
                                      {preset.name}
                                    </div>
                                    <div className="text-[11px] text-zinc-500 mt-0.5 line-clamp-2">
                                      {preset.description}
                                    </div>
                                  </div>
                                  <button
                                    disabled={exists}
                                    onClick={async () => {
                                      await api.createSkill(preset.name, preset.description);
                                      await api.writeSkillContent(preset.name, preset.content);
                                      setSelectedSkill(preset.name);
                                      notify(`Added skill '${preset.name}'`, "catalog", "ok");
                                      refresh();
                                    }}
                                    className={`w-full py-1 rounded-md text-xs font-medium ${
                                      exists
                                        ? "bg-emerald-500/10 text-emerald-400 border border-emerald-500/20"
                                        : "bg-[#1c1c21] hover:bg-[#26262e] text-zinc-200 border border-[#2a2a32] cursor-pointer"
                                    }`}
                                  >
                                    {exists ? "✓ Installed" : "+ Install"}
                                  </button>
                                </div>
                              );
                            })}
                          </div>
                        </div>
                      </div>
                    )}

                    {/* FOLDER & SYNC SETTINGS VIEW */}
                    {skillView === "settings" && (
                      <div className="max-w-2xl p-5 rounded-xl t3-card space-y-4">
                        <div>
                          <div className="text-sm font-semibold text-zinc-100">
                            Central Skills Folder & Sync Mode
                          </div>
                          <div className="text-xs text-zinc-400 mt-0.5">
                            Keep all your skills in one folder so every enabled AI coding agent reads from the same source.
                          </div>
                        </div>
                        {skillsSettings && (
                          <div className="px-3 py-2 rounded-lg bg-[#0b0b0d] border border-[#222227] flex items-center justify-between gap-2 text-xs">
                            <span className="font-mono text-zinc-300 truncate">{skillsSettings.skills_dir}</span>
                            <button
                              onClick={() => api.openPathInOs(skillsSettings.skills_dir)}
                              className="text-sky-300 hover:underline shrink-0 cursor-pointer"
                            >
                              Open
                            </button>
                          </div>
                        )}
                        <div className="space-y-3">
                          <div className="space-y-1">
                            <label className="text-[11px] text-zinc-400">Custom Central Folder Path (blank = default ~/.specbox/skills)</label>
                            <input
                              value={centralSkillsInput}
                              onChange={(e) => setCentralSkillsInput(e.target.value)}
                              placeholder="e.g. D:\AI-Skills"
                              className="w-full px-3 py-2 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs font-mono"
                            />
                          </div>
                          <div className="space-y-1">
                            <label className="text-[11px] text-zinc-400">Sync Strategy</label>
                            <select
                              value={syncModeInput}
                              onChange={(e) => setSyncModeInput(e.target.value as SkillSyncMode)}
                              className="w-full px-3 py-2 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs"
                            >
                              <option value="symlink-or-copy">Symlink (Single Source of Truth — Recommended)</option>
                              <option value="copy">Copy into each agent folder</option>
                            </select>
                          </div>
                          <div className="flex flex-wrap gap-2 pt-1">
                            <button
                              onClick={async () => {
                                await api.setSkillsSettings(centralSkillsInput.trim() || null, syncModeInput);
                                notify("Saved central skills folder settings", "skill", "ok");
                                refresh();
                              }}
                              className="px-4 py-1.5 rounded-lg bg-[#1c1c21] hover:bg-[#25252c] border border-[#2a2a32] text-xs font-medium cursor-pointer"
                            >
                              Save Settings
                            </button>
                            <button
                              disabled={!centralSkillsInput.trim()}
                              onClick={async () => {
                                try {
                                  const n = await api.migrateSkillsDir(centralSkillsInput.trim());
                                  notify(`Migrated ${n} skill(s) to central folder`, "skill", "ok");
                                  refresh();
                                } catch (e) {
                                  notify(String(e), "skill", "error");
                                }
                              }}
                              className="px-4 py-1.5 rounded-lg bg-zinc-100 hover:bg-white disabled:opacity-40 text-zinc-950 text-xs font-semibold cursor-pointer"
                            >
                              Move Existing Skills Here
                            </button>
                          </div>
                        </div>
                      </div>
                    )}

                    {/* EDITOR VIEW (Clean & Spacious!) */}
                    {skillView === "editor" && (
                      <div className="grid grid-cols-1 lg:grid-cols-12 gap-4 flex-1 min-h-0">
                        <div className="lg:col-span-4 flex flex-col gap-2.5 min-h-0">
                          <div className="p-2.5 rounded-xl t3-card space-y-2">
                            <div className="relative">
                              <Search className="w-3.5 h-3.5 text-zinc-500 absolute left-2.5 top-1/2 -translate-y-1/2" />
                              <input
                                value={skillSearch}
                                onChange={(e) => setSkillSearch(e.target.value)}
                                placeholder="Search skills..."
                                className="w-full pl-8 pr-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs"
                              />
                            </div>
                            <div className="flex gap-1">
                              {(["all", "enabled", "disabled"] as const).map((f) => (
                                <button
                                  key={f}
                                  onClick={() => setSkillFilter(f)}
                                  className={`px-2 py-0.5 rounded text-[11px] capitalize cursor-pointer ${
                                    skillFilter === f
                                      ? "bg-[#222228] text-zinc-100 font-medium"
                                      : "text-zinc-500 hover:text-zinc-300"
                                  }`}
                                >
                                  {f}
                                </button>
                              ))}
                            </div>
                          </div>

                          <div className="flex-1 overflow-y-auto space-y-1.5 pr-0.5">
                            {filteredSkills.length === 0 ? (
                              <div className="p-6 text-center rounded-xl t3-card space-y-2">
                                <div className="text-xs text-zinc-500">
                                  {skills.length === 0 ? "No skills installed yet." : "No matching skills."}
                                </div>
                                {skills.length === 0 && (
                                  <button
                                    onClick={() => setSkillView("install")}
                                    className="px-3 py-1 rounded-md bg-zinc-100 text-zinc-950 text-xs font-semibold cursor-pointer"
                                  >
                                    + Add First Skill
                                  </button>
                                )}
                              </div>
                            ) : (
                              filteredSkills.map((s) => (
                                <div
                                  key={s.name}
                                  onClick={() => setSelectedSkill(s.name)}
                                  className={`p-3 rounded-xl border cursor-pointer flex items-center justify-between gap-2 transition-colors ${
                                    selectedSkill === s.name
                                      ? "bg-[#1a1a20] border-[#383844]"
                                      : "t3-card hover:border-[#2e2e36]"
                                  }`}
                                >
                                  <div className="flex items-center gap-2.5 min-w-0">
                                    <span
                                      className={`w-2 h-2 rounded-full shrink-0 ${
                                        s.enabled ? "bg-emerald-400" : "bg-zinc-600"
                                      }`}
                                    />
                                    <div className="min-w-0">
                                      <div className="text-xs font-semibold text-zinc-100 truncate">
                                        {s.name}
                                      </div>
                                      <div className="text-[11px] text-zinc-500 truncate">
                                        {s.description || "SKILL.md"}
                                      </div>
                                    </div>
                                  </div>
                                  <div
                                    className="flex items-center gap-1 shrink-0"
                                    onClick={(e) => e.stopPropagation()}
                                  >
                                    <button
                                      onClick={async () => {
                                        await api.setSkillEnabled(s.name, !s.enabled);
                                        refresh();
                                      }}
                                      className={`px-2 py-0.5 rounded text-[10px] font-medium cursor-pointer border ${
                                        s.enabled
                                          ? "border-emerald-500/30 bg-emerald-500/10 text-emerald-300"
                                          : "border-[#2a2a32] bg-[#141418] text-zinc-400"
                                      }`}
                                    >
                                      {s.enabled ? "On" : "Off"}
                                    </button>
                                    <button
                                      onClick={async () => {
                                        await api.removeSkill(s.name);
                                        if (selectedSkill === s.name) setSelectedSkill(null);
                                        refresh();
                                      }}
                                      className="p-1 text-zinc-500 hover:text-rose-400 hover:bg-rose-500/15 rounded cursor-pointer"
                                      title="Delete skill"
                                    >
                                      <Trash2 className="w-3.5 h-3.5" />
                                    </button>
                                  </div>
                                </div>
                              ))
                            )}
                          </div>
                        </div>

                        <div className="lg:col-span-8 flex flex-col rounded-xl t3-card overflow-hidden min-h-[480px]">
                          {selectedSkill ? (
                            <>
                              <div className="px-4 py-2.5 border-b border-[#222227] flex flex-wrap items-center justify-between gap-2 bg-[#16161a]">
                                <div className="flex items-center gap-2 min-w-0">
                                  <span className="text-xs font-semibold font-mono text-zinc-200 truncate">
                                    {selectedSkill}/SKILL.md
                                  </span>
                                  {activeSkillObj && (
                                    <button
                                      onClick={() => api.openPathInOs(activeSkillObj.path)}
                                      className="p-1 text-zinc-500 hover:text-zinc-200 cursor-pointer"
                                      title="Open SKILL.md in OS editor"
                                    >
                                      <ExternalLink className="w-3.5 h-3.5" />
                                    </button>
                                  )}
                                </div>
                                <div className="flex items-center gap-2">
                                  <div className="flex rounded-md bg-[#0b0b0d] border border-[#25252b] p-0.5 text-[11px]">
                                    {(["edit", "split", "preview"] as const).map((m) => (
                                      <button
                                        key={m}
                                        onClick={() => setSkillMode(m)}
                                        className={`px-2 py-0.5 rounded capitalize cursor-pointer ${
                                          skillMode === m ? "bg-[#222228] text-zinc-100" : "text-zinc-400"
                                        }`}
                                      >
                                        {m}
                                      </button>
                                    ))}
                                  </div>
                                  <button
                                    onClick={async () => {
                                      await api.writeSkillContent(selectedSkill, skillContent);
                                      notify(`Saved ${selectedSkill}/SKILL.md`, "skill", "ok");
                                      refresh();
                                    }}
                                    className="px-3 py-1 rounded-md bg-zinc-100 hover:bg-white text-zinc-950 text-xs font-semibold cursor-pointer"
                                  >
                                    Save (⌘S)
                                  </button>
                                </div>
                              </div>
                              <div
                                className={`flex-1 grid ${
                                  skillMode === "split" ? "grid-cols-2 divide-x divide-[#222227]" : "grid-cols-1"
                                } overflow-hidden`}
                              >
                                {skillMode !== "preview" && (
                                  <textarea
                                    value={skillContent}
                                    onChange={(e) => setSkillContent(e.target.value)}
                                    className="w-full h-full p-4 bg-[#0b0b0d] text-xs font-mono text-zinc-200 focus:outline-none resize-none leading-relaxed"
                                  />
                                )}
                                {skillMode !== "edit" && <MarkdownPreview content={skillContent} />}
                              </div>
                            </>
                          ) : (
                            <div className="flex-1 flex flex-col items-center justify-center gap-2 text-xs text-zinc-500 p-8">
                              <Sparkles className="w-6 h-6 text-zinc-600" />
                              <div>Select a skill on the left to edit & preview its SKILL.md</div>
                            </div>
                          )}
                        </div>
                      </div>
                    )}
                  </div>
                );
              })()}

              {tab === "rules" && (
                <div className="space-y-3 h-full flex flex-col">
                  <div className="flex gap-1 p-1 rounded-lg bg-[#131316] border border-[#222227] w-fit">
                    <button
                      onClick={() => setRuleView("editor")}
                      className={`px-3 py-1 rounded-md text-xs font-medium cursor-pointer ${
                        ruleView === "editor" ? "bg-[#222228] text-zinc-100" : "text-zinc-400"
                      }`}
                    >
                      Editor
                    </button>
                    <button
                      onClick={() => setRuleView("matrix")}
                      className={`px-3 py-1 rounded-md text-xs font-medium flex items-center gap-1.5 cursor-pointer ${
                        ruleView === "matrix" ? "bg-[#222228] text-zinc-100" : "text-zinc-400"
                      }`}
                    >
                      <Layers className="w-3.5 h-3.5" /> Agent Matrix
                    </button>
                    <button
                      onClick={async () => {
                        const rep = await api.lintRulesAndSkills();
                        setLintReport(rep);
                        notify(
                          `Lint: ${rep.issues.length} issue(s), can save ~${rep.tokens_saved} tokens`,
                          "lint",
                          rep.issues.length === 0 ? "ok" : "warn"
                        );
                      }}
                      className="px-3 py-1 rounded-md text-xs font-medium text-zinc-300 hover:bg-[#222228] cursor-pointer"
                    >
                      Lint & Compact
                    </button>
                  </div>

                  {lintReport && (
                    <div className="p-3.5 rounded-xl t3-card space-y-2 text-xs">
                      <div className="flex items-center justify-between">
                        <span className="font-semibold text-zinc-200">
                          Rule & Skill Linter ({lintReport.issues.length} issue(s))
                        </span>
                        <span className="font-mono text-emerald-400">
                          {lintReport.original_tokens} → {lintReport.compacted_tokens} tokens (save ~{lintReport.tokens_saved})
                        </span>
                      </div>
                      {lintReport.issues.map((iss, i) => (
                        <div key={i} className="text-zinc-400 font-mono text-[11px]">
                          [{iss.severity}] {iss.kind} '{iss.name}': {iss.message}
                        </div>
                      ))}
                      {lintReport.compacted_rules_preview && (
                        <div className="pt-2 border-t border-[#222227] flex items-center justify-between">
                          <span className="text-[11px] text-zinc-500">
                            Compacted rules preview ready ({lintReport.compacted_tokens} tokens)
                          </span>
                          <button
                            onClick={() => {
                              navigator.clipboard?.writeText(lintReport.compacted_rules_preview);
                              notify("Copied compacted rules preview", "lint", "ok");
                            }}
                            className="px-2.5 py-1 rounded bg-[#1c1c21] border border-[#2a2a32] text-[11px] text-zinc-200 cursor-pointer"
                          >
                            Copy Compacted
                          </button>
                        </div>
                      )}
                    </div>
                  )}

                  {ruleView === "matrix" ? (
                    <div className="overflow-x-auto rounded-xl t3-card">
                      <table className="w-full text-xs">
                        <thead>
                          <tr className="border-b border-[#222227] text-zinc-400">
                            <th className="text-left p-3 font-medium">Rule</th>
                            {agents.filter((a) => !a.is_custom).map((a) => (
                              <th key={a.id} className="p-3 font-medium text-center">{a.display_name}</th>
                            ))}
                          </tr>
                        </thead>
                        <tbody className="divide-y divide-[#1d1d22]">
                          {rules.map((r) => (
                            <tr key={r.name} className="hover:bg-white/[0.02]">
                              <td className="p-3 font-semibold">{r.name}</td>
                              {agents.filter((a) => !a.is_custom).map((a) => {
                                const list = ruleTargets[r.name];
                                const active = !list || list.includes(a.id as TargetId);
                                return (
                                  <td key={a.id} className="p-3 text-center">
                                    <input
                                      type="checkbox"
                                      checked={active}
                                      onChange={() => toggleRuleTarget(r.name, a.id as TargetId)}
                                      className="accent-zinc-200 cursor-pointer"
                                    />
                                  </td>
                                );
                              })}
                            </tr>
                          ))}
                        </tbody>
                      </table>
                    </div>
                  ) : (
                <div className="grid grid-cols-1 lg:grid-cols-12 gap-4 flex-1">
                  <div className="lg:col-span-4 space-y-3">
                    <div className="p-3.5 rounded-xl t3-card flex gap-2">
                      <input
                        value={newRuleName}
                        onChange={(e) => setNewRuleName(e.target.value)}
                        placeholder="New rule name"
                        className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs flex-1"
                      />
                      <button
                        onClick={async () => {
                          if (!newRuleName.trim()) return;
                          await api.upsertRule(newRuleName.trim(), `# ${newRuleName.trim()}\n`);
                          setSelectedRule(newRuleName.trim());
                          setNewRuleName("");
                          refresh();
                        }}
                        className="px-3 py-1.5 rounded-lg bg-zinc-100 text-zinc-950 text-xs font-semibold cursor-pointer"
                      >
                        Create
                      </button>
                    </div>
                    <div className="p-3 rounded-xl t3-card space-y-2">
                      <div className="text-[11px] font-medium text-zinc-400">Rule Presets</div>
                      <div className="flex flex-wrap gap-1.5">
                        {RULE_CATALOG.map((preset) => {
                          const exists = rules.some((r) => r.name === preset.name);
                          return (
                            <button
                              key={preset.name}
                              disabled={exists}
                              title={preset.description}
                              onClick={async () => {
                                await api.upsertRule(preset.name, preset.content);
                                setSelectedRule(preset.name);
                                notify(`Added rule preset: ${preset.name}`, "rules");
                                refresh();
                              }}
                              className={`px-2 py-1 rounded-md text-[11px] font-mono border ${
                                exists
                                  ? "border-emerald-500/20 bg-emerald-500/10 text-emerald-300 opacity-70"
                                  : "border-[#25252b] bg-[#0b0b0d] text-zinc-300 hover:border-zinc-500 cursor-pointer"
                              }`}
                            >
                              {exists ? "✓ " : "+ "}
                              {preset.name}
                            </button>
                          );
                        })}
                      </div>
                    </div>
                    <div className="space-y-1.5">
                      {rules.map((r) => (
                        <div
                          key={r.name}
                          onClick={() => setSelectedRule(r.name)}
                          className={`p-3 rounded-xl border cursor-pointer flex items-center justify-between ${
                            selectedRule === r.name
                              ? "bg-[#1a1a1f] border-[#34343c]"
                              : "t3-card hover:border-[#2e2e36]"
                          }`}
                        >
                          <span className="text-sm font-medium">{r.name}</span>
                          <div className="flex items-center gap-1.5" onClick={(e) => e.stopPropagation()}>
                            <button
                              onClick={async () => {
                                await api.setRuleEnabled(r.name, !r.enabled);
                                refresh();
                              }}
                              className="px-2 py-1 rounded bg-[#1c1c21] text-[11px] cursor-pointer"
                            >
                              {r.enabled ? "Disable" : "Enable"}
                            </button>
                            <button
                              onClick={async () => {
                                await api.removeRule(r.name);
                                if (selectedRule === r.name) setSelectedRule(null);
                                refresh();
                              }}
                              className="p-1 text-rose-400 hover:bg-rose-500/15 rounded cursor-pointer"
                            >
                              <Trash2 className="w-3.5 h-3.5" />
                            </button>
                          </div>
                        </div>
                      ))}
                    </div>
                  </div>

                  <div className="lg:col-span-8 flex flex-col rounded-xl t3-card overflow-hidden min-h-[460px]">
                    {selectedRule ? (
                      <>
                        <div className="px-4 py-2 border-b border-[#222227] flex items-center justify-between bg-[#16161a]">
                          <span className="text-xs font-mono text-zinc-300">
                            rules/{selectedRule}.md
                          </span>
                          <div className="flex items-center gap-2">
                            <div className="flex rounded-md bg-[#0b0b0d] border border-[#25252b] p-0.5 text-[11px]">
                              {(["edit", "split", "preview"] as const).map((m) => (
                                <button
                                  key={m}
                                  onClick={() => setRuleMode(m)}
                                  className={`px-2 py-0.5 rounded capitalize cursor-pointer ${
                                    ruleMode === m ? "bg-[#222228] text-zinc-100" : "text-zinc-400"
                                  }`}
                                >
                                  {m}
                                </button>
                              ))}
                            </div>
                            <button
                              onClick={async () => {
                                await api.upsertRule(selectedRule, ruleContent);
                                notify(`Saved rule '${selectedRule}'`, "rule", "ok");
                                refresh();
                              }}
                              className="px-3 py-1 rounded-md bg-zinc-100 hover:bg-white text-zinc-950 text-xs font-semibold cursor-pointer"
                            >
                              Save (⌘S)
                            </button>
                          </div>
                        </div>
                        <div className={`flex-1 grid ${ruleMode === "split" ? "grid-cols-2 divide-x divide-[#222227]" : "grid-cols-1"} overflow-hidden`}>
                          {ruleMode !== "preview" && (
                            <textarea
                              value={ruleContent}
                              onChange={(e) => setRuleContent(e.target.value)}
                              className="w-full h-full p-4 bg-[#0b0b0d] text-xs font-mono text-zinc-200 focus:outline-none resize-none"
                            />
                          )}
                          {ruleMode !== "edit" && <MarkdownPreview content={ruleContent} />}
                        </div>
                      </>
                    ) : (
                      <div className="flex-1 flex items-center justify-center text-xs text-zinc-500">
                        Select a rule on the left to edit & preview its Markdown
                      </div>
                    )}
                  </div>
                </div>
                  )}
                </div>
              )}

              {tab === "memory" && (
                <div className="max-w-4xl mx-auto space-y-4">
                  <div className="p-4 rounded-xl t3-card space-y-2.5">
                    <div className="flex gap-2">
                      <input
                        value={memTitle}
                        onChange={(e) => setMemTitle(e.target.value)}
                        placeholder="Memory title"
                        className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs flex-1"
                      />
                      <input
                        value={memTags}
                        onChange={(e) => setMemTags(e.target.value)}
                        placeholder="Tags (comma-separated)"
                        className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs flex-1"
                      />
                    </div>
                    <textarea
                      value={memBody}
                      onChange={(e) => setMemBody(e.target.value)}
                      placeholder="Fact, preference, or project context..."
                      className="w-full px-3 py-2 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs min-h-20"
                    />
                    <div className="flex justify-between items-center">
                      <input
                        value={memSearch}
                        onChange={(e) => setMemSearch(e.target.value)}
                        placeholder="Search memories..."
                        className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs w-64"
                      />
                      <button
                        onClick={async () => {
                          if (!memTitle.trim() || !memBody.trim()) return;
                          await api.addMemory(
                            memTitle.trim(),
                            memBody.trim(),
                            memTags.split(",").map((s) => s.trim()).filter(Boolean)
                          );
                          setMemTitle("");
                          setMemTags("");
                          setMemBody("");
                          refresh();
                        }}
                        className="px-3.5 py-1.5 rounded-lg bg-zinc-100 hover:bg-white text-zinc-950 text-xs font-semibold cursor-pointer"
                      >
                        Add Memory
                      </button>
                    </div>
                  </div>
                  <div className="space-y-2">
                    {memories
                      .filter((m) => {
                        const q = memSearch.trim().toLowerCase();
                        if (!q) return true;
                        return (
                          m.title.toLowerCase().includes(q) ||
                          m.content.toLowerCase().includes(q) ||
                          m.tags.some((t) => t.toLowerCase().includes(q))
                        );
                      })
                      .map((m) => (
                        <div key={m.id} className="p-4 rounded-xl t3-card flex items-start justify-between gap-4">
                          <div>
                            <div className="text-sm font-semibold flex items-center gap-2">
                              {m.title}
                              {m.tags.map((t) => (
                                <span key={t} className="text-[10px] px-2 py-0.5 rounded bg-white/5 border border-[#27272d] text-zinc-300 font-mono">
                                  {t}
                                </span>
                              ))}
                            </div>
                            <p className="text-xs text-zinc-400 mt-1">{m.content}</p>
                          </div>
                          <button
                            onClick={async () => {
                              await api.removeMemory(m.id);
                              refresh();
                            }}
                            className="p-1.5 text-rose-400 hover:bg-rose-500/15 rounded-lg cursor-pointer"
                          >
                            <Trash2 className="w-3.5 h-3.5" />
                          </button>
                        </div>
                      ))}
                  </div>
                </div>
              )}

              {tab === "profiles" && (
                <div className="max-w-4xl mx-auto space-y-4">
                  <div className="p-4 rounded-xl t3-card flex gap-2">
                    <input
                      value={profName}
                      onChange={(e) => setProfName(e.target.value)}
                      placeholder="Profile name (e.g. work)"
                      className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs flex-1"
                    />
                    <input
                      value={profDesc}
                      onChange={(e) => setProfDesc(e.target.value)}
                      placeholder="Description"
                      className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs flex-1"
                    />
                    <button
                      onClick={async () => {
                        if (!profName.trim()) return;
                        await api.createProfile(profName.trim(), profDesc.trim() || null);
                        setProfName("");
                        setProfDesc("");
                        refresh();
                      }}
                      className="px-3.5 py-1.5 rounded-lg bg-zinc-100 hover:bg-white text-zinc-950 text-xs font-semibold cursor-pointer"
                    >
                      Create Profile
                    </button>
                  </div>

                  <div className="space-y-3">
                    {profiles.map((p) => {
                      const draft = profileDrafts[p.name] ?? {
                        mcps: "*",
                        skills: "*",
                        rules: "*",
                        memoryTags: "*",
                      };
                      return (
                        <div key={p.name} className="p-4 rounded-xl t3-card space-y-3">
                          <div className="flex items-center justify-between">
                            <div>
                              <div className="text-sm font-semibold flex items-center gap-2">
                                {p.name}
                                {status?.active_profile === p.name && (
                                  <span className="text-[10px] px-2 py-0.5 rounded-full bg-emerald-500/15 text-emerald-400 border border-emerald-500/30">
                                    active
                                  </span>
                                )}
                              </div>
                              {p.description && <div className="text-xs text-zinc-400 mt-0.5">{p.description}</div>}
                            </div>
                            <div className="flex items-center gap-2">
                              <button
                                onClick={async () => {
                                  await api.updateProfile({
                                    name: p.name,
                                    mcps: parseCsv(draft.mcps),
                                    skills: parseCsv(draft.skills),
                                    rules: parseCsv(draft.rules),
                                    memoryTags: parseCsv(draft.memoryTags),
                                  });
                                  notify(`Saved scope for profile '${p.name}'`, "profile", "ok");
                                  refresh();
                                }}
                                className="px-3 py-1.5 rounded-lg bg-[#1c1c21] border border-[#2a2a32] text-xs cursor-pointer"
                              >
                                Save Scope
                              </button>
                              {status?.active_profile !== p.name && (
                                <button
                                  onClick={async () => {
                                    await api.setActiveProfile(p.name);
                                    notify(`Switched to profile '${p.name}'`, "profile", "ok");
                                    refresh();
                                  }}
                                  className="px-3 py-1.5 rounded-lg bg-zinc-100 text-zinc-950 text-xs font-semibold cursor-pointer"
                                >
                                  Activate
                                </button>
                              )}
                            </div>
                          </div>
                          <div className="grid grid-cols-1 sm:grid-cols-2 lg:grid-cols-4 gap-2">
                            {(
                              [
                                ["MCPs (* = all)", "mcps"],
                                ["Skills (* = all)", "skills"],
                                ["Rules (* = all)", "rules"],
                                ["Memory Tags (* = all)", "memoryTags"],
                              ] as const
                            ).map(([lbl, field]) => (
                              <div key={field} className="space-y-1">
                                <div className="text-[10px] text-zinc-500 uppercase tracking-wider">{lbl}</div>
                                <input
                                  value={draft[field]}
                                  onChange={(e) =>
                                    setProfileDrafts((prev) => ({
                                      ...prev,
                                      [p.name]: { ...draft, [field]: e.target.value },
                                    }))
                                  }
                                  className="w-full px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs font-mono"
                                />
                              </div>
                            ))}
                          </div>
                        </div>
                      );
                    })}
                  </div>

                  <div className="t3-card rounded-xl p-4 space-y-3">
                    <div className="flex flex-wrap items-center justify-between gap-2">
                      <div>
                        <div className="text-xs font-semibold text-zinc-200">
                          Profile A/B Comparator
                        </div>
                        <div className="text-[11px] text-zinc-400">
                          Compare token budget, MCPs, skills, and rules between two profiles side-by-side
                        </div>
                      </div>
                      <div className="flex items-center gap-2">
                        <select
                          value={cmpA}
                          onChange={(e) => setCmpA(e.target.value)}
                          className="px-2.5 py-1 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs"
                        >
                          {profiles.map((p) => (
                            <option key={p.name} value={p.name}>{p.name}</option>
                          ))}
                        </select>
                        <span className="text-xs text-zinc-500">vs</span>
                        <select
                          value={cmpB}
                          onChange={(e) => setCmpB(e.target.value)}
                          className="px-2.5 py-1 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs"
                        >
                          {profiles.map((p) => (
                            <option key={p.name} value={p.name}>{p.name}</option>
                          ))}
                        </select>
                        <button
                          onClick={async () => {
                            const res = await api.compareProfiles(cmpA, cmpB);
                            setCmpResult(res);
                          }}
                          className="px-3 py-1 rounded-lg bg-zinc-100 hover:bg-white text-zinc-950 text-xs font-semibold cursor-pointer"
                        >
                          Compare
                        </button>
                        <button
                          onClick={async () => {
                            const json = await api.exportStarterPack(cmpA);
                            await navigator.clipboard?.writeText(json);
                            notify(`Copied Starter Pack JSON for '${cmpA}'`, "pack", "ok");
                          }}
                          className="px-2.5 py-1 rounded-lg bg-[#1c1c21] hover:bg-[#25252c] border border-[#2a2a32] text-xs cursor-pointer"
                        >
                          Copy Starter Pack
                        </button>
                      </div>
                    </div>
                    {cmpResult && (
                      <div className="grid grid-cols-1 md:grid-cols-3 gap-2 text-xs">
                        <div className="p-2.5 rounded-lg bg-[#0b0b0d] border border-[#222227]">
                          <div className="text-zinc-400">{cmpResult.profile_a}</div>
                          <div className="font-mono font-semibold text-zinc-100">~{cmpResult.tokens_a} tokens</div>
                          <div className="text-[11px] text-zinc-500 mt-1">
                            Only here MCPs: {cmpResult.mcps_only_in_a.join(", ") || "none"}
                          </div>
                        </div>
                        <div className="p-2.5 rounded-lg bg-[#0b0b0d] border border-[#222227]">
                          <div className="text-zinc-400">{cmpResult.profile_b}</div>
                          <div className="font-mono font-semibold text-zinc-100">~{cmpResult.tokens_b} tokens</div>
                          <div className="text-[11px] text-zinc-500 mt-1">
                            Only here MCPs: {cmpResult.mcps_only_in_b.join(", ") || "none"}
                          </div>
                        </div>
                        <div className="p-2.5 rounded-lg bg-[#0b0b0d] border border-[#222227]">
                          <div className="text-zinc-400">Token Delta (B − A)</div>
                          <div className={`font-mono font-semibold ${cmpResult.token_delta <= 0 ? "text-emerald-400" : "text-amber-300"}`}>
                            {cmpResult.token_delta >= 0 ? `+${cmpResult.token_delta}` : cmpResult.token_delta} tokens
                          </div>
                          <div className="text-[11px] text-zinc-500 mt-1">
                            Rules Δ: +{cmpResult.rules_only_in_b.length} / -{cmpResult.rules_only_in_a.length}
                          </div>
                        </div>
                      </div>
                    )}
                  </div>
                </div>
              )}

              {tab === "secrets" && (
                <div className="max-w-4xl mx-auto space-y-4">
                  <div className="p-4 rounded-xl t3-card flex gap-2">
                    <input
                      value={secKey}
                      onChange={(e) => setSecKey(e.target.value)}
                      placeholder="Key (e.g. GITHUB_TOKEN)"
                      className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs flex-1"
                    />
                    <input
                      type="password"
                      value={secVal}
                      onChange={(e) => setSecVal(e.target.value)}
                      placeholder="Secret value"
                      className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs flex-1"
                    />
                    <button
                      onClick={async () => {
                        if (!secKey.trim() || !secVal) return;
                        await api.saveSecret(secKey.trim(), secVal);
                        setSecKey("");
                        setSecVal("");
                        notify("Stored secret in OS keyring", "secret", "ok");
                        refresh();
                      }}
                      className="px-3.5 py-1.5 rounded-lg bg-zinc-100 text-zinc-950 text-xs font-semibold cursor-pointer"
                    >
                      Save Secret
                    </button>
                  </div>

                  <div className="p-4 rounded-xl t3-card space-y-2.5">
                    <div className="text-xs font-semibold text-zinc-200">
                      Encrypted Team Secrets Vault (.specbox.secrets.enc)
                    </div>
                    <div className="text-[11px] text-zinc-400">
                      Supports OS keyring (`${"{secret:KEY}"}`), env (`${"{env:VAR}"}`), 1Password (`${"{op:vault/item/field}"}`), Bitwarden (`${"{bw:item}"}`), and passphrase-encrypted vault files.
                    </div>
                    <div className="flex flex-wrap gap-2">
                      <input
                        value={vaultPath}
                        onChange={(e) => setVaultPath(e.target.value)}
                        placeholder="Vault file path"
                        className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs font-mono flex-1 min-w-44"
                      />
                      <input
                        type="password"
                        value={vaultPass}
                        onChange={(e) => setVaultPass(e.target.value)}
                        placeholder="Passphrase (min 4 chars)"
                        className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs flex-1 min-w-40"
                      />
                      <button
                        disabled={vaultPass.length < 4}
                        onClick={async () => {
                          const n = await api.exportEncryptedVault(vaultPass, vaultPath);
                          notify(`Exported ${n} encrypted secret(s) to ${vaultPath}`, "vault", "ok");
                        }}
                        className="px-3 py-1.5 rounded-lg bg-[#1c1c21] border border-[#2a2a32] text-xs disabled:opacity-40 cursor-pointer"
                      >
                        Export Vault
                      </button>
                      <button
                        disabled={vaultPass.length < 4}
                        onClick={async () => {
                          const n = await api.importEncryptedVault(vaultPass, vaultPath);
                          notify(`Imported ${n} secret(s) from vault`, "vault", "ok");
                          refresh();
                        }}
                        className="px-3 py-1.5 rounded-lg bg-zinc-100 text-zinc-950 text-xs font-semibold disabled:opacity-40 cursor-pointer"
                      >
                        Import Vault
                      </button>
                    </div>
                  </div>
                  <div className="space-y-2">
                    {secrets.map((k) => {
                      const ref = `\${secret:${k}}`;
                      return (
                        <div key={k} className="p-3.5 rounded-xl t3-card flex items-center justify-between">
                          <div>
                            <div className="text-sm font-semibold">{k}</div>
                            <div className="text-xs font-mono text-zinc-400">{ref}</div>
                          </div>
                          <div className="flex items-center gap-1.5">
                            <button
                              onClick={() => {
                                navigator.clipboard?.writeText(ref);
                                notify(`Copied ${ref}`, "secret", "ok");
                              }}
                              className="p-1.5 rounded-lg bg-[#1c1c21] text-zinc-300 cursor-pointer"
                            >
                              <Copy className="w-3.5 h-3.5" />
                            </button>
                            <button
                              onClick={async () => {
                                await api.deleteSecret(k);
                                refresh();
                              }}
                              className="p-1.5 text-rose-400 hover:bg-rose-500/15 rounded-lg cursor-pointer"
                            >
                              <Trash2 className="w-3.5 h-3.5" />
                            </button>
                          </div>
                        </div>
                      );
                    })}
                  </div>

                  <div className="t3-card rounded-xl p-4 space-y-3">
                    <div className="flex flex-wrap items-center justify-between gap-2">
                      <div>
                        <div className="text-xs font-semibold text-zinc-200">
                          Profile A/B Comparator
                        </div>
                        <div className="text-[11px] text-zinc-400">
                          Compare token budget, MCPs, skills, and rules between two profiles side-by-side
                        </div>
                      </div>
                      <div className="flex items-center gap-2">
                        <select
                          value={cmpA}
                          onChange={(e) => setCmpA(e.target.value)}
                          className="px-2.5 py-1 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs"
                        >
                          {profiles.map((p) => (
                            <option key={p.name} value={p.name}>{p.name}</option>
                          ))}
                        </select>
                        <span className="text-xs text-zinc-500">vs</span>
                        <select
                          value={cmpB}
                          onChange={(e) => setCmpB(e.target.value)}
                          className="px-2.5 py-1 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs"
                        >
                          {profiles.map((p) => (
                            <option key={p.name} value={p.name}>{p.name}</option>
                          ))}
                        </select>
                        <button
                          onClick={async () => {
                            const res = await api.compareProfiles(cmpA, cmpB);
                            setCmpResult(res);
                          }}
                          className="px-3 py-1 rounded-lg bg-zinc-100 hover:bg-white text-zinc-950 text-xs font-semibold cursor-pointer"
                        >
                          Compare
                        </button>
                        <button
                          onClick={async () => {
                            const json = await api.exportStarterPack(cmpA);
                            await navigator.clipboard?.writeText(json);
                            notify(`Copied Starter Pack JSON for '${cmpA}'`, "pack", "ok");
                          }}
                          className="px-2.5 py-1 rounded-lg bg-[#1c1c21] hover:bg-[#25252c] border border-[#2a2a32] text-xs cursor-pointer"
                        >
                          Copy Starter Pack
                        </button>
                      </div>
                    </div>
                    {cmpResult && (
                      <div className="grid grid-cols-1 md:grid-cols-3 gap-2 text-xs">
                        <div className="p-2.5 rounded-lg bg-[#0b0b0d] border border-[#222227]">
                          <div className="text-zinc-400">{cmpResult.profile_a}</div>
                          <div className="font-mono font-semibold text-zinc-100">~{cmpResult.tokens_a} tokens</div>
                          <div className="text-[11px] text-zinc-500 mt-1">
                            Only here MCPs: {cmpResult.mcps_only_in_a.join(", ") || "none"}
                          </div>
                        </div>
                        <div className="p-2.5 rounded-lg bg-[#0b0b0d] border border-[#222227]">
                          <div className="text-zinc-400">{cmpResult.profile_b}</div>
                          <div className="font-mono font-semibold text-zinc-100">~{cmpResult.tokens_b} tokens</div>
                          <div className="text-[11px] text-zinc-500 mt-1">
                            Only here MCPs: {cmpResult.mcps_only_in_b.join(", ") || "none"}
                          </div>
                        </div>
                        <div className="p-2.5 rounded-lg bg-[#0b0b0d] border border-[#222227]">
                          <div className="text-zinc-400">Token Delta (B − A)</div>
                          <div className={`font-mono font-semibold ${cmpResult.token_delta <= 0 ? "text-emerald-400" : "text-amber-300"}`}>
                            {cmpResult.token_delta >= 0 ? `+${cmpResult.token_delta}` : cmpResult.token_delta} tokens
                          </div>
                          <div className="text-[11px] text-zinc-500 mt-1">
                            Rules Δ: +{cmpResult.rules_only_in_b.length} / -{cmpResult.rules_only_in_a.length}
                          </div>
                        </div>
                      </div>
                    )}
                  </div>
                </div>
              )}

              {tab === "snapshots" && (
                <div className="max-w-4xl mx-auto space-y-4">
                  <div className="p-4 rounded-xl t3-card flex items-center justify-between">
                    <div>
                      <div className="text-sm font-semibold text-zinc-100">Portable Bundle Export / Import</div>
                      <div className="text-xs text-zinc-400">
                        Export MCPs (secrets redacted), skills, rules, memory, profiles, sandboxes & SDKs
                      </div>
                    </div>
                    <div className="flex items-center gap-2">
                      <button
                        onClick={async () => {
                          const json = await api.exportBundle();
                          const blob = new Blob([json], { type: "application/json" });
                          const url = URL.createObjectURL(blob);
                          const a = document.createElement("a");
                          a.href = url;
                          a.download = "specbox-bundle.json";
                          a.click();
                          URL.revokeObjectURL(url);
                          notify("Exported specbox-bundle.json", "bundle", "ok");
                        }}
                        className="px-3 py-1.5 rounded-lg bg-[#1c1c21] border border-[#2a2a32] text-xs cursor-pointer"
                      >
                        Export JSON
                      </button>
                      <label className="px-3 py-1.5 rounded-lg bg-zinc-100 text-zinc-950 text-xs font-semibold cursor-pointer">
                        Import JSON
                        <input
                          type="file"
                          accept=".json"
                          className="hidden"
                          onChange={async (e) => {
                            const file = e.target.files?.[0];
                            if (!file) return;
                            const text = await file.text();
                            const count = await api.importBundle(text);
                            notify(`Imported ${count} item(s) from ${file.name}`, "bundle", "ok");
                            refresh();
                          }}
                        />
                      </label>
                    </div>
                  </div>

                  <div className="p-4 rounded-xl t3-card space-y-3">
                    <div className="flex items-center justify-between">
                      <div>
                        <div className="text-sm font-semibold text-zinc-100">Git-Backed Sync & Backup</div>
                        <div className="text-xs text-zinc-400">
                          {backupStatus?.initialized
                            ? `Remote: ${backupStatus.remote_url || "none"} · ${backupStatus.dirty_files} uncommitted change(s)`
                            : "Connect a private Git repo to sync ~/.specbox across machines"}
                        </div>
                      </div>
                      {backupStatus?.initialized && (
                        <div className="flex items-center gap-2">
                          <button
                            onClick={async () => {
                              try {
                                await api.backupPull();
                                notify("Pulled latest backup from origin", "backup", "ok");
                                refresh();
                              } catch (e) {
                                notify(String(e), "backup", "error");
                              }
                            }}
                            className="px-3 py-1.5 rounded-lg bg-[#1c1c21] border border-[#2a2a32] text-xs cursor-pointer"
                          >
                            Pull
                          </button>
                          <button
                            onClick={async () => {
                              try {
                                await api.backupPush(null);
                                notify("Pushed backup to origin", "backup", "ok");
                                refresh();
                              } catch (e) {
                                notify(String(e), "backup", "error");
                              }
                            }}
                            className="px-3 py-1.5 rounded-lg bg-zinc-100 text-zinc-950 text-xs font-semibold cursor-pointer"
                          >
                            Push Backup
                          </button>
                        </div>
                      )}
                    </div>
                    <div className="flex gap-2">
                      <input
                        value={backupRemote}
                        onChange={(e) => setBackupRemote(e.target.value)}
                        placeholder="https://github.com/you/specbox-backup.git"
                        className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs font-mono flex-1"
                      />
                      <button
                        onClick={async () => {
                          if (!backupRemote.trim()) return;
                          await api.backupInit(backupRemote.trim());
                          notify("Configured Git backup remote", "backup", "ok");
                          refresh();
                        }}
                        className="px-3 py-1.5 rounded-lg bg-[#1c1c21] border border-[#2a2a32] text-xs cursor-pointer"
                      >
                        {backupStatus?.initialized ? "Update Remote" : "Init Backup"}
                      </button>
                    </div>
                  </div>

                  {snapshots.map((sn) => (
                    <div key={sn.id} className="p-4 rounded-xl t3-card flex items-center justify-between">
                      <div>
                        <div className="text-sm font-semibold font-mono text-zinc-200">{sn.id}</div>
                        <div className="text-xs text-zinc-500 mt-0.5">
                          Profile: {sn.profile_name} · {sn.file_count} file(s) · {sn.created_at}
                        </div>
                      </div>
                      <button
                        onClick={async () => {
                          const restored = await api.rollbackSnapshot(sn.id);
                          notify(`Rolled back ${restored} file(s)`, "rollback", "ok");
                          refresh();
                        }}
                        className="px-3 py-1.5 rounded-lg bg-[#1c1c21] border border-[#2a2a32] text-xs flex items-center gap-1.5 cursor-pointer"
                      >
                        <RotateCcw className="w-3.5 h-3.5" /> Rollback
                      </button>
                    </div>
                  ))}
                </div>
              )}

              {tab === "doctor" && (
                <div className="max-w-4xl mx-auto space-y-4">
                  <div className="t3-card rounded-xl p-4 flex flex-wrap items-center justify-between gap-2">
                    <div className="text-xs font-semibold text-zinc-200">
                      1-Click Quick Fixes
                    </div>
                    <div className="flex flex-wrap gap-2">
                      <button
                        onClick={async () => {
                          try {
                            const n = await api.autoFixSecrets();
                            notify(`Moved ${n} plaintext secret(s) to OS keyring`, "security", "ok");
                            api.runSecurityAudit().then(setSecurityFindings).catch(() => {});
                            refresh();
                          } catch (e) {
                            notify(String(e), "security", "error");
                          }
                        }}
                        className="px-2.5 py-1 rounded bg-amber-500/15 hover:bg-amber-500/25 border border-amber-500/30 text-amber-300 text-xs cursor-pointer"
                      >
                        Fix Plaintext Secrets
                      </button>
                      <button
                        onClick={async () => {
                          await api.syncNow(false, activeWorkspace);
                          notify("Re-synced all drifted targets", "sync", "ok");
                          refresh();
                        }}
                        className="px-2.5 py-1 rounded bg-[#1c1c21] hover:bg-[#25252c] border border-[#2a2a32] text-zinc-200 text-xs cursor-pointer"
                      >
                        Re-Sync All Agents
                      </button>
                      <button
                        onClick={async () => {
                          await api.upsertMcp({
                            name: "specbox-proxy",
                            command: "specbox",
                            args: ["proxy"],
                            url: null,
                            description: "Unified SpecBox MCP Gateway",
                          });
                          notify("Registered specbox-proxy MCP", "proxy", "ok");
                          refresh();
                        }}
                        className="px-2.5 py-1 rounded bg-zinc-100 hover:bg-white text-zinc-950 text-xs font-semibold cursor-pointer"
                      >
                        + Register specbox-proxy
                      </button>
                    </div>
                  </div>

                  <div className="t3-card rounded-xl p-4 space-y-3">
                    <div className="flex flex-wrap items-center justify-between gap-2">
                      <div>
                        <div className="text-xs font-semibold text-zinc-200">
                          CI/CD Gate & SARIF Report (`specbox ci`)
                        </div>
                        <div className="text-[11px] text-zinc-400">
                          Validate security audit, context token budget, and MCP evals in one check
                        </div>
                      </div>
                      <button
                        onClick={async () => {
                          const maxT = ciMaxTokens.trim() ? Number(ciMaxTokens) : null;
                          const rep = await api.runCiGate(maxT, ciStrict, ciEvals);
                          setCiReport(rep);
                          notify(`CI Gate: ${rep.passed ? "PASSED" : "FAILED"}`, "ci", rep.passed ? "ok" : "warn");
                        }}
                        className="px-3 py-1.5 rounded-lg bg-zinc-100 hover:bg-white text-zinc-950 text-xs font-semibold cursor-pointer"
                      >
                        Run CI Gate
                      </button>
                    </div>
                    <div className="flex flex-wrap items-center gap-4 text-xs text-zinc-300">
                      <label className="flex items-center gap-1.5">
                        Max Tokens:
                        <input
                          value={ciMaxTokens}
                          onChange={(e) => setCiMaxTokens(e.target.value)}
                          className="w-24 px-2 py-1 rounded bg-[#0b0b0d] border border-[#25252b] font-mono text-xs"
                        />
                      </label>
                      <label className="flex items-center gap-1.5 cursor-pointer">
                        <input type="checkbox" checked={ciStrict} onChange={(e) => setCiStrict(e.target.checked)} />
                        Strict Security
                      </label>
                      <label className="flex items-center gap-1.5 cursor-pointer">
                        <input type="checkbox" checked={ciEvals} onChange={(e) => setCiEvals(e.target.checked)} />
                        Include Evals
                      </label>
                    </div>
                    {ciReport && (
                      <div className="space-y-1.5">
                        {ciReport.checks.map((c, i) => (
                          <div key={i} className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#222227] flex items-center justify-between text-xs">
                            <span className="font-mono text-zinc-200">{c.name}</span>
                            <span className={`font-mono ${c.passed ? "text-emerald-400" : "text-rose-400"}`}>
                              {c.passed ? "✓ PASS" : "✗ FAIL"} · {c.detail}
                            </span>
                          </div>
                        ))}
                      </div>
                    )}
                  </div>

                  <div className="t3-card rounded-xl overflow-hidden">
                    <div className="px-4 py-2.5 border-b border-[#222227] flex items-center justify-between">
                      <span className="text-xs font-semibold text-zinc-200">Security Audit</span>
                      <span
                        className={`text-[11px] font-mono ${
                          securityFindings.length === 0 ? "text-emerald-400" : "text-amber-300"
                        }`}
                      >
                        {securityFindings.length === 0
                          ? "✓ 0 findings"
                          : `${securityFindings.length} finding(s)`}
                      </span>
                    </div>
                    {securityFindings.length > 0 && (
                      <div className="divide-y divide-[#1d1d22]">
                        {securityFindings.map((f, i) => (
                          <div key={i} className="px-4 py-2.5 text-xs space-y-0.5">
                            <div className="flex items-center gap-2">
                              <span className="uppercase font-mono text-[10px] px-1.5 py-0.5 rounded bg-rose-500/15 text-rose-300">
                                {f.severity}
                              </span>
                              <span className="font-semibold text-zinc-200">
                                [{f.category}] {f.target}
                              </span>
                            </div>
                            <div className="text-zinc-400">{f.message}</div>
                            <div className="text-zinc-500 font-mono text-[11px]">{f.remediation}</div>
                          </div>
                        ))}
                      </div>
                    )}
                  </div>

                  <div className="t3-card rounded-xl overflow-hidden">
                    <table className="w-full text-xs">
                      <thead>
                        <tr className="border-b border-[#222227] text-zinc-400">
                          <th className="text-left px-4 py-2.5 font-medium">Check</th>
                          <th className="text-left px-4 py-2.5 font-medium">Result</th>
                        </tr>
                      </thead>
                      <tbody className="divide-y divide-[#1d1d22]">
                        {doctorChecks.map((c, i) => (
                          <tr key={i}>
                            <td className="px-4 py-2.5 text-zinc-200">
                              [{c.category}] {c.name}
                            </td>
                            <td className={`px-4 py-2.5 font-mono ${c.ok ? "text-emerald-400" : "text-amber-300"}`}>
                              {c.ok ? "✓ " : "! "}
                              {c.detail}
                            </td>
                          </tr>
                        ))}
                      </tbody>
                    </table>
                  </div>
                </div>
              )}

              {tab === "runner" && (
                <div className="max-w-4xl mx-auto space-y-4">
                  <div className="t3-card rounded-xl p-4 space-y-3">
                    <div className="flex flex-wrap items-center justify-between gap-2">
                      <div>
                        <div className="text-sm font-semibold text-zinc-100">
                          Local LLM & Inference Manager
                        </div>
                        <div className="text-xs text-zinc-400">
                          Auto-discovered Ollama, LM Studio, and llama.cpp backends & local models
                        </div>
                      </div>
                      <button
                        onClick={() => api.discoverLocalModels().then(setLocalModels)}
                        className="px-3 py-1.5 rounded-lg bg-[#1c1c21] hover:bg-[#25252c] border border-[#2a2a32] text-xs cursor-pointer"
                      >
                        Refresh Backends
                      </button>
                    </div>
                    {localModels && (
                      <>
                        <div className="flex flex-wrap gap-2">
                          {localModels.backends.map((b) => (
                            <span
                              key={b.name}
                              className={`text-xs px-2.5 py-1 rounded-md border font-mono ${
                                b.running
                                  ? "border-emerald-500/30 bg-emerald-500/10 text-emerald-300"
                                  : "border-[#27272d] text-zinc-500"
                              }`}
                            >
                              {b.name}: {b.detail} ({b.endpoint})
                            </span>
                          ))}
                        </div>
                        {localModels.models.length > 0 && (
                          <div className="flex flex-wrap gap-1.5">
                            {localModels.models.map((m) => (
                              <button
                                key={`${m.backend}-${m.name}`}
                                onClick={() => {
                                  setRunProvider(m.backend === "Ollama" ? "ollama" : "custom");
                                  setRunModel(m.name);
                                }}
                                className="px-2.5 py-1 rounded-md bg-[#0b0b0d] border border-[#25252b] hover:border-zinc-500 text-xs font-mono text-zinc-200 cursor-pointer"
                              >
                                {m.name} {m.size ? `(${m.size})` : ""}
                              </button>
                            ))}
                          </div>
                        )}
                      </>
                    )}
                    <div className="flex gap-2 pt-1">
                      <input
                        value={pullModelName}
                        onChange={(e) => setPullModelName(e.target.value)}
                        placeholder="Ollama model to pull (e.g. llama3.2, qwen2.5-coder:7b)"
                        className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs flex-1 font-mono"
                      />
                      <button
                        disabled={pullingModel || !pullModelName.trim()}
                        onClick={async () => {
                          setPullingModel(true);
                          try {
                            const msg = await api.pullLocalModel(pullModelName.trim());
                            notify(msg, "runner", "ok");
                            setPullModelName("");
                            api.discoverLocalModels().then(setLocalModels);
                          } catch (e) {
                            notify(String(e), "runner", "error");
                          } finally {
                            setPullingModel(false);
                          }
                        }}
                        className="px-3 py-1.5 rounded-lg bg-zinc-100 hover:bg-white disabled:opacity-40 text-zinc-950 text-xs font-semibold cursor-pointer"
                      >
                        {pullingModel ? "Pulling..." : "Pull Ollama Model"}
                      </button>
                    </div>
                  </div>

                  <div className="t3-card rounded-xl p-4 space-y-3">
                    <div className="flex items-center justify-between">
                      <div>
                        <div className="text-sm font-semibold text-zinc-100">
                          Built-in Agent & Model Sandbox
                        </div>
                        <div className="text-xs text-zinc-400">
                          Test prompts with your active SpecBox Rules, Skills, and live MCP tool-calling
                        </div>
                      </div>
                      {runResult && (
                        <span className={`text-xs font-mono ${runResult.ok ? "text-emerald-400" : "text-rose-400"}`}>
                          {runResult.duration_ms}ms · {runResult.tool_calls_made.length} tool call(s)
                        </span>
                      )}
                    </div>
                    <div className="grid grid-cols-1 md:grid-cols-3 gap-2">
                      <select
                        value={runProvider}
                        onChange={(e) => setRunProvider(e.target.value)}
                        className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs"
                      >
                        <option value="ollama">Ollama (Local)</option>
                        <option value="openai">OpenAI</option>
                        <option value="anthropic">Anthropic</option>
                        <option value="gemini">Google Gemini</option>
                      </select>
                      <input
                        value={runModel}
                        onChange={(e) => setRunModel(e.target.value)}
                        placeholder="Model (e.g. llama3.2, gpt-4o, gemini-2.5-flash)"
                        className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs font-mono"
                      />
                      <input
                        value={runSecret}
                        onChange={(e) => setRunSecret(e.target.value)}
                        placeholder="Secret key / env var (e.g. OPENAI_API_KEY)"
                        className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs font-mono"
                      />
                    </div>
                    <textarea
                      value={runPrompt}
                      onChange={(e) => setRunPrompt(e.target.value)}
                      rows={3}
                      placeholder="Ask your configured AI stack anything (active Rules + MCP tools are attached)..."
                      className="w-full px-3 py-2 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs text-zinc-200"
                    />
                    <div className="flex flex-wrap items-center justify-between gap-2">
                      <label className="flex items-center gap-1.5 text-xs text-zinc-300 cursor-pointer">
                        <input
                          type="checkbox"
                          checked={arenaMode}
                          onChange={(e) => setArenaMode(e.target.checked)}
                        />
                        Multi-Model Arena (Compare 2 Models Side-by-Side)
                      </label>
                      <button
                        disabled={runningAgent || !runPrompt.trim() || !runModel.trim()}
                        onClick={async () => {
                          setRunningAgent(true);
                          try {
                            const reqA = {
                              provider: runProvider,
                              model: runModel.trim(),
                              endpoint: null,
                              api_key_secret: runSecret.trim() || null,
                              prompt: runPrompt.trim(),
                              include_profile_context: true,
                              max_turns: 4,
                            };
                            if (arenaMode) {
                              const arena = await api.runAgentArena(reqA, {
                                provider: arenaProviderB,
                                model: arenaModelB.trim(),
                                endpoint: null,
                                api_key_secret: arenaSecretB.trim() || null,
                                prompt: runPrompt.trim(),
                                include_profile_context: true,
                                max_turns: 4,
                              });
                              setArenaResult(arena);
                              setRunResult(null);
                            } else {
                              const res = await api.runAgentPrompt(reqA);
                              setRunResult(res);
                              setArenaResult(null);
                              setRunnerHistory((prev) => [
                                { prompt: runPrompt.trim(), model: res.model, response: res.response, ms: res.duration_ms },
                                ...prev.slice(0, 9),
                              ]);
                            }
                          } catch (e) {
                            notify(String(e), "runner", "error");
                          } finally {
                            setRunningAgent(false);
                          }
                        }}
                        className="px-4 py-1.5 rounded-lg bg-zinc-100 hover:bg-white disabled:opacity-40 text-zinc-950 text-xs font-semibold cursor-pointer"
                      >
                        {runningAgent ? "Running..." : arenaMode ? "Run Arena" : "Run Prompt"}
                      </button>
                    </div>
                    {arenaMode && (
                      <div className="grid grid-cols-1 md:grid-cols-3 gap-2 pt-1">
                        <select
                          value={arenaProviderB}
                          onChange={(e) => setArenaProviderB(e.target.value)}
                          className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs"
                        >
                          <option value="ollama">Model B: Ollama</option>
                          <option value="openai">Model B: OpenAI</option>
                          <option value="anthropic">Model B: Anthropic</option>
                          <option value="gemini">Model B: Gemini</option>
                        </select>
                        <input
                          value={arenaModelB}
                          onChange={(e) => setArenaModelB(e.target.value)}
                          placeholder="Model B"
                          className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs font-mono"
                        />
                        <input
                          value={arenaSecretB}
                          onChange={(e) => setArenaSecretB(e.target.value)}
                          placeholder="Model B Secret key"
                          className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs font-mono"
                        />
                      </div>
                    )}
                    {arenaResult && (
                      <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
                        {[arenaResult.a, arenaResult.b].map((side, i) => (
                          <div key={i} className="p-3 rounded-lg bg-[#0b0b0d] border border-[#222227] space-y-1.5">
                            <div className="flex items-center justify-between text-xs font-mono">
                              <span className="text-zinc-200 font-semibold">{side.provider}: {side.model}</span>
                              <span className="text-emerald-400">{side.duration_ms}ms</span>
                            </div>
                            <pre className="text-xs font-mono text-zinc-300 whitespace-pre-wrap max-h-64 overflow-y-auto">
                              {side.response}
                            </pre>
                          </div>
                        ))}
                      </div>
                    )}
                    {runResult && (
                      <div className="space-y-2">
                        {runResult.tool_calls_made.length > 0 && (
                          <div className="text-[11px] font-mono text-sky-300">
                            Tools invoked: {runResult.tool_calls_made.join(" → ")}
                          </div>
                        )}
                        <pre className="p-3 rounded-lg bg-[#0b0b0d] border border-[#222227] text-xs font-mono text-zinc-200 whitespace-pre-wrap max-h-72 overflow-y-auto">
                          {runResult.response}
                        </pre>
                      </div>
                    )}
                    {runnerHistory.length > 0 && (
                      <div className="pt-2 border-t border-[#222227] space-y-1.5">
                        <div className="text-[11px] font-semibold text-zinc-400">Recent Runner History</div>
                        {runnerHistory.map((h, i) => (
                          <div key={i} className="px-2.5 py-1.5 rounded bg-[#0b0b0d] border border-[#222227] text-[11px] flex items-center justify-between gap-2">
                            <span className="truncate text-zinc-300">{h.prompt}</span>
                            <span className="font-mono text-zinc-500 shrink-0">{h.model} · {h.ms}ms</span>
                          </div>
                        ))}
                      </div>
                    )}
                  </div>

                  <PromptStudioCard onUsePrompt={(b) => setRunPrompt(b)} notify={notify} />
                </div>
              )}

              {tab === "agentic" && <AgenticManagerView notify={notify} />}

              {tab === "catalog" && (() => {
                const q = catalogSearch.trim().toLowerCase();
                const match = (...fields: (string | undefined)[]) =>
                  !q || fields.some((f) => f && f.toLowerCase().includes(q));
                const cats: {
                  id: "all" | "mcps" | "skills" | "rules" | "agents" | "tools" | "sdks" | "environments" | "sandboxes";
                  label: string;
                  count: number;
                }[] = [
                  {
                    id: "all",
                    label: "All",
                    count:
                      MCP_CATALOG.length +
                      SKILL_CATALOG.length +
                      RULE_CATALOG.length +
                      AGENT_CATALOG.length +
                      TOOL_CATALOG.length +
                      SDK_CATALOG.length +
                      ENV_CATALOG.length +
                      SANDBOX_CATALOG.length,
                  },
                  { id: "mcps", label: "MCPs", count: MCP_CATALOG.length },
                  { id: "skills", label: "Skills", count: SKILL_CATALOG.length },
                  { id: "rules", label: "Rules", count: RULE_CATALOG.length },
                  { id: "agents", label: "Agents", count: AGENT_CATALOG.length },
                  { id: "tools", label: "Tools", count: TOOL_CATALOG.length },
                  { id: "sdks", label: "SDKs", count: SDK_CATALOG.length },
                  { id: "environments", label: "Environments", count: ENV_CATALOG.length },
                  { id: "sandboxes", label: "Sandboxes", count: SANDBOX_CATALOG.length },
                ];
                const show = (c: typeof catalogCat) => catalogCat === "all" || catalogCat === c;

                return (
                  <div className="max-w-5xl mx-auto space-y-5">
                    <div className="t3-card rounded-xl p-4 space-y-3">
                      <div className="flex flex-wrap items-center justify-between gap-3">
                        <div>
                          <h2 className="text-sm font-semibold text-zinc-100">SpecBox Curated Catalog</h2>
                          <p className="text-xs text-zinc-400">
                            1-click install presets for MCPs, Skills, Rules, Agents, Tools, SDKs, Environments & Sandboxes
                          </p>
                        </div>
                        <div className="relative w-full sm:w-64">
                          <Search className="w-3.5 h-3.5 text-zinc-500 absolute left-3 top-1/2 -translate-y-1/2" />
                          <input
                            value={catalogSearch}
                            onChange={(e) => setCatalogSearch(e.target.value)}
                            placeholder="Filter catalog..."
                            className="w-full pl-8 pr-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs text-zinc-200"
                          />
                        </div>
                      </div>
                      <div className="flex flex-wrap gap-1.5">
                        {cats.map((c) => (
                          <button
                            key={c.id}
                            onClick={() => setCatalogCat(c.id)}
                            className={`px-2.5 py-1 rounded-md text-xs font-medium flex items-center gap-1.5 cursor-pointer border ${
                              catalogCat === c.id
                                ? "bg-zinc-100 text-zinc-950 border-zinc-100"
                                : "bg-[#0b0b0d] text-zinc-400 border-[#222227] hover:text-zinc-200"
                            }`}
                          >
                            <span>{c.label}</span>
                            <span className="text-[10px] font-mono opacity-75">{c.count}</span>
                          </button>
                        ))}
                      </div>
                    </div>

                    <div className="t3-card rounded-xl p-4 space-y-3">
                      <div className="flex flex-wrap items-center justify-between gap-2">
                        <div>
                          <div className="text-xs font-semibold text-zinc-200">
                            Live Remote Registry Search
                          </div>
                          <div className="text-[11px] text-zinc-400">
                            Query npm, crates.io, or GitHub directly for MCP servers and AI packages
                          </div>
                        </div>
                        <div className="flex flex-wrap gap-2">
                          <select
                            value={regKind}
                            onChange={(e) => setRegKind(e.target.value as "npm" | "crates" | "github")}
                            className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs"
                          >
                            <option value="npm">npm</option>
                            <option value="crates">crates.io</option>
                            <option value="github">GitHub</option>
                          </select>
                          <input
                            value={regQuery}
                            onChange={(e) => setRegQuery(e.target.value)}
                            placeholder="Search live registry (e.g. mcp postgres)..."
                            className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs w-56"
                          />
                          <button
                            disabled={regLoading || !regQuery.trim()}
                            onClick={async () => {
                              setRegLoading(true);
                              try {
                                const items = await api.searchRemoteRegistry(regQuery.trim(), regKind);
                                setRegResults(items);
                              } catch (e) {
                                notify(`Registry search failed: ${String(e)}`, "catalog", "error");
                              } finally {
                                setRegLoading(false);
                              }
                            }}
                            className="px-3 py-1.5 rounded-lg bg-zinc-100 hover:bg-white disabled:opacity-40 text-zinc-950 text-xs font-semibold cursor-pointer"
                          >
                            {regLoading ? "Searching..." : "Search Live"}
                          </button>
                        </div>
                      </div>
                      {regResults.length > 0 && (
                        <div className="grid grid-cols-1 md:grid-cols-2 gap-2.5">
                          {regResults.map((r) => {
                            const installed = Boolean(mcps[r.name]);
                            return (
                              <div key={r.id} className="p-3 rounded-lg bg-[#0b0b0d] border border-[#222227] flex items-start justify-between gap-3">
                                <div className="min-w-0 space-y-1">
                                  <div className="flex items-center gap-2">
                                    <span className="text-xs font-semibold font-mono text-zinc-100">{r.name}</span>
                                    <span className="text-[10px] font-mono px-1.5 py-0.5 rounded bg-white/5 text-zinc-400">
                                      {r.source}
                                    </span>
                                  </div>
                                  <div className="text-xs text-zinc-400 line-clamp-2">{r.description || r.package}</div>
                                  <div className="text-[11px] font-mono text-zinc-500 truncate">
                                    {r.command} {r.args.join(" ")}
                                  </div>
                                </div>
                                <button
                                  disabled={installed}
                                  onClick={async () => {
                                    await api.upsertMcp({
                                      name: r.name,
                                      command: r.command,
                                      args: r.args,
                                      url: null,
                                      description: r.description || r.package,
                                    });
                                    notify(`Installed '${r.name}' from ${r.source}`, "catalog", "ok");
                                    refresh();
                                  }}
                                  className={`px-2.5 py-1 rounded-md text-xs font-medium shrink-0 ${
                                    installed
                                      ? "bg-emerald-500/15 text-emerald-300"
                                      : "bg-zinc-100 text-zinc-950 hover:bg-white cursor-pointer"
                                  }`}
                                >
                                  {installed ? "Added" : "Install"}
                                </button>
                              </div>
                            );
                          })}
                        </div>
                      )}
                    </div>

                    {show("mcps") && (() => {
                      const items = MCP_CATALOG.filter((m) => match(m.name, m.description, m.command, ...m.args));
                      if (items.length === 0) return null;
                      return (
                        <section className="space-y-2.5">
                          <div className="text-xs font-semibold text-amber-300 uppercase tracking-wider">
                            MCP Servers ({items.length})
                          </div>
                          <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
                            {items.map((m) => {
                              const installed = Boolean(mcps[m.name]);
                              return (
                                <div key={m.name} className="t3-card rounded-xl p-3.5 flex items-start justify-between gap-3">
                                  <div className="min-w-0 space-y-1">
                                    <div className="text-xs font-semibold text-zinc-100 font-mono">{m.name}</div>
                                    <div className="text-xs text-zinc-400">{m.description}</div>
                                    <div className="text-[11px] font-mono text-zinc-500 truncate">
                                      {m.command} {m.args.join(" ")}
                                    </div>
                                  </div>
                                  <button
                                    disabled={installed}
                                    onClick={async () => {
                                      await api.upsertMcp({
                                        name: m.name,
                                        command: m.command,
                                        args: m.args,
                                        env: m.env,
                                        url: null,
                                        headers: undefined,
                                        description: m.description,
                                      });
                                      notify(`Installed MCP: ${m.name}`, "catalog");
                                      refresh();
                                    }}
                                    className={`px-2.5 py-1 rounded-md text-xs font-medium shrink-0 ${
                                      installed
                                        ? "bg-emerald-500/15 text-emerald-300"
                                        : "bg-zinc-100 text-zinc-950 hover:bg-white cursor-pointer"
                                    }`}
                                  >
                                    {installed ? "Added" : "Install"}
                                  </button>
                                </div>
                              );
                            })}
                          </div>
                        </section>
                      );
                    })()}

                    {show("skills") && (() => {
                      const items = SKILL_CATALOG.filter((s) => match(s.name, s.description));
                      if (items.length === 0) return null;
                      return (
                        <section className="space-y-2.5">
                          <div className="text-xs font-semibold text-teal-300 uppercase tracking-wider">
                            Skills ({items.length})
                          </div>
                          <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
                            {items.map((s) => {
                              const installed = skills.some((x) => x.name === s.name);
                              return (
                                <div key={s.name} className="t3-card rounded-xl p-3.5 flex items-start justify-between gap-3">
                                  <div className="min-w-0 space-y-1">
                                    <div className="text-xs font-semibold text-zinc-100 font-mono">{s.name}</div>
                                    <div className="text-xs text-zinc-400">{s.description}</div>
                                  </div>
                                  <button
                                    disabled={installed}
                                    onClick={async () => {
                                      await api.createSkill(s.name, s.description);
                                      await api.writeSkillContent(s.name, s.content);
                                      notify(`Installed skill: ${s.name}`, "catalog");
                                      refresh();
                                    }}
                                    className={`px-2.5 py-1 rounded-md text-xs font-medium shrink-0 ${
                                      installed
                                        ? "bg-emerald-500/15 text-emerald-300"
                                        : "bg-zinc-100 text-zinc-950 hover:bg-white cursor-pointer"
                                    }`}
                                  >
                                    {installed ? "Added" : "Install"}
                                  </button>
                                </div>
                              );
                            })}
                          </div>
                        </section>
                      );
                    })()}

                    {show("rules") && (() => {
                      const items = RULE_CATALOG.filter((r) => match(r.name, r.description));
                      if (items.length === 0) return null;
                      return (
                        <section className="space-y-2.5">
                          <div className="text-xs font-semibold text-indigo-300 uppercase tracking-wider">
                            Rules ({items.length})
                          </div>
                          <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
                            {items.map((r) => {
                              const installed = rules.some((x) => x.name === r.name);
                              return (
                                <div key={r.name} className="t3-card rounded-xl p-3.5 flex items-start justify-between gap-3">
                                  <div className="min-w-0 space-y-1">
                                    <div className="text-xs font-semibold text-zinc-100 font-mono">{r.name}</div>
                                    <div className="text-xs text-zinc-400">{r.description}</div>
                                  </div>
                                  <button
                                    disabled={installed}
                                    onClick={async () => {
                                      await api.upsertRule(r.name, r.content);
                                      notify(`Added rule: ${r.name}`, "catalog");
                                      refresh();
                                    }}
                                    className={`px-2.5 py-1 rounded-md text-xs font-medium shrink-0 ${
                                      installed
                                        ? "bg-emerald-500/15 text-emerald-300"
                                        : "bg-zinc-100 text-zinc-950 hover:bg-white cursor-pointer"
                                    }`}
                                  >
                                    {installed ? "Added" : "Add"}
                                  </button>
                                </div>
                              );
                            })}
                          </div>
                        </section>
                      );
                    })()}

                    {show("agents") && (() => {
                      const items = AGENT_CATALOG.filter((a) =>
                        match(a.id, a.displayName, a.description, a.mcpConfigPath)
                      );
                      if (items.length === 0) return null;
                      return (
                        <section className="space-y-2.5">
                          <div className="text-xs font-semibold text-emerald-300 uppercase tracking-wider">
                            Agent Adapters ({items.length})
                          </div>
                          <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
                            {items.map((a) => {
                              const installed = agents.some((x) => x.id === a.id);
                              return (
                                <div key={a.id} className="t3-card rounded-xl p-3.5 flex items-start justify-between gap-3">
                                  <div className="min-w-0 space-y-1">
                                    <div className="flex items-center gap-2">
                                      <span className="text-xs font-semibold text-zinc-100">{a.displayName}</span>
                                      <span className="text-[10px] font-mono px-1.5 py-0.5 rounded bg-white/5 text-zinc-400">
                                        {a.mcpFormat}
                                      </span>
                                    </div>
                                    <div className="text-xs text-zinc-400">{a.description}</div>
                                    <div className="text-[11px] font-mono text-zinc-500 truncate">{a.mcpConfigPath}</div>
                                  </div>
                                  <button
                                    disabled={installed}
                                    onClick={async () => {
                                      await api.addCustomTarget({
                                        id: a.id,
                                        displayName: a.displayName,
                                        mcpConfigPath: a.mcpConfigPath,
                                        mcpFormat: a.mcpFormat,
                                        skillsDir: a.skillsDir ?? null,
                                        instructionsFile: a.instructionsFile ?? null,
                                      });
                                      notify(`Added agent adapter: ${a.displayName}`, "catalog");
                                      refresh();
                                    }}
                                    className={`px-2.5 py-1 rounded-md text-xs font-medium shrink-0 ${
                                      installed
                                        ? "bg-emerald-500/15 text-emerald-300"
                                        : "bg-zinc-100 text-zinc-950 hover:bg-white cursor-pointer"
                                    }`}
                                  >
                                    {installed ? "Added" : "Add"}
                                  </button>
                                </div>
                              );
                            })}
                          </div>
                        </section>
                      );
                    })()}

                    {show("tools") && (() => {
                      const items = TOOL_CATALOG.filter((t) => match(t.tool, t.mcp, t.category, t.description));
                      if (items.length === 0) return null;
                      return (
                        <section className="space-y-2.5">
                          <div className="text-xs font-semibold text-violet-300 uppercase tracking-wider">
                            Curated MCP Tools ({items.length})
                          </div>
                          <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
                            {items.map((t) => {
                              const key = `${t.mcp}:${t.tool}`;
                              const isDisabled = disabledTools.includes(key);
                              const riskColor =
                                t.risk === "destructive"
                                  ? "bg-rose-500/15 text-rose-300"
                                  : t.risk === "write"
                                  ? "bg-amber-500/15 text-amber-300"
                                  : "bg-emerald-500/15 text-emerald-300";
                              return (
                                <div key={key} className="t3-card rounded-xl p-3.5 flex items-start justify-between gap-3">
                                  <div className="min-w-0 space-y-1">
                                    <div className="flex items-center gap-2 flex-wrap">
                                      <span className="text-xs font-semibold text-zinc-100 font-mono">{t.tool}</span>
                                      <span className="text-[10px] font-mono px-1.5 py-0.5 rounded bg-white/5 text-zinc-400">
                                        {t.mcp}
                                      </span>
                                      <span className={`text-[10px] font-mono px-1.5 py-0.5 rounded ${riskColor}`}>
                                        {t.risk}
                                      </span>
                                    </div>
                                    <div className="text-xs text-zinc-400">{t.description}</div>
                                  </div>
                                  <button
                                    onClick={async () => {
                                      await api.setToolEnabled(t.mcp, t.tool, isDisabled);
                                      notify(
                                        `${isDisabled ? "Enabled" : "Disabled"} tool ${key}`,
                                        "catalog"
                                      );
                                      refresh();
                                    }}
                                    className={`px-2.5 py-1 rounded-md text-xs font-medium shrink-0 cursor-pointer ${
                                      isDisabled
                                        ? "bg-zinc-800 text-zinc-300 hover:bg-zinc-700"
                                        : "bg-emerald-500/15 text-emerald-300 hover:bg-emerald-500/25"
                                    }`}
                                  >
                                    {isDisabled ? "Disabled" : "Enabled"}
                                  </button>
                                </div>
                              );
                            })}
                          </div>
                        </section>
                      );
                    })()}

                    {show("sdks") && (() => {
                      const items = SDK_CATALOG.filter((s) =>
                        match(s.id, s.name, s.language, s.package, s.notes)
                      );
                      if (items.length === 0) return null;
                      return (
                        <section className="space-y-2.5">
                          <div className="text-xs font-semibold text-purple-300 uppercase tracking-wider">
                            AI & MCP SDKs ({items.length})
                          </div>
                          <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
                            {items.map((s) => {
                              const saved = sdks.some((x) => x.id === s.id);
                              return (
                                <div key={s.id} className="t3-card rounded-xl p-3.5 flex items-start justify-between gap-3">
                                  <div className="min-w-0 space-y-1">
                                    <div className="flex items-center gap-2">
                                      <span className="text-xs font-semibold text-zinc-100">{s.name}</span>
                                      <span className="text-[10px] font-mono px-1.5 py-0.5 rounded bg-white/5 text-zinc-400">
                                        {s.language}
                                      </span>
                                    </div>
                                    <div className="text-[11px] font-mono text-zinc-400 truncate">{s.package}</div>
                                    {s.notes && <div className="text-xs text-zinc-500">{s.notes}</div>}
                                  </div>
                                  <button
                                    disabled={saved}
                                    onClick={async () => {
                                      await api.saveSdk({
                                        id: s.id,
                                        name: s.name,
                                        language: s.language,
                                        package: s.package,
                                        envKey: s.envKey ?? null,
                                        notes: s.notes ?? null,
                                      });
                                      notify(`Saved SDK: ${s.name}`, "catalog");
                                      refresh();
                                    }}
                                    className={`px-2.5 py-1 rounded-md text-xs font-medium shrink-0 ${
                                      saved
                                        ? "bg-emerald-500/15 text-emerald-300"
                                        : "bg-zinc-100 text-zinc-950 hover:bg-white cursor-pointer"
                                    }`}
                                  >
                                    {saved ? "Saved" : "Add"}
                                  </button>
                                </div>
                              );
                            })}
                          </div>
                        </section>
                      );
                    })()}

                    {show("environments") && (() => {
                      const items = ENV_CATALOG.filter((e) => match(e.id, e.name, e.target, e.notes));
                      if (items.length === 0) return null;
                      return (
                        <section className="space-y-2.5">
                          <div className="text-xs font-semibold text-blue-300 uppercase tracking-wider">
                            Development Environments ({items.length})
                          </div>
                          <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
                            {items.map((e) => {
                              const saved = sandboxes.some((x) => x.id === e.id);
                              return (
                                <div key={e.id} className="t3-card rounded-xl p-3.5 flex items-start justify-between gap-3">
                                  <div className="min-w-0 space-y-1">
                                    <div className="flex items-center gap-2">
                                      <span className="text-xs font-semibold text-zinc-100">{e.name}</span>
                                      <span className="text-[10px] font-mono px-1.5 py-0.5 rounded bg-white/5 text-zinc-400">
                                        {e.kind}
                                      </span>
                                    </div>
                                    <div className="text-[11px] font-mono text-zinc-400 truncate">{e.target}</div>
                                    <div className="text-xs text-zinc-500">{e.notes}</div>
                                  </div>
                                  <button
                                    disabled={saved}
                                    onClick={async () => {
                                      await api.saveSandbox({
                                        id: e.id,
                                        name: e.name,
                                        kind: e.kind,
                                        path: e.path ?? null,
                                        target: e.target,
                                        notes: e.notes,
                                      });
                                      notify(`Saved environment: ${e.name}`, "catalog");
                                      refresh();
                                    }}
                                    className={`px-2.5 py-1 rounded-md text-xs font-medium shrink-0 ${
                                      saved
                                        ? "bg-emerald-500/15 text-emerald-300"
                                        : "bg-zinc-100 text-zinc-950 hover:bg-white cursor-pointer"
                                    }`}
                                  >
                                    {saved ? "Saved" : "Add"}
                                  </button>
                                </div>
                              );
                            })}
                          </div>
                        </section>
                      );
                    })()}

                    {show("sandboxes") && (() => {
                      const items = SANDBOX_CATALOG.filter((e) => match(e.id, e.name, e.kind, e.target, e.notes));
                      if (items.length === 0) return null;
                      return (
                        <section className="space-y-2.5">
                          <div className="text-xs font-semibold text-cyan-300 uppercase tracking-wider">
                            Sandboxes ({items.length})
                          </div>
                          <div className="grid grid-cols-1 md:grid-cols-2 gap-3">
                            {items.map((e) => {
                              const saved = sandboxes.some((x) => x.id === e.id);
                              return (
                                <div key={e.id} className="t3-card rounded-xl p-3.5 flex items-start justify-between gap-3">
                                  <div className="min-w-0 space-y-1">
                                    <div className="flex items-center gap-2">
                                      <span className="text-xs font-semibold text-zinc-100">{e.name}</span>
                                      <span className="text-[10px] font-mono px-1.5 py-0.5 rounded bg-white/5 text-zinc-400">
                                        {e.kind}
                                      </span>
                                    </div>
                                    <div className="text-[11px] font-mono text-zinc-400 truncate">{e.target}</div>
                                    <div className="text-xs text-zinc-500">{e.notes}</div>
                                  </div>
                                  <button
                                    disabled={saved}
                                    onClick={async () => {
                                      await api.saveSandbox({
                                        id: e.id,
                                        name: e.name,
                                        kind: e.kind,
                                        path: e.path ?? null,
                                        target: e.target,
                                        notes: e.notes,
                                      });
                                      notify(`Saved sandbox: ${e.name}`, "catalog");
                                      refresh();
                                    }}
                                    className={`px-2.5 py-1 rounded-md text-xs font-medium shrink-0 ${
                                      saved
                                        ? "bg-emerald-500/15 text-emerald-300"
                                        : "bg-zinc-100 text-zinc-950 hover:bg-white cursor-pointer"
                                    }`}
                                  >
                                    {saved ? "Saved" : "Add"}
                                  </button>
                                </div>
                              );
                            })}
                          </div>
                        </section>
                      );
                    })()}
                  </div>
                );
              })()}
            </div>

            {/* Bottom T3-Code Style Command & Capture Bar */}
            <div className="px-7 pb-4 pt-2 shrink-0">
              <div className="max-w-4xl mx-auto rounded-2xl bg-[#141417] border border-[#26262c] p-3 space-y-2.5">
                <input
                  value={cmdInput}
                  onChange={(e) => setCmdInput(e.target.value)}
                  onKeyDown={(e) => {
                    if (e.key === "Enter") runBottomCommand();
                  }}
                  placeholder="Type /sync, /diff, /import, /doctor, #memory <note>, or @tab..."
                  className="w-full bg-transparent text-sm text-zinc-200 placeholder:text-zinc-500 focus:outline-none px-1"
                />
                <div className="flex items-center justify-between">
                  <div className="flex items-center gap-2 text-xs text-zinc-500">
                    <button
                      onClick={() => setPaletteOpen(true)}
                      className="px-2 py-0.5 rounded bg-white/5 hover:bg-white/10 text-zinc-400 font-mono text-[11px] cursor-pointer"
                    >
                      / commands
                    </button>
                    <button
                      onClick={() => setTab("skills")}
                      className="px-2 py-0.5 rounded bg-white/5 hover:bg-white/10 text-zinc-400 font-mono text-[11px] cursor-pointer"
                    >
                      $ skills
                    </button>
                  </div>
                  <div className="flex items-center gap-2">
                    <select
                      value={status?.active_profile ?? "default"}
                      onChange={async (e) => {
                        await api.setActiveProfile(e.target.value);
                        notify(`Profile: ${e.target.value}`, "profile", "ok");
                        refresh();
                      }}
                      className="bg-transparent text-xs text-zinc-300 focus:outline-none cursor-pointer"
                    >
                      {profiles.map((p) => (
                        <option key={p.name} value={p.name} className="bg-[#141417]">
                          ● {p.name}
                        </option>
                      ))}
                    </select>
                    <button
                      onClick={runBottomCommand}
                      className="w-7 h-7 rounded-full bg-zinc-200 hover:bg-white text-zinc-950 flex items-center justify-center cursor-pointer"
                    >
                      <ArrowUp className="w-4 h-4" />
                    </button>
                  </div>
                </div>
              </div>
            </div>

            <ActivityConsole
              open={consoleOpen}
              onToggle={() => setConsoleOpen((v) => !v)}
              logs={logs}
              onClear={() => setLogs([])}
            />
          </div>

          {/* Right Floating Inspector Card (T3 Code style) */}
          {rightOpen && status && (
            <aside className="w-72 p-3 border-l border-[#1f1f24] bg-[#0b0b0d] shrink-0 overflow-y-auto">
              <div className="rounded-xl bg-[#131316] border border-[#222227] divide-y divide-[#222227] text-xs">
                <div className="p-3.5 space-y-2.5">
                  <div className="flex items-center justify-between">
                    <div className="flex items-center gap-2 font-semibold text-zinc-100">
                      <FolderGit2 className="w-3.5 h-3.5 text-zinc-400" />
                      <span className="truncate max-w-40">{workspaceLabel}</span>
                    </div>
                    <button
                      onClick={() => api.openPathInOs(status.store_path)}
                      className="text-zinc-400 hover:text-zinc-200 cursor-pointer"
                      title="Open ~/.specbox"
                    >
                      <ExternalLink className="w-3.5 h-3.5" />
                    </button>
                  </div>

                  <select
                    value={activeWorkspace ?? ""}
                    onChange={(e) => setActiveWorkspace(e.target.value || null)}
                    className="w-full px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs text-zinc-300"
                  >
                    <option value="">Global (~/.specbox)</option>
                    {workspaces.map((w) => (
                      <option key={w} value={w}>
                        {w}
                      </option>
                    ))}
                  </select>

                  <div className="flex gap-1.5">
                    <input
                      value={newWorkspacePath}
                      onChange={(e) => setNewWorkspacePath(e.target.value)}
                      placeholder="+ Pin project path"
                      className="px-2 py-1 rounded-md bg-[#0b0b0d] border border-[#25252b] text-[11px] flex-1"
                    />
                    <button
                      onClick={async () => {
                        if (!newWorkspacePath.trim()) return;
                        await api.addWorkspace(newWorkspacePath.trim());
                        setActiveWorkspace(newWorkspacePath.trim());
                        setNewWorkspacePath("");
                        refresh();
                      }}
                      className="px-2 py-1 rounded-md bg-[#1c1c21] border border-[#2a2a32] text-[11px] cursor-pointer"
                    >
                      Pin
                    </button>
                  </div>
                </div>

                <div className="p-3.5 space-y-2.5">
                  <div className="flex items-center justify-between text-zinc-300">
                    <span className="flex items-center gap-2 font-mono">
                      <GitBranch className="w-3.5 h-3.5 text-zinc-500" />
                      {status.active_profile}
                    </span>
                    <span className="text-[11px] text-zinc-500">profile</span>
                  </div>

                  <button
                    onClick={handleSync}
                    disabled={syncing}
                    className="w-full py-2 px-3 rounded-lg bg-zinc-100 hover:bg-white disabled:opacity-60 text-zinc-950 font-semibold flex items-center justify-center gap-2 cursor-pointer"
                  >
                    <RefreshCw className={`w-3.5 h-3.5 ${syncing ? "animate-spin" : ""}`} />
                    {syncing ? "Syncing..." : "Sync All Agents"}
                  </button>

                  <button
                    onClick={handlePreviewDiff}
                    className="w-full py-1.5 px-3 rounded-lg bg-[#1a1a1f] hover:bg-[#222228] border border-[#282830] text-zinc-300 flex items-center justify-between cursor-pointer"
                  >
                    <span>Pending changes</span>
                    <span className="font-mono text-zinc-400">
                      {pendingChanges} file{pendingChanges === 1 ? "" : "s"}
                    </span>
                  </button>
                </div>

                <div className="p-3.5 space-y-2">
                  <div className="flex items-center justify-between text-zinc-400">
                    <span>Git Backup</span>
                    <span className="font-mono text-[11px]">
                      {backupStatus?.initialized ? "connected" : "off"}
                    </span>
                  </div>
                  {backupStatus?.initialized && (
                    <div className="flex gap-2">
                      <button
                        onClick={() => api.backupPull().then(() => refresh())}
                        className="flex-1 py-1 rounded-md bg-[#1a1a1f] border border-[#282830] text-zinc-300 cursor-pointer"
                      >
                        Pull
                      </button>
                      <button
                        onClick={() => api.backupPush(null).then(() => refresh())}
                        className="flex-1 py-1 rounded-md bg-[#1a1a1f] border border-[#282830] text-zinc-300 cursor-pointer"
                      >
                        Push
                      </button>
                    </div>
                  )}
                </div>
              </div>
            </aside>
          )}
        </div>
      </div>

      {toast && (
        <div className="fixed bottom-12 right-5 z-50 px-4 py-2.5 rounded-xl bg-[#18181c] border border-[#2e2e36] text-zinc-100 text-xs shadow-2xl flex items-center gap-3">
          <span>{toast}</span>
          <button onClick={() => setToast(null)} className="text-zinc-400 hover:text-white cursor-pointer">
            ×
          </button>
        </div>
      )}

      <CommandPalette
        open={paletteOpen}
        onClose={() => setPaletteOpen(false)}
        items={paletteItems}
      />
      <DiffDrawer
        open={diffOpen}
        diffs={diffs}
        onClose={() => setDiffOpen(false)}
        onApplySync={handleSync}
      />
      <McpEditorDrawer
        open={Boolean(editingMcp)}
        name={editingMcp}
        server={editingMcp ? mcps[editingMcp] ?? null : null}
        secretKeys={secrets}
        onClose={() => setEditingMcp(null)}
        onSave={async (payload) => {
          await api.upsertMcp(payload);
          notify(`Updated MCP '${payload.name}'`, "mcp", "ok");
          refresh();
        }}
      />
    </div>
  );
}
