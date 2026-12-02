import { useCallback, useEffect, useMemo, useState } from "react";
import {
  Bot,
  Box,
  Brain,
  CheckCircle2,
  Cpu,
  Download,
  Eye,
  FileText,
  FolderGit2,
  History,
  KeyRound,
  Layers,
  Play,
  Plus,
  RefreshCw,
  RotateCcw,
  Search,
  Sliders,
  Sparkles,
  Stethoscope,
  Trash2,
  Wrench,
} from "lucide-react";
import { api } from "./api";
import { CommandPalette, type PaletteItem } from "./components/CommandPalette";
import { DiffDrawer } from "./components/DiffDrawer";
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

const NAV_ITEMS: { id: TabId; label: string; icon: React.ReactNode }[] = [
  { id: "overview", label: "Overview", icon: <Box className="w-4 h-4" /> },
  { id: "agents", label: "Agent Tools", icon: <Bot className="w-4 h-4" /> },
  { id: "mcps", label: "MCPs & Matrix", icon: <Cpu className="w-4 h-4" /> },
  { id: "skills", label: "Skills", icon: <Sparkles className="w-4 h-4" /> },
  { id: "rules", label: "Rules", icon: <FileText className="w-4 h-4" /> },
  { id: "memory", label: "Memory", icon: <Brain className="w-4 h-4" /> },
  { id: "profiles", label: "Profiles", icon: <Sliders className="w-4 h-4" /> },
  { id: "secrets", label: "Secrets", icon: <KeyRound className="w-4 h-4" /> },
  { id: "snapshots", label: "Snapshots", icon: <History className="w-4 h-4" /> },
  { id: "doctor", label: "Doctor", icon: <Stethoscope className="w-4 h-4" /> },
];

export default function App() {
  const [tab, setTab] = useState<TabId>("overview");
  const [status, setStatus] = useState<StatusDto | null>(null);
  const [agents, setAgents] = useState<AgentStatus[]>([]);
  const [mcps, setMcps] = useState<Record<string, McpServer>>({});
  const [probes, setProbes] = useState<Record<string, ProbeResult>>({});
  const [skills, setSkills] = useState<SkillEntry[]>([]);
  const [rules, setRules] = useState<RuleEntry[]>([]);
  const [memories, setMemories] = useState<MemoryEntry[]>([]);
  const [profiles, setProfiles] = useState<Profile[]>([]);
  const [secrets, setSecrets] = useState<string[]>([]);
  const [snapshots, setSnapshots] = useState<SnapshotInfo[]>([]);
  const [workspaces, setWorkspaces] = useState<string[]>([]);
  const [activeWorkspace, setActiveWorkspace] = useState<string | null>(null);
  const [newWorkspacePath, setNewWorkspacePath] = useState("");
  const [doctorChecks, setDoctorChecks] = useState<DoctorDto[]>([]);

  // Custom target form
  const [ctId, setCtId] = useState("");
  const [ctName, setCtName] = useState("");
  const [ctPath, setCtPath] = useState("");
  const [ctFormat, setCtFormat] = useState<"standard-json" | "opencode-json" | "codex-toml">("standard-json");
  const [ctSkills, setCtSkills] = useState("");
  const [ctInstr, setCtInstr] = useState("");

  const [paletteOpen, setPaletteOpen] = useState(false);
  const [diffOpen, setDiffOpen] = useState(false);
  const [diffs, setDiffs] = useState<FileDiff[]>([]);
  const [toast, setToast] = useState<string | null>(null);

  // Sub-states
  const [mcpView, setMcpView] = useState<"list" | "matrix">("list");
  const [selectedSkill, setSelectedSkill] = useState<string | null>(null);
  const [skillContent, setSkillContent] = useState("");
  const [selectedRule, setSelectedRule] = useState<string | null>(null);
  const [ruleContent, setRuleContent] = useState("");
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

  const notify = useCallback((msg: string) => {
    setToast(msg);
    setTimeout(() => setToast((cur) => (cur === msg ? null : cur)), 4200);
  }, []);

  const refresh = useCallback(async () => {
    try {
      const s = await api.getStatus(activeWorkspace);
      setStatus(s);
      if (!s.initialized) return;
      const [ag, m, sk, ru, me, pr, se, sn, ws] = await Promise.all([
        api.getAgents(),
        api.listMcps(),
        api.listSkills(),
        api.listRules(),
        api.listMemories(),
        api.listProfiles(),
        api.listSecrets(),
        api.listSnapshots(),
        api.listWorkspaces(),
      ]);
      setAgents(ag);
      setMcps(m);
      setSkills(sk);
      setRules(ru);
      setMemories(me);
      setProfiles(pr);
      setSecrets(se);
      setSnapshots(sn);
      setWorkspaces(ws);
    } catch (e) {
      notify(String(e));
    }
  }, [notify, activeWorkspace]);

  useEffect(() => {
    refresh();
  }, [refresh]);

  useEffect(() => {
    const onKey = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setPaletteOpen((v) => !v);
      }
    };
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  }, []);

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
    try {
      const res = await api.syncNow(false, activeWorkspace);
      notify(`Synced profile '${res.profile_name}' across ${res.targets.length} agent(s)`);
      setDiffOpen(false);
      refresh();
    } catch (e) {
      notify(String(e));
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

  const paletteItems: PaletteItem[] = useMemo(() => {
    const nav = NAV_ITEMS.map((n) => ({
      id: `nav-${n.id}`,
      label: `Go to ${n.label}`,
      group: "Navigate",
      onSelect: () => setTab(n.id),
    }));
    const actions: PaletteItem[] = [
      { id: "act-sync", label: "Sync All Agents", hint: "Apply", group: "Actions", onSelect: handleSync },
      { id: "act-diff", label: "Preview Sync Diff", hint: "Dry Run", group: "Actions", onSelect: handlePreviewDiff },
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

  if (status && !status.initialized) {
    return (
      <div className="h-screen bg-zinc-950 text-zinc-100 flex items-center justify-center p-6">
        <div className="max-w-md w-full bg-zinc-900 border border-zinc-800 rounded-2xl p-6 space-y-4">
          <div className="flex items-center gap-2.5">
            <span className="w-3 h-3 rounded-full bg-sky-400 shadow-[0_0_12px_#38bdf8]" />
            <h1 className="text-lg font-semibold">Welcome to SpecBox</h1>
          </div>
          <p className="text-sm text-zinc-400">
            Initialize your canonical store at{" "}
            <code className="text-zinc-200 font-mono text-xs">{status.store_path}</code>{" "}
            to manage MCPs, skills, configs, memory, and AI agents in one place.
          </p>
          <button
            onClick={async () => {
              await api.initStore();
              notify("Initialized ~/.specbox");
              refresh();
            }}
            className="w-full py-2.5 rounded-xl bg-sky-500 hover:bg-sky-400 text-zinc-950 font-semibold text-sm cursor-pointer"
          >
            Initialize SpecBox
          </button>
        </div>
      </div>
    );
  }

  return (
    <div className="h-screen flex bg-zinc-950 text-zinc-100 overflow-hidden">
      {/* Sidebar */}
      <aside className="w-60 bg-zinc-900/70 border-r border-zinc-800/80 flex flex-col p-3">
        <div className="flex items-center justify-between px-2.5 py-2 mb-3">
          <div className="flex items-center gap-2.5">
            <span className="w-2.5 h-2.5 rounded-full bg-sky-400 shadow-[0_0_10px_#38bdf8]" />
            <span className="font-bold tracking-tight text-base">SpecBox</span>
          </div>
          <span className="text-[10px] font-mono px-1.5 py-0.5 rounded bg-zinc-800 text-zinc-400">
            v0.1
          </span>
        </div>

        <button
          onClick={() => setPaletteOpen(true)}
          className="mb-3 mx-1 px-3 py-1.5 rounded-lg bg-zinc-950 border border-zinc-800 hover:border-zinc-700 text-xs text-zinc-400 flex items-center justify-between cursor-pointer"
        >
          <span className="flex items-center gap-2">
            <Search className="w-3.5 h-3.5" /> Command...
          </span>
          <kbd className="text-[10px] px-1 py-0.5 rounded bg-zinc-800 text-zinc-400">
            Ctrl+K
          </kbd>
        </button>

        <nav className="flex-1 space-y-0.5 overflow-y-auto">
          {NAV_ITEMS.map((item) => (
            <button
              key={item.id}
              onClick={() => setTab(item.id)}
              className={`w-full flex items-center gap-2.5 px-3 py-2 rounded-lg text-sm transition-colors cursor-pointer ${
                tab === item.id
                  ? "bg-sky-500/15 text-sky-300 font-medium"
                  : "text-zinc-400 hover:text-zinc-100 hover:bg-zinc-800/60"
              }`}
            >
              {item.icon}
              <span>{item.label}</span>
            </button>
          ))}
        </nav>

        <div className="pt-3 border-t border-zinc-800/80 space-y-2">
          <button
            onClick={handleImport}
            className="w-full py-2 px-3 rounded-lg bg-zinc-800 hover:bg-zinc-700 text-xs font-medium flex items-center justify-center gap-2 cursor-pointer"
          >
            <Download className="w-3.5 h-3.5" /> Import Existing
          </button>
          <button
            onClick={handleSync}
            className="w-full py-2 px-3 rounded-lg bg-sky-500 hover:bg-sky-400 text-zinc-950 text-xs font-semibold flex items-center justify-center gap-2 cursor-pointer"
          >
            <RefreshCw className="w-3.5 h-3.5" /> Sync All Agents
          </button>
        </div>
      </aside>

      {/* Main Content */}
      <main className="flex-1 flex flex-col min-w-0 overflow-hidden">
        <header className="h-14 px-6 border-b border-zinc-800/80 bg-zinc-900/40 flex items-center justify-between shrink-0">
          <div className="flex items-center gap-3">
            <h1 className="text-sm font-semibold text-zinc-100">
              {NAV_ITEMS.find((n) => n.id === tab)?.label}
            </h1>
            {status && (
              <span className="text-xs px-2.5 py-0.5 rounded-full bg-zinc-800 border border-zinc-700 text-sky-300">
                profile: {status.active_profile}
              </span>
            )}
          </div>
          <div className="flex items-center gap-2">
            <div className="flex items-center gap-1.5 bg-zinc-950 border border-zinc-800 rounded-lg px-2 py-1">
              <FolderGit2 className="w-3.5 h-3.5 text-zinc-400" />
              <select
                value={activeWorkspace ?? ""}
                onChange={(e) => setActiveWorkspace(e.target.value || null)}
                className="bg-transparent text-xs text-zinc-200 focus:outline-none cursor-pointer max-w-48"
              >
                <option value="" className="bg-zinc-900">Global (~/.specbox)</option>
                {workspaces.map((w) => (
                  <option key={w} value={w} className="bg-zinc-900">
                    {w}
                  </option>
                ))}
              </select>
            </div>
            <button
              onClick={handlePreviewDiff}
              className="px-3 py-1.5 rounded-lg bg-zinc-800 hover:bg-zinc-700 text-xs font-medium flex items-center gap-1.5 cursor-pointer"
            >
              <Eye className="w-3.5 h-3.5" /> Preview Diff
            </button>
          </div>
        </header>

        {toast && (
          <div className="mx-6 mt-3 px-4 py-2 rounded-lg bg-sky-500/10 border border-sky-500/40 text-sky-200 text-xs flex items-center justify-between">
            <span>{toast}</span>
            <button onClick={() => setToast(null)} className="text-sky-400 hover:text-sky-200">
              ×
            </button>
          </div>
        )}

        <div className="flex-1 overflow-y-auto p-6">
          {tab === "overview" && status && (
            <div className="space-y-6">
              <div className="grid grid-cols-2 lg:grid-cols-4 gap-4">
                {[
                  ["Active MCPs", status.mcp_count, "mcps" as TabId],
                  ["Active Skills", status.skill_count, "skills" as TabId],
                  ["Active Rules", status.rule_count, "rules" as TabId],
                  ["Memory Entries", status.memory_count, "memory" as TabId],
                ].map(([label, val, targetTab]) => (
                  <button
                    key={String(label)}
                    onClick={() => setTab(targetTab as TabId)}
                    className="text-left p-4 rounded-xl bg-zinc-900/70 border border-zinc-800 hover:border-zinc-700 transition-colors cursor-pointer"
                  >
                    <div className="text-xs uppercase tracking-wider text-zinc-400">
                      {label}
                    </div>
                    <div className="text-3xl font-bold mt-1.5">{val}</div>
                  </button>
                ))}
              </div>

              <div className="p-5 rounded-xl bg-zinc-900/60 border border-zinc-800 space-y-3">
                <div className="text-sm font-semibold">Pinned Project Workspaces</div>
                <div className="flex gap-2">
                  <input
                    value={newWorkspacePath}
                    onChange={(e) => setNewWorkspacePath(e.target.value)}
                    placeholder="Project folder path (e.g. D:\MyProject)"
                    className="px-3 py-1.5 rounded-lg bg-zinc-950 border border-zinc-800 text-xs flex-1"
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
                    className="px-3 py-1.5 rounded-lg bg-sky-500 text-zinc-950 text-xs font-semibold cursor-pointer"
                  >
                    Pin Workspace
                  </button>
                </div>
                {workspaces.length > 0 && (
                  <div className="space-y-1.5">
                    {workspaces.map((w) => (
                      <div
                        key={w}
                        className="flex items-center justify-between px-3 py-2 rounded-lg bg-zinc-950 border border-zinc-800 text-xs font-mono"
                      >
                        <button
                          onClick={() => setActiveWorkspace(w)}
                          className={`text-left cursor-pointer ${
                            activeWorkspace === w ? "text-sky-300 font-semibold" : "text-zinc-300"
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

              <div className="p-5 rounded-xl bg-zinc-900/60 border border-zinc-800 space-y-2">
                <div className="text-sm font-semibold">Control Plane Status</div>
                <div className="text-xs text-zinc-400 font-mono">
                  Store: {status.store_path}
                </div>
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
            <div className="space-y-4">
              <div className="p-4 rounded-xl bg-zinc-900/60 border border-zinc-800 space-y-2">
                <div className="text-xs font-semibold text-zinc-300">Add Custom Agent Adapter</div>
                <div className="flex flex-wrap gap-2">
                  <input
                    value={ctId}
                    onChange={(e) => setCtId(e.target.value)}
                    placeholder="ID (e.g. zed)"
                    className="px-2.5 py-1.5 rounded-lg bg-zinc-950 border border-zinc-800 text-xs w-28"
                  />
                  <input
                    value={ctName}
                    onChange={(e) => setCtName(e.target.value)}
                    placeholder="Display Name (e.g. Zed AI)"
                    className="px-2.5 py-1.5 rounded-lg bg-zinc-950 border border-zinc-800 text-xs flex-1 min-w-32"
                  />
                  <input
                    value={ctPath}
                    onChange={(e) => setCtPath(e.target.value)}
                    placeholder="MCP Config Path"
                    className="px-2.5 py-1.5 rounded-lg bg-zinc-950 border border-zinc-800 text-xs flex-1 min-w-44"
                  />
                  <select
                    value={ctFormat}
                    onChange={(e) => setCtFormat(e.target.value as typeof ctFormat)}
                    className="px-2.5 py-1.5 rounded-lg bg-zinc-950 border border-zinc-800 text-xs"
                  >
                    <option value="standard-json">Standard JSON (mcpServers)</option>
                    <option value="opencode-json">OpenCode JSON (mcp)</option>
                    <option value="codex-toml">Codex TOML (mcp_servers)</option>
                  </select>
                  <input
                    value={ctSkills}
                    onChange={(e) => setCtSkills(e.target.value)}
                    placeholder="Skills Dir (opt)"
                    className="px-2.5 py-1.5 rounded-lg bg-zinc-950 border border-zinc-800 text-xs flex-1 min-w-32"
                  />
                  <input
                    value={ctInstr}
                    onChange={(e) => setCtInstr(e.target.value)}
                    placeholder="Instructions MD (opt)"
                    className="px-2.5 py-1.5 rounded-lg bg-zinc-950 border border-zinc-800 text-xs flex-1 min-w-32"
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
                    className="px-3 py-1.5 rounded-lg bg-sky-500 text-zinc-950 text-xs font-semibold cursor-pointer"
                  >
                    Add Agent
                  </button>
                </div>
              </div>

              <div className="grid grid-cols-1 md:grid-cols-2 gap-4">
                {agents.map((a) => (
                  <div
                    key={a.id}
                    className="p-4 rounded-xl bg-zinc-900/60 border border-zinc-800 flex flex-col justify-between gap-3"
                  >
                    <div className="flex items-start justify-between gap-2">
                      <div className="min-w-0">
                        <div className="font-semibold text-sm flex items-center gap-2 flex-wrap">
                          {a.display_name}
                          {a.is_custom && (
                            <span className="text-[10px] px-2 py-0.5 rounded-full border border-sky-500/30 text-sky-300 bg-sky-500/10">
                              custom
                            </span>
                          )}
                          <span
                            className={`text-[10px] px-2 py-0.5 rounded-full border ${
                              a.detected
                                ? "text-emerald-300 border-emerald-500/30 bg-emerald-500/10"
                                : "text-zinc-400 border-zinc-700 bg-zinc-800"
                            }`}
                          >
                            {a.detected ? "detected" : "not found"}
                          </span>
                          {a.cli_installed !== null && a.cli_installed !== undefined && (
                            <span className="text-[10px] px-2 py-0.5 rounded-full border border-zinc-700 text-zinc-300">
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
                            if (a.is_custom) {
                              await api.setCustomTargetEnabled(a.id, !a.enabled);
                            } else {
                              await api.setTargetEnabled(a.id as TargetId, !a.enabled);
                            }
                            refresh();
                          }}
                          className={`px-3 py-1 rounded-lg text-xs font-medium cursor-pointer ${
                            a.enabled
                              ? "bg-sky-500/15 text-sky-300 border border-sky-500/30"
                              : "bg-zinc-800 text-zinc-400"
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
            </div>
          )}

          {tab === "mcps" && (
            <div className="space-y-4">
              <div className="flex items-center justify-between">
                <div className="flex gap-1 p-1 rounded-lg bg-zinc-900 border border-zinc-800">
                  <button
                    onClick={() => setMcpView("list")}
                    className={`px-3 py-1 rounded-md text-xs font-medium cursor-pointer ${
                      mcpView === "list" ? "bg-zinc-800 text-zinc-100" : "text-zinc-400"
                    }`}
                  >
                    Servers & Tools
                  </button>
                  <button
                    onClick={() => setMcpView("matrix")}
                    className={`px-3 py-1 rounded-md text-xs font-medium flex items-center gap-1.5 cursor-pointer ${
                      mcpView === "matrix" ? "bg-zinc-800 text-zinc-100" : "text-zinc-400"
                    }`}
                  >
                    <Layers className="w-3.5 h-3.5" /> Agent Matrix
                  </button>
                </div>
              </div>

              <div className="p-4 rounded-xl bg-zinc-900/60 border border-zinc-800 flex flex-wrap gap-2">
                <input
                  value={mcpName}
                  onChange={(e) => setMcpName(e.target.value)}
                  placeholder="Name (e.g. github)"
                  className="px-3 py-1.5 rounded-lg bg-zinc-950 border border-zinc-800 text-xs flex-1 min-w-32"
                />
                <input
                  value={mcpCmd}
                  onChange={(e) => setMcpCmd(e.target.value)}
                  placeholder="Command (e.g. npx)"
                  className="px-3 py-1.5 rounded-lg bg-zinc-950 border border-zinc-800 text-xs flex-1 min-w-32"
                />
                <input
                  value={mcpArgs}
                  onChange={(e) => setMcpArgs(e.target.value)}
                  placeholder="Args (space-separated)"
                  className="px-3 py-1.5 rounded-lg bg-zinc-950 border border-zinc-800 text-xs flex-1 min-w-40"
                />
                <input
                  value={mcpUrl}
                  onChange={(e) => setMcpUrl(e.target.value)}
                  placeholder="Or Remote URL"
                  className="px-3 py-1.5 rounded-lg bg-zinc-950 border border-zinc-800 text-xs flex-1 min-w-40"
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
                  className="px-3 py-1.5 rounded-lg bg-sky-500 hover:bg-sky-400 text-zinc-950 text-xs font-semibold flex items-center gap-1 cursor-pointer"
                >
                  <Plus className="w-3.5 h-3.5" /> Add MCP
                </button>
              </div>

              {mcpView === "list" ? (
                <div className="space-y-2.5">
                  {Object.entries(mcps).map(([name, srv]) => {
                    const probe = probes[name];
                    return (
                      <div
                        key={name}
                        className="p-4 rounded-xl bg-zinc-900/60 border border-zinc-800 space-y-2.5"
                      >
                        <div className="flex items-center justify-between gap-4">
                          <div className="min-w-0">
                            <div className="text-sm font-semibold flex items-center gap-2">
                              {name}
                              <span
                                className={`text-[10px] px-2 py-0.5 rounded-full border ${
                                  srv.enabled
                                    ? "text-emerald-300 border-emerald-500/30 bg-emerald-500/10"
                                    : "text-zinc-400 border-zinc-700"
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
                              onClick={async () => {
                                notify(`Probing '${name}'...`);
                                const res = await api.checkMcp(name);
                                setProbes((p) => ({ ...p, [name]: res }));
                                notify(`${res.ok ? "✓" : "✗"} ${res.name} (${res.latency_ms}ms): ${res.detail}`);
                              }}
                              className="px-2.5 py-1 rounded-lg bg-zinc-800 hover:bg-zinc-700 text-xs flex items-center gap-1 cursor-pointer"
                            >
                              <Play className="w-3 h-3" /> Probe
                            </button>
                            <button
                              onClick={async () => {
                                await api.setMcpEnabled(name, !srv.enabled);
                                refresh();
                              }}
                              className="px-2.5 py-1 rounded-lg bg-zinc-800 hover:bg-zinc-700 text-xs cursor-pointer"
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
                          <div className="pt-2 border-t border-zinc-800/80 text-xs">
                            <div className={probe.ok ? "text-emerald-400" : "text-rose-400"}>
                              {probe.detail} ({probe.latency_ms}ms)
                            </div>
                            {probe.tools.length > 0 && (
                              <div className="flex flex-wrap gap-1.5 mt-2">
                                {probe.tools.map((t) => (
                                  <span
                                    key={t.name}
                                    title={t.description || ""}
                                    className="inline-flex items-center gap-1 px-2 py-0.5 rounded bg-zinc-950 border border-zinc-800 text-[11px] font-mono text-sky-300"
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
              ) : (
                <div className="overflow-x-auto border border-zinc-800 rounded-xl bg-zinc-900/40">
                  <table className="w-full text-xs">
                    <thead>
                      <tr className="border-b border-zinc-800 text-zinc-400">
                        <th className="text-left p-3 font-medium">MCP Server</th>
                        {agents.filter((a) => !a.is_custom).map((a) => (
                          <th key={a.id} className="p-3 font-medium text-center">
                            {a.display_name}
                          </th>
                        ))}
                      </tr>
                    </thead>
                    <tbody className="divide-y divide-zinc-800/80">
                      {Object.entries(mcps).map(([name, srv]) => (
                        <tr key={name} className="hover:bg-zinc-900/60">
                          <td className="p-3 font-semibold">{name}</td>
                          {agents.filter((a) => !a.is_custom).map((a) => {
                            const active = !srv.targets || srv.targets.includes(a.id as TargetId);
                            return (
                              <td key={a.id} className="p-3 text-center">
                                <input
                                  type="checkbox"
                                  checked={active}
                                  onChange={() => toggleMcpTarget(name, a.id as TargetId)}
                                  className="accent-sky-400 cursor-pointer"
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
              <div className="lg:col-span-5 space-y-3">
                <div className="p-3.5 rounded-xl bg-zinc-900/60 border border-zinc-800 space-y-2">
                  <div className="text-xs font-semibold text-zinc-300">New Skill</div>
                  <div className="flex gap-2">
                    <input
                      value={newSkillName}
                      onChange={(e) => setNewSkillName(e.target.value)}
                      placeholder="Name"
                      className="px-2.5 py-1.5 rounded-lg bg-zinc-950 border border-zinc-800 text-xs flex-1"
                    />
                    <input
                      value={newSkillDesc}
                      onChange={(e) => setNewSkillDesc(e.target.value)}
                      placeholder="Description"
                      className="px-2.5 py-1.5 rounded-lg bg-zinc-950 border border-zinc-800 text-xs flex-1"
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
                      className="px-3 py-1.5 rounded-lg bg-sky-500 text-zinc-950 text-xs font-semibold cursor-pointer"
                    >
                      Create
                    </button>
                  </div>
                  <div className="flex gap-2 pt-1">
                    <input
                      value={gitSkillUrl}
                      onChange={(e) => setGitSkillUrl(e.target.value)}
                      placeholder="Install from Git URL..."
                      className="px-2.5 py-1.5 rounded-lg bg-zinc-950 border border-zinc-800 text-xs flex-1"
                    />
                    <input
                      value={gitSkillPath}
                      onChange={(e) => setGitSkillPath(e.target.value)}
                      placeholder="Subpath (opt)"
                      className="px-2.5 py-1.5 rounded-lg bg-zinc-950 border border-zinc-800 text-xs w-28"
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
                        notify(`Installed skill '${installed}'`);
                        refresh();
                      }}
                      className="px-3 py-1.5 rounded-lg bg-zinc-800 hover:bg-zinc-700 text-xs font-medium cursor-pointer"
                    >
                      Install
                    </button>
                  </div>
                </div>

                <div className="space-y-1.5">
                  {skills.map((s) => (
                    <div
                      key={s.name}
                      onClick={() => setSelectedSkill(s.name)}
                      className={`p-3 rounded-xl border cursor-pointer flex items-center justify-between ${
                        selectedSkill === s.name
                          ? "bg-sky-500/10 border-sky-500/40"
                          : "bg-zinc-900/50 border-zinc-800 hover:border-zinc-700"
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
                          className="px-2 py-1 rounded bg-zinc-800 text-[11px] cursor-pointer"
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

              <div className="lg:col-span-7 flex flex-col rounded-xl bg-zinc-900/60 border border-zinc-800 overflow-hidden min-h-[420px]">
                {selectedSkill ? (
                  <>
                    <div className="px-4 py-2.5 border-b border-zinc-800 flex items-center justify-between bg-zinc-900">
                      <span className="text-xs font-mono text-sky-300">
                        {selectedSkill}/SKILL.md
                      </span>
                      <button
                        onClick={async () => {
                          await api.writeSkillContent(selectedSkill, skillContent);
                          notify(`Saved ${selectedSkill}/SKILL.md`);
                          refresh();
                        }}
                        className="px-3 py-1 rounded-lg bg-sky-500 hover:bg-sky-400 text-zinc-950 text-xs font-semibold cursor-pointer"
                      >
                        Save SKILL.md
                      </button>
                    </div>
                    <textarea
                      value={skillContent}
                      onChange={(e) => setSkillContent(e.target.value)}
                      className="flex-1 p-4 bg-zinc-950 text-xs font-mono text-zinc-200 focus:outline-none resize-none"
                    />
                  </>
                ) : (
                  <div className="flex-1 flex items-center justify-center text-xs text-zinc-500">
                    Select a skill on the left to edit its SKILL.md
                  </div>
                )}
              </div>
            </div>
          )}

          {tab === "rules" && (
            <div className="grid grid-cols-1 lg:grid-cols-12 gap-4 h-full">
              <div className="lg:col-span-5 space-y-3">
                <div className="p-3.5 rounded-xl bg-zinc-900/60 border border-zinc-800 flex gap-2">
                  <input
                    value={newRuleName}
                    onChange={(e) => setNewRuleName(e.target.value)}
                    placeholder="New rule name (e.g. coding-style)"
                    className="px-2.5 py-1.5 rounded-lg bg-zinc-950 border border-zinc-800 text-xs flex-1"
                  />
                  <button
                    onClick={async () => {
                      if (!newRuleName.trim()) return;
                      await api.upsertRule(newRuleName.trim(), "# " + newRuleName.trim() + "\n");
                      setSelectedRule(newRuleName.trim());
                      setNewRuleName("");
                      refresh();
                    }}
                    className="px-3 py-1.5 rounded-lg bg-sky-500 text-zinc-950 text-xs font-semibold cursor-pointer"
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
                          ? "bg-sky-500/10 border-sky-500/40"
                          : "bg-zinc-900/50 border-zinc-800 hover:border-zinc-700"
                      }`}
                    >
                      <span className="text-sm font-medium">{r.name}</span>
                      <div className="flex items-center gap-1.5" onClick={(e) => e.stopPropagation()}>
                        <button
                          onClick={async () => {
                            await api.setRuleEnabled(r.name, !r.enabled);
                            refresh();
                          }}
                          className="px-2 py-1 rounded bg-zinc-800 text-[11px] cursor-pointer"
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

              <div className="lg:col-span-7 flex flex-col rounded-xl bg-zinc-900/60 border border-zinc-800 overflow-hidden min-h-[420px]">
                {selectedRule ? (
                  <>
                    <div className="px-4 py-2.5 border-b border-zinc-800 flex items-center justify-between bg-zinc-900">
                      <span className="text-xs font-mono text-sky-300">
                        rules/{selectedRule}.md
                      </span>
                      <button
                        onClick={async () => {
                          await api.upsertRule(selectedRule, ruleContent);
                          notify(`Saved rule '${selectedRule}'`);
                          refresh();
                        }}
                        className="px-3 py-1 rounded-lg bg-sky-500 hover:bg-sky-400 text-zinc-950 text-xs font-semibold cursor-pointer"
                      >
                        Save Rule
                      </button>
                    </div>
                    <textarea
                      value={ruleContent}
                      onChange={(e) => setRuleContent(e.target.value)}
                      className="flex-1 p-4 bg-zinc-950 text-xs font-mono text-zinc-200 focus:outline-none resize-none"
                    />
                  </>
                ) : (
                  <div className="flex-1 flex items-center justify-center text-xs text-zinc-500">
                    Select a rule on the left to edit its Markdown
                  </div>
                )}
              </div>
            </div>
          )}

          {tab === "memory" && (
            <div className="space-y-4">
              <div className="p-4 rounded-xl bg-zinc-900/60 border border-zinc-800 space-y-2.5">
                <div className="flex gap-2">
                  <input
                    value={memTitle}
                    onChange={(e) => setMemTitle(e.target.value)}
                    placeholder="Memory title"
                    className="px-3 py-1.5 rounded-lg bg-zinc-950 border border-zinc-800 text-xs flex-1"
                  />
                  <input
                    value={memTags}
                    onChange={(e) => setMemTags(e.target.value)}
                    placeholder="Tags (comma-separated)"
                    className="px-3 py-1.5 rounded-lg bg-zinc-950 border border-zinc-800 text-xs flex-1"
                  />
                </div>
                <textarea
                  value={memBody}
                  onChange={(e) => setMemBody(e.target.value)}
                  placeholder="Fact, preference, or project context to remember across all AI tools..."
                  className="w-full px-3 py-2 rounded-lg bg-zinc-950 border border-zinc-800 text-xs min-h-20"
                />
                <div className="flex justify-between items-center">
                  <input
                    value={memSearch}
                    onChange={(e) => setMemSearch(e.target.value)}
                    placeholder="Search memories..."
                    className="px-3 py-1.5 rounded-lg bg-zinc-950 border border-zinc-800 text-xs w-64"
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
                    className="px-3 py-1.5 rounded-lg bg-sky-500 text-zinc-950 text-xs font-semibold cursor-pointer"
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
                      className="p-4 rounded-xl bg-zinc-900/60 border border-zinc-800 flex items-start justify-between gap-4"
                    >
                      <div>
                        <div className="text-sm font-semibold flex items-center gap-2">
                          {m.title}
                          {m.tags.map((t) => (
                            <span
                              key={t}
                              className="text-[10px] px-2 py-0.5 rounded-full bg-zinc-800 text-sky-300"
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
            <div className="space-y-4">
              <div className="p-4 rounded-xl bg-zinc-900/60 border border-zinc-800 flex gap-2">
                <input
                  value={profName}
                  onChange={(e) => setProfName(e.target.value)}
                  placeholder="Profile name (e.g. work)"
                  className="px-3 py-1.5 rounded-lg bg-zinc-950 border border-zinc-800 text-xs flex-1"
                />
                <input
                  value={profDesc}
                  onChange={(e) => setProfDesc(e.target.value)}
                  placeholder="Description"
                  className="px-3 py-1.5 rounded-lg bg-zinc-950 border border-zinc-800 text-xs flex-1"
                />
                <button
                  onClick={async () => {
                    if (!profName.trim()) return;
                    await api.createProfile(profName.trim(), profDesc.trim() || null);
                    setProfName("");
                    setProfDesc("");
                    refresh();
                  }}
                  className="px-3 py-1.5 rounded-lg bg-sky-500 text-zinc-950 text-xs font-semibold cursor-pointer"
                >
                  Create Profile
                </button>
              </div>

              <div className="space-y-2.5">
                {profiles.map((p) => (
                  <div
                    key={p.name}
                    className="p-4 rounded-xl bg-zinc-900/60 border border-zinc-800 flex items-center justify-between"
                  >
                    <div>
                      <div className="text-sm font-semibold flex items-center gap-2">
                        {p.name}
                        {status?.active_profile === p.name && (
                          <span className="text-[10px] px-2 py-0.5 rounded-full bg-emerald-500/15 text-emerald-300 border border-emerald-500/30">
                            active
                          </span>
                        )}
                      </div>
                      <div className="text-xs text-zinc-400 mt-0.5">
                        MCPs: {p.mcps ? p.mcps.join(", ") : "*"} · Skills:{" "}
                        {p.skills ? p.skills.join(", ") : "*"} · Rules:{" "}
                        {p.rules ? p.rules.join(", ") : "*"}
                      </div>
                    </div>
                    {status?.active_profile !== p.name && (
                      <button
                        onClick={async () => {
                          await api.setActiveProfile(p.name);
                          notify(`Switched to profile '${p.name}'`);
                          refresh();
                        }}
                        className="px-3 py-1.5 rounded-lg bg-sky-500 text-zinc-950 text-xs font-semibold cursor-pointer"
                      >
                        Activate
                      </button>
                    )}
                  </div>
                ))}
              </div>
            </div>
          )}

          {tab === "secrets" && (
            <div className="space-y-4">
              <div className="p-4 rounded-xl bg-zinc-900/60 border border-zinc-800 flex gap-2">
                <input
                  value={secKey}
                  onChange={(e) => setSecKey(e.target.value)}
                  placeholder="Key (e.g. GITHUB_TOKEN)"
                  className="px-3 py-1.5 rounded-lg bg-zinc-950 border border-zinc-800 text-xs flex-1"
                />
                <input
                  type="password"
                  value={secVal}
                  onChange={(e) => setSecVal(e.target.value)}
                  placeholder="Secret value"
                  className="px-3 py-1.5 rounded-lg bg-zinc-950 border border-zinc-800 text-xs flex-1"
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
                  className="px-3 py-1.5 rounded-lg bg-sky-500 text-zinc-950 text-xs font-semibold cursor-pointer"
                >
                  Save Secret
                </button>
              </div>
              <div className="space-y-2">
                {secrets.map((k) => (
                  <div
                    key={k}
                    className="p-3.5 rounded-xl bg-zinc-900/60 border border-zinc-800 flex items-center justify-between"
                  >
                    <div>
                      <div className="text-sm font-semibold">{k}</div>
                      <div className="text-xs font-mono text-zinc-400">
                        {`\${secret:${k}}`}
                      </div>
                    </div>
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
                ))}
              </div>
            </div>
          )}

          {tab === "snapshots" && (
            <div className="space-y-2.5">
              {snapshots.length === 0 ? (
                <div className="p-8 text-center text-xs text-zinc-500 border border-zinc-800 rounded-xl">
                  No sync snapshots yet. A snapshot is automatically saved before every Sync.
                </div>
              ) : (
                snapshots.map((sn) => (
                  <div
                    key={sn.id}
                    className="p-4 rounded-xl bg-zinc-900/60 border border-zinc-800 flex items-center justify-between"
                  >
                    <div>
                      <div className="text-sm font-semibold font-mono text-sky-300">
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
                      className="px-3 py-1.5 rounded-lg bg-zinc-800 hover:bg-zinc-700 text-xs font-medium flex items-center gap-1.5 cursor-pointer"
                    >
                      <RotateCcw className="w-3.5 h-3.5" /> Rollback
                    </button>
                  </div>
                ))
              )}
            </div>
          )}

          {tab === "doctor" && (
            <div className="space-y-2">
              {doctorChecks.map((c, i) => (
                <div
                  key={i}
                  className="p-3.5 rounded-xl bg-zinc-900/60 border border-zinc-800 flex items-center justify-between"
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
      </main>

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
    </div>
  );
}
