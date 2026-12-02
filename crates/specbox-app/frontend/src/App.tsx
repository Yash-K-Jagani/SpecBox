import { useCallback, useEffect, useMemo, useState } from "react";
import {
  Bot,
  Box,
  Brain,
  CheckCircle2,
  Copy,
  Cpu,
  Download,
  ExternalLink,
  Eye,
  FileCode2,
  FileText,
  FolderGit2,
  History,
  KeyRound,
  Layers,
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
  Trash2,
  Wrench,
} from "lucide-react";
import { api } from "./api";
import { MCP_CATALOG, SKILL_CATALOG } from "./catalog";
import { ActivityConsole, type ActivityLog } from "./components/ActivityConsole";
import { CommandPalette, type PaletteItem } from "./components/CommandPalette";
import { DiffDrawer } from "./components/DiffDrawer";
import { MarkdownPreview } from "./components/MarkdownPreview";
import { McpEditorDrawer } from "./components/McpEditorDrawer";
import type {
  AgentStatus,
  BackupStatus,
  DoctorDto,
  FileDiff,
  McpServer,
  MemoryEntry,
  ProbeResult,
  Profile,
  RuleEntry,
  SkillEntry,
  SnapshotInfo,
  StatusDto,
  TargetId,
} from "./types";

type TabId =
  | "overview"
  | "agents"
  | "mcps"
  | "skills"
  | "rules"
  | "memory"
  | "profiles"
  | "secrets"
  | "snapshots"
  | "doctor";

const NAV_GROUPS: {
  group: string;
  items: { id: TabId; label: string; icon: React.ReactNode }[];
}[] = [
  {
    group: "Workspace",
    items: [
      { id: "overview", label: "Overview", icon: <Box className="w-4 h-4" /> },
      { id: "agents", label: "Agent Tools", icon: <Bot className="w-4 h-4" /> },
    ],
  },
  {
    group: "Registry",
    items: [
      { id: "mcps", label: "MCPs & Matrix", icon: <Cpu className="w-4 h-4" /> },
      { id: "skills", label: "Skills", icon: <Sparkles className="w-4 h-4" /> },
      { id: "rules", label: "Rules", icon: <FileText className="w-4 h-4" /> },
      { id: "memory", label: "Memory", icon: <Brain className="w-4 h-4" /> },
    ],
  },
  {
    group: "System",
    items: [
      { id: "profiles", label: "Profiles", icon: <Sliders className="w-4 h-4" /> },
      { id: "secrets", label: "Secrets", icon: <KeyRound className="w-4 h-4" /> },
      { id: "snapshots", label: "Snapshots", icon: <History className="w-4 h-4" /> },
      { id: "doctor", label: "Doctor", icon: <Stethoscope className="w-4 h-4" /> },
    ],
  },
];

const ALL_NAV_ITEMS = NAV_GROUPS.flatMap((g) => g.items);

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
  const [syncing, setSyncing] = useState(false);
  const [toast, setToast] = useState<string | null>(null);
  const [consoleOpen, setConsoleOpen] = useState(false);
  const [logs, setLogs] = useState<ActivityLog[]>([]);
  const [editingMcp, setEditingMcp] = useState<string | null>(null);
  const [inspectedAgent, setInspectedAgent] = useState<{
    name: string;
    path: string;
    content: string;
  } | null>(null);

  // Sub-states
  const [mcpView, setMcpView] = useState<"list" | "matrix">("list");
  const [selectedSkill, setSelectedSkill] = useState<string | null>(null);
  const [skillContent, setSkillContent] = useState("");
  const [skillMode, setSkillMode] = useState<"edit" | "split" | "preview">("split");
  const [selectedRule, setSelectedRule] = useState<string | null>(null);
  const [ruleContent, setRuleContent] = useState("");
  const [ruleMode, setRuleMode] = useState<"edit" | "split" | "preview">("split");
  const [memSearch, setMemSearch] = useState("");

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
      const [ag, m, sk, ru, me, pr, se, sn, ws, bk] = await Promise.all([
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
    } catch (e) {
      notify(String(e));
    }
  }, [notify, activeWorkspace]);

  useEffect(() => {
    refresh();
  }, [refresh]);

  useEffect(() => {
    if (tab === "doctor" && status?.initialized) {
      api.runDoctor().then(setDoctorChecks).catch((e) => notify(String(e)));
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
      notify(`Synced profile '${res.profile_name}' across ${res.targets.length} agent(s)`);
      setDiffOpen(false);
      await refresh();
    } catch (e) {
      notify(String(e));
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
      notify(String(e));
    }
  }, [notify, activeWorkspace]);

  const handleImport = useCallback(async () => {
    try {
      const res = await api.importTargets();
      notify(`Imported ${res.imported_mcps} MCP(s) and ${res.imported_skills} skill(s)`);
      refresh();
    } catch (e) {
      notify(String(e));
    }
  }, [notify, refresh]);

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
            notify(`Saved ${selectedSkill}/SKILL.md`);
            refresh();
          });
        } else if (tab === "rules" && selectedRule) {
          e.preventDefault();
          api.upsertRule(selectedRule, ruleContent).then(() => {
            notify(`Saved rule '${selectedRule}'`);
            refresh();
          });
        }
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, [tab, selectedSkill, skillContent, selectedRule, ruleContent, handlePreviewDiff, notify, refresh]);

  const paletteItems: PaletteItem[] = useMemo(() => {
    const nav = ALL_NAV_ITEMS.map((n) => ({
      id: `nav-${n.id}`,
      label: `Go to ${n.label}`,
      group: "Navigate",
      onSelect: () => setTab(n.id),
    }));
    const actions: PaletteItem[] = [
      { id: "act-sync", label: "Sync All Agents", hint: "Apply", group: "Actions", onSelect: handleSync },
      { id: "act-diff", label: "Preview Sync Diff", hint: "Ctrl+Shift+D", group: "Actions", onSelect: handlePreviewDiff },
      { id: "act-import", label: "Import from Installed Agents", group: "Actions", onSelect: handleImport },
    ];
    const profs: PaletteItem[] = profiles.map((p) => ({
      id: `prof-${p.name}`,
      label: `Switch Profile: ${p.name}`,
      group: "Profiles",
      onSelect: async () => {
        await api.setActiveProfile(p.name);
        notify(`Switched to profile '${p.name}'`);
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

  const parseCsv = (val: string) => {
    const t = val.trim();
    if (!t || t === "*") return null;
    return t.split(",").map((s) => s.trim()).filter(Boolean);
  };

  if (status && !status.initialized) {
    return (
      <div className="h-screen bg-[#09080d] t3-glow text-zinc-100 flex items-center justify-center p-6">
        <div className="max-w-md w-full t3-panel rounded-2xl p-7 space-y-5">
          <div className="flex items-center gap-3">
            <div className="w-8 h-8 rounded-xl bg-violet-600/20 border border-violet-500/40 flex items-center justify-center">
              <Sparkles className="w-4 h-4 text-violet-300" />
            </div>
            <div>
              <h1 className="text-base font-semibold">Welcome to SpecBox</h1>
              <p className="text-xs text-zinc-400">AI Control Plane</p>
            </div>
          </div>
          <p className="text-sm text-zinc-400 leading-relaxed">
            Initialize your canonical store at{" "}
            <code className="text-violet-300 font-mono text-xs">{status.store_path}</code>{" "}
            to manage MCPs, skills, configs, memory, and agent tools in one place.
          </p>
          <button
            onClick={async () => {
              await api.initStore();
              notify("Initialized ~/.specbox");
              refresh();
            }}
            className="w-full py-2.5 rounded-xl bg-violet-600 hover:bg-violet-500 text-white font-semibold text-sm cursor-pointer shadow-[0_0_24px_rgba(139,92,246,0.35)]"
          >
            Initialize SpecBox
          </button>
        </div>
      </div>
    );
  }

  const activeLabel = ALL_NAV_ITEMS.find((n) => n.id === tab)?.label ?? "";
  const workspaceLabel = activeWorkspace ? activeWorkspace.split(/[\\/]/).pop() : "Global";

  return (
    <div className="h-screen flex bg-[#09080d] text-zinc-100 overflow-hidden">
      {/* Sidebar */}
      <aside className="w-60 bg-[#0d0b14] border-r border-white/[0.07] flex flex-col p-3 shrink-0">
        <div className="flex items-center justify-between px-2.5 py-2 mb-2">
          <div className="flex items-center gap-2.5">
            <div className="w-6 h-6 rounded-lg bg-gradient-to-br from-violet-500 to-fuchsia-600 flex items-center justify-center shadow-[0_0_16px_rgba(168,85,247,0.45)]">
              <Box className="w-3.5 h-3.5 text-white" />
            </div>
            <span className="font-semibold tracking-tight text-sm text-zinc-100">
              SpecBox
            </span>
          </div>
          <span className="text-[10px] font-mono px-1.5 py-0.5 rounded-md bg-white/5 border border-white/10 text-zinc-400">
            v0.1
          </span>
        </div>

        <button
          onClick={() => setPaletteOpen(true)}
          className="mb-3 mx-1 px-3 py-1.5 rounded-xl bg-white/[0.03] border border-white/[0.08] hover:border-violet-500/40 text-xs text-zinc-400 flex items-center justify-between cursor-pointer transition-colors"
        >
          <span className="flex items-center gap-2">
            <Search className="w-3.5 h-3.5 text-zinc-500" /> Search...
          </span>
          <kbd className="text-[10px] px-1.5 py-0.5 rounded bg-white/5 text-zinc-400 font-mono">
            ⌘K
          </kbd>
        </button>

        <nav className="flex-1 space-y-4 overflow-y-auto px-1">
          {NAV_GROUPS.map((grp) => (
            <div key={grp.group}>
              <div className="px-2.5 mb-1 text-[10px] font-semibold uppercase tracking-wider text-zinc-500">
                {grp.group}
              </div>
              <div className="space-y-0.5">
                {grp.items.map((item) => {
                  const active = tab === item.id;
                  return (
                    <button
                      key={item.id}
                      onClick={() => setTab(item.id)}
                      className={`w-full flex items-center gap-2.5 px-2.5 py-1.5 rounded-lg text-[13px] transition-all cursor-pointer ${
                        active
                          ? "bg-violet-500/15 text-violet-200 font-medium border border-violet-500/25 shadow-[0_0_16px_rgba(139,92,246,0.12)]"
                          : "text-zinc-400 hover:text-zinc-100 hover:bg-white/[0.04] border border-transparent"
                      }`}
                    >
                      <span className={active ? "text-violet-400" : "text-zinc-500"}>
                        {item.icon}
                      </span>
                      <span>{item.label}</span>
                    </button>
                  );
                })}
              </div>
            </div>
          ))}
        </nav>

        <div className="pt-3 border-t border-white/[0.07] space-y-2">
          <button
            onClick={handleImport}
            className="w-full py-2 px-3 rounded-xl bg-white/[0.04] hover:bg-white/[0.08] border border-white/[0.08] text-xs font-medium text-zinc-200 flex items-center justify-center gap-2 cursor-pointer transition-colors"
          >
            <Download className="w-3.5 h-3.5 text-zinc-400" /> Import Existing
          </button>
          <button
            onClick={handleSync}
            disabled={syncing}
            className="w-full py-2 px-3 rounded-xl bg-violet-600 hover:bg-violet-500 disabled:opacity-60 text-white text-xs font-semibold flex items-center justify-center gap-2 cursor-pointer shadow-[0_0_20px_rgba(139,92,246,0.3)] transition-all"
          >
            <RefreshCw className={`w-3.5 h-3.5 ${syncing ? "animate-spin" : ""}`} />
            {syncing ? "Syncing..." : "Sync All Agents"}
          </button>
        </div>
      </aside>

      {/* Main */}
      <main className="flex-1 flex flex-col min-w-0 overflow-hidden t3-glow">
        <header className="h-13 px-6 border-b border-white/[0.07] bg-[#0d0b14]/70 backdrop-blur-md flex items-center justify-between shrink-0">
          <div className="flex items-center gap-2 text-xs">
            <span className="text-zinc-500">SpecBox</span>
            <span className="text-zinc-600">/</span>
            <span className="text-zinc-300 font-medium">{workspaceLabel}</span>
            <span className="text-zinc-600">/</span>
            <span className="text-zinc-100 font-semibold">{activeLabel}</span>
            {status && (
              <span className="ml-2 text-[11px] px-2.5 py-0.5 rounded-full bg-violet-500/10 border border-violet-500/25 text-violet-300">
                {status.active_profile}
              </span>
            )}
          </div>

          <div className="flex items-center gap-2">
            <div className="flex items-center gap-1.5 bg-white/[0.03] border border-white/[0.08] rounded-lg px-2.5 py-1">
              <FolderGit2 className="w-3.5 h-3.5 text-violet-400" />
              <select
                value={activeWorkspace ?? ""}
                onChange={(e) => setActiveWorkspace(e.target.value || null)}
                className="bg-transparent text-xs text-zinc-200 focus:outline-none cursor-pointer max-w-44"
              >
                <option value="" className="bg-[#12101a]">
                  Global (~/.specbox)
                </option>
                {workspaces.map((w) => (
                  <option key={w} value={w} className="bg-[#12101a]">
                    {w}
                  </option>
                ))}
              </select>
            </div>
            <button
              onClick={handlePreviewDiff}
              className="px-3 py-1.5 rounded-lg bg-white/[0.04] hover:bg-white/[0.08] border border-white/[0.08] text-xs font-medium flex items-center gap-1.5 cursor-pointer transition-colors"
            >
              <Eye className="w-3.5 h-3.5 text-violet-300" /> Preview Diff
            </button>
          </div>
        </header>

        <div className="flex-1 overflow-y-auto p-6">
          {tab === "overview" && status && (
            <div className="space-y-6 max-w-6xl">
              <div className="grid grid-cols-2 lg:grid-cols-4 gap-4">
                {[
                  ["Active MCPs", status.mcp_count, "mcps" as TabId, "text-violet-300"],
                  ["Active Skills", status.skill_count, "skills" as TabId, "text-fuchsia-300"],
                  ["Active Rules", status.rule_count, "rules" as TabId, "text-sky-300"],
                  ["Memory Entries", status.memory_count, "memory" as TabId, "text-emerald-300"],
                ].map(([label, val, targetTab, color]) => (
                  <button
                    key={String(label)}
                    onClick={() => setTab(targetTab as TabId)}
                    className="text-left p-4 rounded-2xl t3-panel hover:border-violet-500/35 transition-all cursor-pointer group"
                  >
                    <div className="text-[11px] uppercase tracking-wider text-zinc-400 group-hover:text-zinc-300">
                      {label}
                    </div>
                    <div className={`text-3xl font-bold mt-2 ${color}`}>{val}</div>
                  </button>
                ))}
              </div>

              <div className="p-5 rounded-2xl t3-panel space-y-3">
                <div className="text-sm font-semibold text-zinc-100">
                  Pinned Project Workspaces
                </div>
                <div className="flex gap-2">
                  <input
                    value={newWorkspacePath}
                    onChange={(e) => setNewWorkspacePath(e.target.value)}
                    placeholder="Project folder path (e.g. D:\MyProject)"
                    className="px-3 py-2 rounded-xl bg-[#09080d] border border-white/10 text-xs flex-1 focus:outline-none focus:border-violet-500/50"
                  />
                  <button
                    onClick={async () => {
                      if (!newWorkspacePath.trim()) return;
                      await api.addWorkspace(newWorkspacePath.trim());
                      setActiveWorkspace(newWorkspacePath.trim());
                      setNewWorkspacePath("");
                      notify("Pinned workspace");
                      refresh();
                    }}
                    className="px-3.5 py-2 rounded-xl bg-violet-600 hover:bg-violet-500 text-white text-xs font-semibold cursor-pointer"
                  >
                    Pin Workspace
                  </button>
                </div>
                {workspaces.length > 0 && (
                  <div className="space-y-1.5 pt-1">
                    {workspaces.map((w) => (
                      <div
                        key={w}
                        className="flex items-center justify-between px-3 py-2 rounded-xl bg-[#09080d] border border-white/[0.06] text-xs font-mono"
                      >
                        <button
                          onClick={() => setActiveWorkspace(w)}
                          className={`text-left cursor-pointer ${
                            activeWorkspace === w ? "text-violet-300 font-semibold" : "text-zinc-300"
                          }`}
                        >
                          {w}
                        </button>
                        <button
                          onClick={async () => {
                            await api.removeWorkspace(w);
                            if (activeWorkspace === w) setActiveWorkspace(null);
                            refresh();
                          }}
                          className="text-rose-400 hover:text-rose-300 cursor-pointer"
                        >
                          Unpin
                        </button>
                      </div>
                    ))}
                  </div>
                )}
              </div>

              <div className="p-5 rounded-2xl t3-panel space-y-2">
                <div className="text-sm font-semibold">Control Plane Status</div>
                <div className="text-xs text-zinc-400 font-mono">Store: {status.store_path}</div>
                <div className="text-xs text-zinc-400">
                  Detected Agents: {agents.filter((a) => a.detected).length} / {agents.length}
                </div>
                <div className="text-xs text-zinc-400">
                  Last Sync: {status.last_sync || "Never"}
                </div>
              </div>
            </div>
          )}

          {tab === "agents" && (
            <div className="space-y-4 max-w-6xl">
              <div className="p-4 rounded-2xl t3-panel space-y-2.5">
                <div className="text-xs font-semibold text-zinc-200">Add Custom Agent Adapter</div>
                <div className="flex flex-wrap gap-2">
                  <input
                    value={ctId}
                    onChange={(e) => setCtId(e.target.value)}
                    placeholder="ID (e.g. zed)"
                    className="px-3 py-1.5 rounded-lg bg-[#09080d] border border-white/10 text-xs w-28"
                  />
                  <input
                    value={ctName}
                    onChange={(e) => setCtName(e.target.value)}
                    placeholder="Display Name"
                    className="px-3 py-1.5 rounded-lg bg-[#09080d] border border-white/10 text-xs flex-1 min-w-32"
                  />
                  <input
                    value={ctPath}
                    onChange={(e) => setCtPath(e.target.value)}
                    placeholder="MCP Config Path"
                    className="px-3 py-1.5 rounded-lg bg-[#09080d] border border-white/10 text-xs flex-1 min-w-44"
                  />
                  <select
                    value={ctFormat}
                    onChange={(e) => setCtFormat(e.target.value as typeof ctFormat)}
                    className="px-3 py-1.5 rounded-lg bg-[#09080d] border border-white/10 text-xs"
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
                    className="px-3 py-1.5 rounded-lg bg-[#09080d] border border-white/10 text-xs flex-1 min-w-32"
                  />
                  <input
                    value={ctInstr}
                    onChange={(e) => setCtInstr(e.target.value)}
                    placeholder="Instructions MD (opt)"
                    className="px-3 py-1.5 rounded-lg bg-[#09080d] border border-white/10 text-xs flex-1 min-w-32"
                  />
                  <button
                    onClick={async () => {
                      if (!ctId.trim() || !ctName.trim() || !ctPath.trim()) {
                        return notify("ID, Name, and MCP Config Path are required");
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
                      notify("Added custom agent adapter");
                      refresh();
                    }}
                    className="px-3.5 py-1.5 rounded-lg bg-violet-600 hover:bg-violet-500 text-white text-xs font-semibold cursor-pointer"
                  >
                    Add Agent
                  </button>
                </div>
              </div>

              <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
                {agents.map((a) => (
                  <div
                    key={a.id}
                    className="p-4 rounded-2xl t3-panel flex flex-col justify-between gap-3"
                  >
                    <div className="flex items-start justify-between gap-2">
                      <div className="min-w-0">
                        <div className="font-semibold text-sm flex items-center gap-2 flex-wrap">
                          {a.display_name}
                          {a.is_custom && (
                            <span className="text-[10px] px-2 py-0.5 rounded-full border border-violet-500/30 text-violet-300 bg-violet-500/10">
                              custom
                            </span>
                          )}
                          <span
                            className={`text-[10px] px-2 py-0.5 rounded-full border ${
                              a.detected
                                ? "text-emerald-300 border-emerald-500/30 bg-emerald-500/10"
                                : "text-zinc-400 border-white/10 bg-white/5"
                            }`}
                          >
                            {a.detected ? "detected" : "not found"}
                          </span>
                          {a.cli_installed !== null && a.cli_installed !== undefined && (
                            <span className="text-[10px] px-2 py-0.5 rounded-full border border-white/10 text-zinc-300">
                              CLI: {a.cli_installed ? "installed" : "missing"}
                            </span>
                          )}
                        </div>
                        <div className="text-[11px] font-mono text-zinc-500 mt-1.5 break-all">
                          MCP: {a.mcp_config_path}
                        </div>
                        {a.instructions_file && (
                          <div className="text-[11px] font-mono text-zinc-500 break-all">
                            Rules: {a.instructions_file}
                          </div>
                        )}
                      </div>
                      <div className="flex items-center gap-1.5 shrink-0">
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
                          className="p-1.5 rounded-lg bg-white/5 hover:bg-white/10 text-zinc-300 cursor-pointer"
                          title="Inspect live config"
                        >
                          <FileCode2 className="w-3.5 h-3.5" />
                        </button>
                        <button
                          onClick={async () => {
                            try {
                              await api.openPathInOs(a.mcp_config_path);
                            } catch (e) {
                              notify(String(e), "agent", "error");
                            }
                          }}
                          className="p-1.5 rounded-lg bg-white/5 hover:bg-white/10 text-zinc-300 cursor-pointer"
                          title="Open config in default editor"
                        >
                          <ExternalLink className="w-3.5 h-3.5" />
                        </button>
                        {a.cli_installed && (
                          <button
                            onClick={async () => {
                              try {
                                await api.launchAgent(a.slug);
                                notify(`Launched ${a.display_name}`, "agent", "ok");
                              } catch (e) {
                                notify(String(e), "agent", "error");
                              }
                            }}
                            className="p-1.5 rounded-lg bg-violet-500/15 hover:bg-violet-500/25 text-violet-300 cursor-pointer"
                            title="Launch agent"
                          >
                            <Rocket className="w-3.5 h-3.5" />
                          </button>
                        )}
                        <button
                          onClick={async () => {
                            if (a.is_custom) {
                              await api.setCustomTargetEnabled(a.id, !a.enabled);
                            } else {
                              await api.setTargetEnabled(a.id as TargetId, !a.enabled);
                            }
                            refresh();
                          }}
                          className={`px-3 py-1 rounded-lg text-xs font-medium cursor-pointer ${
                            a.enabled
                              ? "bg-violet-500/15 text-violet-300 border border-violet-500/30"
                              : "bg-white/5 text-zinc-400 border border-white/10"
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
                            className="p-1.5 rounded-lg hover:bg-rose-500/15 text-rose-400 cursor-pointer"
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
                <div className="p-4 rounded-2xl t3-panel space-y-2">
                  <div className="flex items-center justify-between">
                    <div className="text-xs font-semibold text-violet-300 font-mono">
                      {inspectedAgent.name}: {inspectedAgent.path}
                    </div>
                    <button
                      onClick={() => setInspectedAgent(null)}
                      className="text-xs text-zinc-400 hover:text-white cursor-pointer"
                    >
                      Close
                    </button>
                  </div>
                  <pre className="p-3 rounded-xl bg-[#09080d] border border-white/10 text-xs font-mono text-zinc-300 overflow-x-auto max-h-64">
                    {inspectedAgent.content}
                  </pre>
                </div>
              )}
            </div>
          )}

          {tab === "mcps" && (
            <div className="space-y-4 max-w-6xl">
              <div className="flex items-center justify-between">
                <div className="flex gap-1 p-1 rounded-xl bg-white/[0.03] border border-white/[0.08]">
                  <button
                    onClick={() => setMcpView("list")}
                    className={`px-3 py-1 rounded-lg text-xs font-medium cursor-pointer ${
                      mcpView === "list" ? "bg-violet-500/20 text-violet-200" : "text-zinc-400"
                    }`}
                  >
                    Servers & Tools
                  </button>
                  <button
                    onClick={() => setMcpView("matrix")}
                    className={`px-3 py-1 rounded-lg text-xs font-medium flex items-center gap-1.5 cursor-pointer ${
                      mcpView === "matrix" ? "bg-violet-500/20 text-violet-200" : "text-zinc-400"
                    }`}
                  >
                    <Layers className="w-3.5 h-3.5" /> Agent Matrix
                  </button>
                </div>
              </div>

              <div className="p-4 rounded-2xl t3-panel flex flex-wrap gap-2">
                <input
                  value={mcpName}
                  onChange={(e) => setMcpName(e.target.value)}
                  placeholder="Name (e.g. github)"
                  className="px-3 py-1.5 rounded-lg bg-[#09080d] border border-white/10 text-xs flex-1 min-w-32"
                />
                <input
                  value={mcpCmd}
                  onChange={(e) => setMcpCmd(e.target.value)}
                  placeholder="Command (e.g. npx)"
                  className="px-3 py-1.5 rounded-lg bg-[#09080d] border border-white/10 text-xs flex-1 min-w-32"
                />
                <input
                  value={mcpArgs}
                  onChange={(e) => setMcpArgs(e.target.value)}
                  placeholder="Args (space-separated)"
                  className="px-3 py-1.5 rounded-lg bg-[#09080d] border border-white/10 text-xs flex-1 min-w-40"
                />
                <input
                  value={mcpUrl}
                  onChange={(e) => setMcpUrl(e.target.value)}
                  placeholder="Or Remote URL"
                  className="px-3 py-1.5 rounded-lg bg-[#09080d] border border-white/10 text-xs flex-1 min-w-40"
                />
                <button
                  onClick={async () => {
                    if (!mcpName.trim()) return notify("Name required");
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
                    notify(`Saved MCP '${mcpName}'`);
                    refresh();
                  }}
                  className="px-3.5 py-1.5 rounded-lg bg-violet-600 hover:bg-violet-500 text-white text-xs font-semibold flex items-center gap-1 cursor-pointer"
                >
                  <Plus className="w-3.5 h-3.5" /> Add MCP
                </button>
              </div>

              {mcpView === "list" ? (
                <div className="space-y-4">
                  <div className="p-3.5 rounded-2xl t3-panel space-y-2">
                    <div className="text-[11px] font-semibold uppercase tracking-wider text-zinc-400">
                      Quick-Add MCP Catalog
                    </div>
                    <div className="flex flex-wrap gap-2">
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
                            title={preset.description}
                            className={`px-2.5 py-1 rounded-lg text-xs border transition-colors ${
                              installed
                                ? "bg-emerald-500/10 border-emerald-500/30 text-emerald-300 cursor-default"
                                : "bg-[#09080d] border-white/10 hover:border-violet-500/40 text-zinc-200 cursor-pointer"
                            }`}
                          >
                            {installed ? `✓ ${preset.name}` : `+ ${preset.name}`}
                          </button>
                        );
                      })}
                    </div>
                  </div>

                  <div className="space-y-2.5">
                  {Object.entries(mcps).map(([name, srv]) => {
                    const probe = probes[name];
                    const isProbing = probingName === name;
                    return (
                      <div key={name} className="p-4 rounded-2xl t3-panel space-y-2.5">
                        <div className="flex items-center justify-between gap-4">
                          <div className="min-w-0">
                            <div className="text-sm font-semibold flex items-center gap-2">
                              {name}
                              <span
                                className={`text-[10px] px-2 py-0.5 rounded-full border ${
                                  srv.enabled
                                    ? "text-emerald-300 border-emerald-500/30 bg-emerald-500/10"
                                    : "text-zinc-400 border-white/10"
                                }`}
                              >
                                {srv.enabled ? "enabled" : "disabled"}
                              </span>
                            </div>
                            <div className="text-xs font-mono text-zinc-400 truncate mt-0.5">
                              {srv.url || [srv.command, ...srv.args].join(" ")}
                            </div>
                          </div>
                          <div className="flex items-center gap-2 shrink-0">
                            <button
                              onClick={() => setEditingMcp(name)}
                              className="px-2.5 py-1 rounded-lg bg-white/5 hover:bg-white/10 border border-white/10 text-xs flex items-center gap-1 cursor-pointer"
                            >
                              <Pencil className="w-3 h-3 text-violet-300" /> Edit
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
                              className="px-2.5 py-1 rounded-lg bg-white/5 hover:bg-white/10 border border-white/10 text-xs flex items-center gap-1 cursor-pointer disabled:opacity-50"
                            >
                              <Play className="w-3 h-3 text-violet-300" />
                              {isProbing ? "Probing..." : "Probe"}
                            </button>
                            <button
                              onClick={async () => {
                                await api.setMcpEnabled(name, !srv.enabled);
                                refresh();
                              }}
                              className="px-2.5 py-1 rounded-lg bg-white/5 hover:bg-white/10 border border-white/10 text-xs cursor-pointer"
                            >
                              {srv.enabled ? "Disable" : "Enable"}
                            </button>
                            <button
                              onClick={async () => {
                                await api.removeMcp(name);
                                refresh();
                              }}
                              className="p-1.5 rounded-lg hover:bg-rose-500/15 text-rose-400 cursor-pointer"
                            >
                              <Trash2 className="w-3.5 h-3.5" />
                            </button>
                          </div>
                        </div>

                        {probe && (
                          <div className="pt-2 border-t border-white/10 text-xs">
                            <div className={probe.ok ? "text-emerald-400" : "text-rose-400"}>
                              {probe.detail} ({probe.latency_ms}ms)
                            </div>
                            {probe.tools.length > 0 && (
                              <div className="flex flex-wrap gap-1.5 mt-2">
                                {probe.tools.map((t) => (
                                  <span
                                    key={t.name}
                                    title={t.description || ""}
                                    className="inline-flex items-center gap-1 px-2 py-0.5 rounded-md bg-[#09080d] border border-white/10 text-[11px] font-mono text-violet-300"
                                  >
                                    <Wrench className="w-2.5 h-2.5" /> {t.name}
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
                </div>
              ) : (
                <div className="overflow-x-auto border border-white/10 rounded-2xl t3-panel">
                  <table className="w-full text-xs">
                    <thead>
                      <tr className="border-b border-white/10 text-zinc-400">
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
                    <tbody className="divide-y divide-white/[0.06]">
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
                                    className="accent-violet-500 cursor-pointer"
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

          {tab === "skills" && (
            <div className="grid grid-cols-1 lg:grid-cols-12 gap-4 h-full">
              <div className="lg:col-span-4 space-y-3">
                <div className="p-3.5 rounded-2xl t3-panel space-y-2">
                  <div className="text-xs font-semibold text-zinc-200">New / Install Skill</div>
                  <div className="flex gap-2">
                    <input
                      value={newSkillName}
                      onChange={(e) => setNewSkillName(e.target.value)}
                      placeholder="Name"
                      className="px-2.5 py-1.5 rounded-lg bg-[#09080d] border border-white/10 text-xs flex-1"
                    />
                    <input
                      value={newSkillDesc}
                      onChange={(e) => setNewSkillDesc(e.target.value)}
                      placeholder="Description"
                      className="px-2.5 py-1.5 rounded-lg bg-[#09080d] border border-white/10 text-xs flex-1"
                    />
                    <button
                      onClick={async () => {
                        if (!newSkillName.trim()) return;
                        await api.createSkill(newSkillName.trim(), newSkillDesc.trim() || null);
                        setSelectedSkill(newSkillName.trim());
                        setNewSkillName("");
                        setNewSkillDesc("");
                        refresh();
                      }}
                      className="px-3 py-1.5 rounded-lg bg-violet-600 text-white text-xs font-semibold cursor-pointer"
                    >
                      Create
                    </button>
                  </div>
                  <div className="flex gap-2 pt-1">
                    <input
                      value={gitSkillUrl}
                      onChange={(e) => setGitSkillUrl(e.target.value)}
                      placeholder="Git URL..."
                      className="px-2.5 py-1.5 rounded-lg bg-[#09080d] border border-white/10 text-xs flex-1"
                    />
                    <input
                      value={gitSkillPath}
                      onChange={(e) => setGitSkillPath(e.target.value)}
                      placeholder="Subpath"
                      className="px-2.5 py-1.5 rounded-lg bg-[#09080d] border border-white/10 text-xs w-24"
                    />
                    <button
                      onClick={async () => {
                        if (!gitSkillUrl.trim()) return;
                        const installed = await api.installSkillGit(
                          gitSkillUrl.trim(),
                          gitSkillPath.trim() || null,
                          null
                        );
                        setGitSkillUrl("");
                        setGitSkillPath("");
                        setSelectedSkill(installed);
                        notify(`Installed skill '${installed}'`, "skill", "ok");
                        refresh();
                      }}
                      className="px-3 py-1.5 rounded-lg bg-white/5 hover:bg-white/10 border border-white/10 text-xs font-medium cursor-pointer"
                    >
                      Install
                    </button>
                  </div>
                  <div className="flex flex-wrap gap-1.5 pt-1">
                    {SKILL_CATALOG.map((preset) => {
                      const exists = skills.some((s) => s.name === preset.name);
                      return (
                        <button
                          key={preset.name}
                          disabled={exists}
                          onClick={async () => {
                            await api.createSkill(preset.name, preset.description);
                            await api.writeSkillContent(preset.name, preset.content);
                            setSelectedSkill(preset.name);
                            notify(`Added skill template '${preset.name}'`, "catalog", "ok");
                            refresh();
                          }}
                          className={`px-2 py-0.5 rounded-md text-[11px] border ${
                            exists
                              ? "bg-emerald-500/10 border-emerald-500/30 text-emerald-300"
                              : "bg-[#09080d] border-white/10 hover:border-violet-500/40 text-zinc-300 cursor-pointer"
                          }`}
                        >
                          {exists ? `✓ ${preset.name}` : `+ ${preset.name}`}
                        </button>
                      );
                    })}
                  </div>
                </div>

                <div className="space-y-1.5">
                  {skills.map((s) => (
                    <div
                      key={s.name}
                      onClick={() => setSelectedSkill(s.name)}
                      className={`p-3 rounded-xl border cursor-pointer flex items-center justify-between transition-colors ${
                        selectedSkill === s.name
                          ? "bg-violet-500/15 border-violet-500/40"
                          : "t3-panel hover:border-white/20"
                      }`}
                    >
                      <div className="min-w-0">
                        <div className="text-sm font-medium">{s.name}</div>
                        <div className="text-xs text-zinc-400 truncate">
                          {s.description || s.path}
                        </div>
                      </div>
                      <div className="flex items-center gap-1.5" onClick={(e) => e.stopPropagation()}>
                        <button
                          onClick={async () => {
                            await api.setSkillEnabled(s.name, !s.enabled);
                            refresh();
                          }}
                          className="px-2 py-1 rounded bg-white/5 text-[11px] cursor-pointer"
                        >
                          {s.enabled ? "Disable" : "Enable"}
                        </button>
                        <button
                          onClick={async () => {
                            await api.removeSkill(s.name);
                            if (selectedSkill === s.name) setSelectedSkill(null);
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

              <div className="lg:col-span-8 flex flex-col rounded-2xl t3-panel overflow-hidden min-h-[460px]">
                {selectedSkill ? (
                  <>
                    <div className="px-4 py-2.5 border-b border-white/10 flex items-center justify-between bg-white/[0.02]">
                      <span className="text-xs font-mono text-violet-300">
                        {selectedSkill}/SKILL.md
                      </span>
                      <div className="flex items-center gap-2">
                        <div className="flex rounded-lg bg-[#09080d] border border-white/10 p-0.5 text-[11px]">
                          {(["edit", "split", "preview"] as const).map((m) => (
                            <button
                              key={m}
                              onClick={() => setSkillMode(m)}
                              className={`px-2 py-0.5 rounded capitalize cursor-pointer ${
                                skillMode === m ? "bg-violet-500/25 text-violet-200" : "text-zinc-400"
                              }`}
                            >
                              {m}
                            </button>
                          ))}
                        </div>
                        <button
                          onClick={async () => {
                            await api.writeSkillContent(selectedSkill, skillContent);
                            notify(`Saved ${selectedSkill}/SKILL.md`);
                            refresh();
                          }}
                          className="px-3 py-1 rounded-lg bg-violet-600 hover:bg-violet-500 text-white text-xs font-semibold cursor-pointer"
                        >
                          Save (⌘S)
                        </button>
                      </div>
                    </div>
                    <div className={`flex-1 grid ${skillMode === "split" ? "grid-cols-2 divide-x divide-white/10" : "grid-cols-1"} overflow-hidden`}>
                      {skillMode !== "preview" && (
                        <textarea
                          value={skillContent}
                          onChange={(e) => setSkillContent(e.target.value)}
                          className="w-full h-full p-4 bg-[#09080d] text-xs font-mono text-zinc-200 focus:outline-none resize-none"
                        />
                      )}
                      {skillMode !== "edit" && <MarkdownPreview content={skillContent} />}
                    </div>
                  </>
                ) : (
                  <div className="flex-1 flex items-center justify-center text-xs text-zinc-500">
                    Select a skill on the left to edit & preview its SKILL.md
                  </div>
                )}
              </div>
            </div>
          )}

          {tab === "rules" && (
            <div className="grid grid-cols-1 lg:grid-cols-12 gap-4 h-full">
              <div className="lg:col-span-4 space-y-3">
                <div className="p-3.5 rounded-2xl t3-panel flex gap-2">
                  <input
                    value={newRuleName}
                    onChange={(e) => setNewRuleName(e.target.value)}
                    placeholder="New rule name"
                    className="px-2.5 py-1.5 rounded-lg bg-[#09080d] border border-white/10 text-xs flex-1"
                  />
                  <button
                    onClick={async () => {
                      if (!newRuleName.trim()) return;
                      await api.upsertRule(newRuleName.trim(), `# ${newRuleName.trim()}\n`);
                      setSelectedRule(newRuleName.trim());
                      setNewRuleName("");
                      refresh();
                    }}
                    className="px-3 py-1.5 rounded-lg bg-violet-600 text-white text-xs font-semibold cursor-pointer"
                  >
                    Create
                  </button>
                </div>

                <div className="space-y-1.5">
                  {rules.map((r) => (
                    <div
                      key={r.name}
                      onClick={() => setSelectedRule(r.name)}
                      className={`p-3 rounded-xl border cursor-pointer flex items-center justify-between ${
                        selectedRule === r.name
                          ? "bg-violet-500/15 border-violet-500/40"
                          : "t3-panel hover:border-white/20"
                      }`}
                    >
                      <span className="text-sm font-medium">{r.name}</span>
                      <div className="flex items-center gap-1.5" onClick={(e) => e.stopPropagation()}>
                        <button
                          onClick={async () => {
                            await api.setRuleEnabled(r.name, !r.enabled);
                            refresh();
                          }}
                          className="px-2 py-1 rounded bg-white/5 text-[11px] cursor-pointer"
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

              <div className="lg:col-span-8 flex flex-col rounded-2xl t3-panel overflow-hidden min-h-[460px]">
                {selectedRule ? (
                  <>
                    <div className="px-4 py-2.5 border-b border-white/10 flex items-center justify-between bg-white/[0.02]">
                      <span className="text-xs font-mono text-violet-300">
                        rules/{selectedRule}.md
                      </span>
                      <div className="flex items-center gap-2">
                        <div className="flex rounded-lg bg-[#09080d] border border-white/10 p-0.5 text-[11px]">
                          {(["edit", "split", "preview"] as const).map((m) => (
                            <button
                              key={m}
                              onClick={() => setRuleMode(m)}
                              className={`px-2 py-0.5 rounded capitalize cursor-pointer ${
                                ruleMode === m ? "bg-violet-500/25 text-violet-200" : "text-zinc-400"
                              }`}
                            >
                              {m}
                            </button>
                          ))}
                        </div>
                        <button
                          onClick={async () => {
                            await api.upsertRule(selectedRule, ruleContent);
                            notify(`Saved rule '${selectedRule}'`);
                            refresh();
                          }}
                          className="px-3 py-1 rounded-lg bg-violet-600 hover:bg-violet-500 text-white text-xs font-semibold cursor-pointer"
                        >
                          Save (⌘S)
                        </button>
                      </div>
                    </div>
                    <div className={`flex-1 grid ${ruleMode === "split" ? "grid-cols-2 divide-x divide-white/10" : "grid-cols-1"} overflow-hidden`}>
                      {ruleMode !== "preview" && (
                        <textarea
                          value={ruleContent}
                          onChange={(e) => setRuleContent(e.target.value)}
                          className="w-full h-full p-4 bg-[#09080d] text-xs font-mono text-zinc-200 focus:outline-none resize-none"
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

          {tab === "memory" && (
            <div className="space-y-4 max-w-5xl">
              <div className="p-4 rounded-2xl t3-panel space-y-2.5">
                <div className="flex gap-2">
                  <input
                    value={memTitle}
                    onChange={(e) => setMemTitle(e.target.value)}
                    placeholder="Memory title"
                    className="px-3 py-1.5 rounded-lg bg-[#09080d] border border-white/10 text-xs flex-1"
                  />
                  <input
                    value={memTags}
                    onChange={(e) => setMemTags(e.target.value)}
                    placeholder="Tags (comma-separated)"
                    className="px-3 py-1.5 rounded-lg bg-[#09080d] border border-white/10 text-xs flex-1"
                  />
                </div>
                <textarea
                  value={memBody}
                  onChange={(e) => setMemBody(e.target.value)}
                  placeholder="Fact, preference, or project context to remember across all AI tools..."
                  className="w-full px-3 py-2 rounded-lg bg-[#09080d] border border-white/10 text-xs min-h-20"
                />
                <div className="flex justify-between items-center">
                  <input
                    value={memSearch}
                    onChange={(e) => setMemSearch(e.target.value)}
                    placeholder="Search memories..."
                    className="px-3 py-1.5 rounded-lg bg-[#09080d] border border-white/10 text-xs w-64"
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
                    className="px-3.5 py-1.5 rounded-lg bg-violet-600 hover:bg-violet-500 text-white text-xs font-semibold cursor-pointer"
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
                    <div
                      key={m.id}
                      className="p-4 rounded-2xl t3-panel flex items-start justify-between gap-4"
                    >
                      <div>
                        <div className="text-sm font-semibold flex items-center gap-2">
                          {m.title}
                          {m.tags.map((t) => (
                            <span
                              key={t}
                              className="text-[10px] px-2 py-0.5 rounded-full bg-violet-500/15 border border-violet-500/25 text-violet-300"
                            >
                              {t}
                            </span>
                          ))}
                        </div>
                        <p className="text-xs text-zinc-300 mt-1">{m.content}</p>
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
            <div className="space-y-4 max-w-5xl">
              <div className="p-4 rounded-2xl t3-panel flex gap-2">
                <input
                  value={profName}
                  onChange={(e) => setProfName(e.target.value)}
                  placeholder="Profile name (e.g. work)"
                  className="px-3 py-1.5 rounded-lg bg-[#09080d] border border-white/10 text-xs flex-1"
                />
                <input
                  value={profDesc}
                  onChange={(e) => setProfDesc(e.target.value)}
                  placeholder="Description"
                  className="px-3 py-1.5 rounded-lg bg-[#09080d] border border-white/10 text-xs flex-1"
                />
                <button
                  onClick={async () => {
                    if (!profName.trim()) return;
                    await api.createProfile(profName.trim(), profDesc.trim() || null);
                    setProfName("");
                    setProfDesc("");
                    refresh();
                  }}
                  className="px-3.5 py-1.5 rounded-lg bg-violet-600 hover:bg-violet-500 text-white text-xs font-semibold cursor-pointer"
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
                    <div key={p.name} className="p-4 rounded-2xl t3-panel space-y-3">
                      <div className="flex items-center justify-between">
                        <div>
                          <div className="text-sm font-semibold flex items-center gap-2">
                            {p.name}
                            {status?.active_profile === p.name && (
                              <span className="text-[10px] px-2 py-0.5 rounded-full bg-emerald-500/15 text-emerald-300 border border-emerald-500/30">
                                active
                              </span>
                            )}
                          </div>
                          {p.description && (
                            <div className="text-xs text-zinc-400 mt-0.5">{p.description}</div>
                          )}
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
                              notify(`Saved scope for profile '${p.name}'`);
                              refresh();
                            }}
                            className="px-3 py-1.5 rounded-lg bg-white/5 hover:bg-white/10 border border-white/10 text-xs font-medium cursor-pointer"
                          >
                            Save Scope
                          </button>
                          {status?.active_profile !== p.name && (
                            <button
                              onClick={async () => {
                                await api.setActiveProfile(p.name);
                                notify(`Switched to profile '${p.name}'`);
                                refresh();
                              }}
                              className="px-3 py-1.5 rounded-lg bg-violet-600 hover:bg-violet-500 text-white text-xs font-semibold cursor-pointer"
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
                            <div className="text-[10px] text-zinc-500 uppercase tracking-wider">
                              {lbl}
                            </div>
                            <input
                              value={draft[field]}
                              onChange={(e) =>
                                setProfileDrafts((prev) => ({
                                  ...prev,
                                  [p.name]: { ...draft, [field]: e.target.value },
                                }))
                              }
                              className="w-full px-2.5 py-1.5 rounded-lg bg-[#09080d] border border-white/10 text-xs font-mono"
                            />
                          </div>
                        ))}
                      </div>
                    </div>
                  );
                })}
              </div>
            </div>
          )}

          {tab === "secrets" && (
            <div className="space-y-4 max-w-4xl">
              <div className="p-4 rounded-2xl t3-panel flex gap-2">
                <input
                  value={secKey}
                  onChange={(e) => setSecKey(e.target.value)}
                  placeholder="Key (e.g. GITHUB_TOKEN)"
                  className="px-3 py-1.5 rounded-lg bg-[#09080d] border border-white/10 text-xs flex-1"
                />
                <input
                  type="password"
                  value={secVal}
                  onChange={(e) => setSecVal(e.target.value)}
                  placeholder="Secret value"
                  className="px-3 py-1.5 rounded-lg bg-[#09080d] border border-white/10 text-xs flex-1"
                />
                <button
                  onClick={async () => {
                    if (!secKey.trim() || !secVal) return;
                    await api.saveSecret(secKey.trim(), secVal);
                    setSecKey("");
                    setSecVal("");
                    notify("Stored secret in OS keyring");
                    refresh();
                  }}
                  className="px-3.5 py-1.5 rounded-lg bg-violet-600 hover:bg-violet-500 text-white text-xs font-semibold cursor-pointer"
                >
                  Save Secret
                </button>
              </div>
              <div className="space-y-2">
                {secrets.map((k) => {
                  const ref = `\${secret:${k}}`;
                  return (
                    <div
                      key={k}
                      className="p-3.5 rounded-2xl t3-panel flex items-center justify-between"
                    >
                      <div>
                        <div className="text-sm font-semibold">{k}</div>
                        <div className="text-xs font-mono text-violet-300">{ref}</div>
                      </div>
                      <div className="flex items-center gap-1.5">
                        <button
                          onClick={() => {
                            navigator.clipboard?.writeText(ref);
                            notify(`Copied ${ref}`);
                          }}
                          className="p-1.5 rounded-lg bg-white/5 hover:bg-white/10 text-zinc-300 cursor-pointer"
                          title="Copy reference"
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
            </div>
          )}

          {tab === "snapshots" && (
            <div className="space-y-4 max-w-4xl">
              <div className="p-4 rounded-2xl t3-panel space-y-3">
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
                        className="px-3 py-1.5 rounded-lg bg-white/5 hover:bg-white/10 border border-white/10 text-xs font-medium cursor-pointer"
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
                        className="px-3 py-1.5 rounded-lg bg-violet-600 hover:bg-violet-500 text-white text-xs font-semibold cursor-pointer"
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
                    className="px-3 py-1.5 rounded-lg bg-[#09080d] border border-white/10 text-xs font-mono flex-1"
                  />
                  <button
                    onClick={async () => {
                      if (!backupRemote.trim()) return;
                      await api.backupInit(backupRemote.trim());
                      notify("Configured Git backup remote", "backup", "ok");
                      refresh();
                    }}
                    className="px-3 py-1.5 rounded-lg bg-white/5 hover:bg-white/10 border border-white/10 text-xs font-medium cursor-pointer"
                  >
                    {backupStatus?.initialized ? "Update Remote" : "Init Backup"}
                  </button>
                </div>
              </div>

              {snapshots.length === 0 ? (
                <div className="p-10 text-center text-xs text-zinc-500 border border-white/10 rounded-2xl t3-panel">
                  No sync snapshots yet. A snapshot is automatically saved before every Sync.
                </div>
              ) : (
                snapshots.map((sn) => (
                  <div
                    key={sn.id}
                    className="p-4 rounded-2xl t3-panel flex items-center justify-between"
                  >
                    <div>
                      <div className="text-sm font-semibold font-mono text-violet-300">
                        {sn.id}
                      </div>
                      <div className="text-xs text-zinc-400 mt-0.5">
                        Profile: {sn.profile_name} · {sn.file_count} file(s) · {sn.created_at}
                      </div>
                    </div>
                    <button
                      onClick={async () => {
                        const restored = await api.rollbackSnapshot(sn.id);
                        notify(`Rolled back ${restored} file(s) from snapshot '${sn.id}'`);
                        refresh();
                      }}
                      className="px-3 py-1.5 rounded-lg bg-white/5 hover:bg-white/10 border border-white/10 text-xs font-medium flex items-center gap-1.5 cursor-pointer"
                    >
                      <RotateCcw className="w-3.5 h-3.5 text-violet-300" /> Rollback
                    </button>
                  </div>
                ))
              )}
            </div>
          )}

          {tab === "doctor" && (
            <div className="space-y-2 max-w-4xl">
              {doctorChecks.map((c, i) => (
                <div
                  key={i}
                  className="p-3.5 rounded-2xl t3-panel flex items-center justify-between"
                >
                  <div>
                    <div className="text-sm font-semibold">
                      [{c.category}] {c.name}
                    </div>
                    <div className="text-xs text-zinc-400 mt-0.5">{c.detail}</div>
                  </div>
                  <span
                    className={`inline-flex items-center gap-1 text-xs px-2.5 py-0.5 rounded-full border ${
                      c.ok
                        ? "text-emerald-300 border-emerald-500/30 bg-emerald-500/10"
                        : "text-amber-300 border-amber-500/30 bg-amber-500/10"
                    }`}
                  >
                    <CheckCircle2 className="w-3 h-3" /> {c.ok ? "OK" : "Check"}
                  </span>
                </div>
              ))}
            </div>
          )}
        </div>

        <ActivityConsole
          open={consoleOpen}
          onToggle={() => setConsoleOpen((v) => !v)}
          logs={logs}
          onClear={() => setLogs([])}
        />
      </main>

      {toast && (
        <div className="fixed bottom-12 right-5 z-50 px-4 py-2.5 rounded-xl bg-[#161321] border border-violet-500/40 text-violet-100 text-xs shadow-[0_10px_40px_rgba(0,0,0,0.6)] flex items-center gap-3">
          <span>{toast}</span>
          <button onClick={() => setToast(null)} className="text-violet-400 hover:text-white cursor-pointer">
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
