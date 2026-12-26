import { useCallback, useEffect, useState } from "react";
import { Play, Plus, RefreshCw, Trash2, Pencil, Repeat, RotateCcw, Eraser, Copy, Download, Search, Square } from "lucide-react";
import { api } from "../api";
import type { AgentTask, ManagedAgent } from "../types";

export function AgenticManagerView({
  notify,
}: {
  notify: (msg: string, src: string, level?: "ok" | "warn" | "error" | "info") => void;
}) {
  const [subTab, setSubTab] = useState<"tasks" | "team" | "pipeline" | "loop">("tasks");
  const [agents, setAgents] = useState<ManagedAgent[]>([]);
  const [tasks, setTasks] = useState<AgentTask[]>([]);
  const [selectedTaskId, setSelectedTaskId] = useState<string | null>(null);
  const [runningId, setRunningId] = useState<string | null>(null);
  const [runningQueue, setRunningQueue] = useState(false);
  const [retryingFailed, setRetryingFailed] = useState(false);
  const [statusFilter, setStatusFilter] = useState<"all" | "queued" | "completed" | "failed">("all");
  const [searchQuery, setSearchQuery] = useState("");

  // Task creation
  const [taskTitle, setTaskTitle] = useState("");
  const [taskPrompt, setTaskPrompt] = useState("");
  const [taskAgentId, setTaskAgentId] = useState("");

  // Agent persona creation / editing
  const [editingAgentId, setEditingAgentId] = useState<string | null>(null);
  const [agName, setAgName] = useState("");
  const [agRole, setAgRole] = useState("");
  const [agProvider, setAgProvider] = useState("ollama");
  const [agModel, setAgModel] = useState("llama3.2");
  const [agSecret, setAgSecret] = useState("");
  const [agSysPrompt, setAgSysPrompt] = useState("");

  // Multi-agent pipeline
  const [pipeChain, setPipeChain] = useState<string[]>(["architect", "reviewer"]);
  const [pipePrompt, setPipePrompt] = useState("");
  const [pipeRunning, setPipeRunning] = useState(false);

  // Continuous goal loop
  const [loopAgentId, setLoopAgentId] = useState("");
  const [loopGoal, setLoopGoal] = useState("");
  const [loopMaxIters, setLoopMaxIters] = useState(3);
  const [loopStopPhrase, setLoopStopPhrase] = useState("DONE");
  const [loopRunning, setLoopRunning] = useState(false);

  const reload = useCallback(async () => {
    try {
      const [a, t] = await Promise.all([api.listManagedAgents(), api.listAgentTasks()]);
      setAgents(a);
      setTasks(t);
    } catch (e) {
      notify(String(e), "agentic", "error");
    }
  }, [notify]);

  useEffect(() => {
    reload();
  }, [reload]);

  const q = searchQuery.trim().toLowerCase();
  const filteredTasks = tasks.filter((t) => {
    if (statusFilter !== "all" && t.status !== statusFilter) return false;
    if (!q) return true;
    return (
      t.title.toLowerCase().includes(q) ||
      t.prompt.toLowerCase().includes(q) ||
      (t.agent_id || "router").toLowerCase().includes(q) ||
      (t.output || "").toLowerCase().includes(q)
    );
  });
  const selectedTask =
    filteredTasks.find((t) => t.id === selectedTaskId) ??
    tasks.find((t) => t.id === selectedTaskId) ??
    filteredTasks[0] ??
    null;
  const queuedCount = tasks.filter((t) => t.status === "queued").length;
  const failedCount = tasks.filter((t) => t.status === "failed").length;
  const completedCount = tasks.filter((t) => t.status === "completed").length;
  const runningCount = tasks.filter((t) => t.status === "running").length;
  const timedTasks = tasks.filter((t) => t.duration_ms > 0);
  const avgLatencyMs =
    timedTasks.length > 0
      ? Math.round(timedTasks.reduce((s, t) => s + t.duration_ms, 0) / timedTasks.length)
      : 0;

  const resetAgentForm = () => {
    setEditingAgentId(null);
    setAgName("");
    setAgRole("");
    setAgProvider("ollama");
    setAgModel("llama3.2");
    setAgSecret("");
    setAgSysPrompt("");
  };

  const statusColor = (status: AgentTask["status"]) => {
    if (status === "completed") return "text-emerald-300 bg-emerald-500/10 border-emerald-500/30";
    if (status === "failed") return "text-rose-300 bg-rose-500/10 border-rose-500/30";
    if (status === "running") return "text-amber-300 bg-amber-500/10 border-amber-500/30";
    return "text-zinc-400 bg-white/5 border-[#2a2a32]";
  };

  return (
    <div className="space-y-4 h-full flex flex-col">
      {/* Unified Slim Toolbar */}
      <div className="flex flex-wrap items-center justify-between gap-2.5">
        <div className="flex items-center gap-1 p-1 rounded-lg bg-[#131316] border border-[#222227]">
          {(
            [
              ["tasks", `Tasks (${tasks.length})`],
              ["team", `Agent Team (${agents.length})`],
              ["pipeline", "Multi-Agent Pipeline"],
              ["loop", "Continuous Loop"],
            ] as const
          ).map(([id, label]) => (
            <button
              key={id}
              onClick={() => setSubTab(id)}
              className={`px-3 py-1 rounded-md text-xs font-medium cursor-pointer transition-colors ${
                subTab === id ? "bg-[#222228] text-zinc-100" : "text-zinc-400 hover:text-zinc-200"
              }`}
            >
              {label}
            </button>
          ))}
        </div>

        <div className="flex items-center gap-2 flex-wrap">
          {(runningQueue || retryingFailed || pipeRunning || loopRunning) && (
            <button
              onClick={async () => {
                try {
                  await api.requestCancelRuns();
                  notify("Cancellation requested — current step will finish then stop", "agentic", "warn");
                } catch (e) {
                  notify(String(e), "agentic", "error");
                }
              }}
              className="px-2.5 py-1 rounded-md bg-rose-600/20 hover:bg-rose-600/30 border border-rose-500/40 text-xs text-rose-200 flex items-center gap-1.5 cursor-pointer"
            >
              <Square className="w-3 h-3 fill-current" /> Cancel
            </button>
          )}
          <button
            disabled={runningQueue || queuedCount === 0}
            onClick={async () => {
              setRunningQueue(true);
              try {
                const results = await api.runAllQueuedTasks();
                if (results.length > 0) setSelectedTaskId(results[results.length - 1].id);
                notify(`Ran ${results.length} queued task(s)`, "agentic", "ok");
                reload();
              } catch (e) {
                notify(String(e), "agentic", "error");
              } finally {
                setRunningQueue(false);
              }
            }}
            className="px-2.5 py-1 rounded-md bg-zinc-100 hover:bg-white disabled:opacity-40 text-zinc-950 text-xs font-semibold flex items-center gap-1.5 cursor-pointer"
          >
            <Play className="w-3.5 h-3.5" />
            {runningQueue ? "Running Queue..." : `Run All Queued (${queuedCount})`}
          </button>
          {failedCount > 0 && (
            <button
              disabled={retryingFailed}
              onClick={async () => {
                setRetryingFailed(true);
                try {
                  const res = await api.retryFailedTasks();
                  if (res.length > 0) setSelectedTaskId(res[res.length - 1].id);
                  notify(`Retried ${res.length} failed task(s)`, "agentic", "ok");
                  reload();
                } catch (e) {
                  notify(String(e), "agentic", "error");
                } finally {
                  setRetryingFailed(false);
                }
              }}
              className="px-2.5 py-1 rounded-md bg-rose-500/15 hover:bg-rose-500/25 border border-rose-500/30 text-xs text-rose-200 flex items-center gap-1.5 cursor-pointer"
            >
              <RotateCcw className="w-3.5 h-3.5" />
              {retryingFailed ? "Retrying..." : `Retry Failed (${failedCount})`}
            </button>
          )}
          {completedCount > 0 && (
            <button
              onClick={async () => {
                try {
                  const removed = await api.clearCompletedTasks();
                  notify(`Cleared ${removed} completed task(s)`, "agentic", "ok");
                  reload();
                } catch (e) {
                  notify(String(e), "agentic", "error");
                }
              }}
              className="px-2.5 py-1 rounded-md bg-[#131316] hover:bg-[#1c1c21] border border-[#222227] text-xs text-zinc-300 flex items-center gap-1.5 cursor-pointer"
            >
              <Eraser className="w-3.5 h-3.5" /> Clear Done ({completedCount})
            </button>
          )}
          {runningCount > 0 && (
            <button
              onClick={async () => {
                try {
                  const recovered = await api.resetStuckRunningTasks();
                  notify(`Recovered ${recovered} stuck task(s)`, "agentic", "info");
                  reload();
                } catch (e) {
                  notify(String(e), "agentic", "error");
                }
              }}
              className="px-2.5 py-1 rounded-md bg-amber-500/15 hover:bg-amber-500/25 border border-amber-500/30 text-xs text-amber-200 flex items-center gap-1.5 cursor-pointer"
              title="Reset stuck running tasks back to queued"
            >
              <RotateCcw className="w-3.5 h-3.5" /> Recover ({runningCount})
            </button>
          )}
          {tasks.length > 0 && (
            <button
              onClick={async () => {
                try {
                  const md = await api.exportTasksMarkdown();
                  const blob = new Blob([md], { type: "text/markdown;charset=utf-8" });
                  const url = URL.createObjectURL(blob);
                  const a = document.createElement("a");
                  a.href = url;
                  a.download = "specbox-agentic-tasks.md";
                  a.click();
                  URL.revokeObjectURL(url);
                  notify("Exported task report as Markdown", "agentic", "ok");
                } catch (e) {
                  notify(String(e), "agentic", "error");
                }
              }}
              className="px-2.5 py-1 rounded-md bg-[#131316] hover:bg-[#1c1c21] border border-[#222227] text-xs text-zinc-300 flex items-center gap-1.5 cursor-pointer"
              title="Download task report as Markdown"
            >
              <Download className="w-3.5 h-3.5" /> Export MD
            </button>
          )}
          <button
            onClick={reload}
            className="px-2.5 py-1 rounded-md bg-[#131316] hover:bg-[#1c1c21] border border-[#222227] text-xs text-zinc-300 flex items-center gap-1.5 cursor-pointer"
          >
            <RefreshCw className="w-3.5 h-3.5" /> Refresh
          </button>
        </div>
      </div>

      {/* TASKS VIEW */}
      {subTab === "tasks" && (
        <div className="grid grid-cols-1 lg:grid-cols-12 gap-4 flex-1 min-h-0">
          <div className="lg:col-span-5 flex flex-col gap-3 min-h-0">
            <div className="p-3.5 rounded-xl t3-card space-y-2.5">
              <div className="text-xs font-semibold text-zinc-200">New Agentic Task</div>
              <input
                value={taskTitle}
                onChange={(e) => setTaskTitle(e.target.value)}
                placeholder="Task title (e.g. Audit auth flow)"
                className="w-full px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs"
              />
              <textarea
                value={taskPrompt}
                onChange={(e) => setTaskPrompt(e.target.value)}
                rows={2}
                placeholder="Goal / instructions for the agent (uses active Rules & MCP tools)..."
                className="w-full px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs"
              />
              <div className="flex gap-2">
                <select
                  value={taskAgentId}
                  onChange={(e) => setTaskAgentId(e.target.value)}
                  className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs flex-1"
                >
                  <option value="">Smart Model Router (fallback chain)</option>
                  {agents.map((a) => (
                    <option key={a.id} value={a.id}>
                      {a.name} — {a.role}
                    </option>
                  ))}
                </select>
                <button
                  disabled={!taskTitle.trim() || !taskPrompt.trim()}
                  onClick={async () => {
                    const created = await api.createAgentTask(
                      taskTitle.trim(),
                      taskPrompt.trim(),
                      taskAgentId || null
                    );
                    setTaskTitle("");
                    setTaskPrompt("");
                    setSelectedTaskId(created.id);
                    notify(`Queued task '${created.title}'`, "agentic", "ok");
                    reload();
                  }}
                  className="px-3 py-1.5 rounded-lg bg-zinc-100 hover:bg-white disabled:opacity-40 text-zinc-950 text-xs font-semibold flex items-center gap-1 cursor-pointer"
                >
                  <Plus className="w-3.5 h-3.5" /> Queue
                </button>
              </div>
            </div>

            <div className="flex items-center gap-1.5 flex-wrap">
              {(["all", "queued", "completed", "failed"] as const).map((st) => {
                const count = st === "all" ? tasks.length : tasks.filter((t) => t.status === st).length;
                return (
                  <button
                    key={st}
                    onClick={() => setStatusFilter(st)}
                    className={`px-2.5 py-1 rounded-md text-[11px] font-mono border cursor-pointer transition-colors ${
                      statusFilter === st
                        ? "bg-[#222228] border-[#383844] text-zinc-100"
                        : "bg-[#131316] border-[#222227] text-zinc-400 hover:text-zinc-200"
                    }`}
                  >
                    {st} ({count})
                  </button>
                );
              })}
              {avgLatencyMs > 0 && (
                <span className="ml-auto text-[11px] font-mono text-zinc-500">
                  avg {avgLatencyMs}ms
                </span>
              )}
            </div>

            <div className="relative">
              <Search className="w-3.5 h-3.5 text-zinc-500 absolute left-2.5 top-1/2 -translate-y-1/2 pointer-events-none" />
              <input
                value={searchQuery}
                onChange={(e) => setSearchQuery(e.target.value)}
                placeholder="Search title, prompt, agent, or output..."
                className="w-full pl-8 pr-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs"
              />
            </div>

            <div className="flex-1 overflow-y-auto space-y-1.5 pr-0.5">
              {filteredTasks.length === 0 ? (
                <div className="p-6 rounded-xl t3-card text-center text-xs text-zinc-500">
                  {tasks.length === 0
                    ? "No tasks queued yet. Create your first autonomous task above."
                    : `No ${statusFilter} tasks.`}
                </div>
              ) : (
                filteredTasks.map((t) => (
                  <div
                    key={t.id}
                    onClick={() => setSelectedTaskId(t.id)}
                    className={`p-3 rounded-xl border cursor-pointer flex items-center justify-between gap-2 ${
                      selectedTask?.id === t.id
                        ? "bg-[#1a1a22] border-[#383844]"
                        : "t3-card hover:border-[#2e2e36]"
                    }`}
                  >
                    <div className="min-w-0">
                      <div className="text-xs font-semibold text-zinc-100 truncate">{t.title}</div>
                      <div className="flex items-center gap-1.5 mt-1">
                        <span className={`text-[10px] font-mono px-1.5 py-0.5 rounded border ${statusColor(t.status)}`}>
                          {t.status}
                        </span>
                        <span className="text-[10px] font-mono text-zinc-500">
                          {t.agent_id || "router"} {t.duration_ms > 0 ? `· ${t.duration_ms}ms` : ""}
                        </span>
                      </div>
                    </div>
                    <div className="flex items-center gap-1 shrink-0" onClick={(e) => e.stopPropagation()}>
                      <button
                        disabled={runningId === t.id}
                        onClick={async () => {
                          setRunningId(t.id);
                          try {
                            const done = await api.runAgentTask(t.id);
                            setSelectedTaskId(done.id);
                            notify(
                              `Task '${done.title}' ${done.status} (${done.duration_ms}ms)`,
                              "agentic",
                              done.status === "completed" ? "ok" : "warn"
                            );
                            reload();
                          } catch (e) {
                            notify(String(e), "agentic", "error");
                          } finally {
                            setRunningId(null);
                          }
                        }}
                        className="p-1.5 rounded bg-zinc-100 hover:bg-white disabled:opacity-40 text-zinc-950 cursor-pointer"
                        title="Run task"
                      >
                        <Play className="w-3 h-3" />
                      </button>
                      <button
                        onClick={async () => {
                          await api.deleteAgentTask(t.id);
                          reload();
                        }}
                        className="p-1 text-zinc-500 hover:text-rose-400 cursor-pointer"
                      >
                        <Trash2 className="w-3.5 h-3.5" />
                      </button>
                    </div>
                  </div>
                ))
              )}
            </div>
          </div>

          <div className="lg:col-span-7 rounded-xl t3-card p-4 flex flex-col gap-3 min-h-[420px]">
            {selectedTask ? (
              <>
                <div className="flex flex-wrap items-center justify-between gap-2 pb-2 border-b border-[#222227]">
                  <div>
                    <div className="text-sm font-semibold text-zinc-100">{selectedTask.title}</div>
                    <div className="text-[11px] font-mono text-zinc-500">
                      Agent: {selectedTask.agent_id || "Smart Router"} · {selectedTask.duration_ms}ms
                      {selectedTask.attempts ? ` · ${selectedTask.attempts} attempt(s)` : ""}
                      {selectedTask.stop_reason ? ` · stop: ${selectedTask.stop_reason}` : ""}
                    </div>
                  </div>
                  <div className="flex items-center gap-2">
                    {selectedTask.output && (
                      <button
                        onClick={async () => {
                          try {
                            await navigator.clipboard.writeText(selectedTask.output || "");
                            notify("Copied task output to clipboard", "agentic", "ok");
                          } catch (e) {
                            notify(String(e), "agentic", "error");
                          }
                        }}
                        className="px-2 py-0.5 rounded border border-[#2a2a32] bg-[#131316] hover:bg-[#1c1c21] text-[11px] text-zinc-300 flex items-center gap-1 cursor-pointer"
                      >
                        <Copy className="w-3 h-3" /> Copy
                      </button>
                    )}
                    {selectedTask.status !== "queued" && selectedTask.status !== "running" && (
                      <button
                        onClick={async () => {
                          try {
                            await api.requeueTask(selectedTask.id);
                            notify(`Requeued '${selectedTask.title}'`, "agentic", "info");
                            reload();
                          } catch (e) {
                            notify(String(e), "agentic", "error");
                          }
                        }}
                        className="px-2 py-0.5 rounded border border-[#2a2a32] bg-[#131316] hover:bg-[#1c1c21] text-[11px] text-zinc-300 flex items-center gap-1 cursor-pointer"
                      >
                        <RotateCcw className="w-3 h-3" /> Requeue
                      </button>
                    )}
                    <span className={`text-[11px] font-mono px-2 py-0.5 rounded border ${statusColor(selectedTask.status)}`}>
                      {selectedTask.status}
                    </span>
                  </div>
                </div>
                <div className="text-xs text-zinc-400 whitespace-pre-wrap">{selectedTask.prompt}</div>
                {selectedTask.tool_calls_made.length > 0 && (
                  <div className="text-[11px] font-mono text-sky-300">
                    Tools invoked: {selectedTask.tool_calls_made.join(" → ")}
                  </div>
                )}
                <pre className="flex-1 p-3 rounded-lg bg-[#0b0b0d] border border-[#222227] text-xs font-mono text-zinc-200 whitespace-pre-wrap overflow-y-auto">
                  {selectedTask.output || "Task has not been executed yet. Click the Play button to run it."}
                </pre>
              </>
            ) : (
              <div className="flex-1 flex items-center justify-center text-xs text-zinc-500">
                Select or create a task to inspect its execution trace.
              </div>
            )}
          </div>
        </div>
      )}

      {/* AGENT TEAM VIEW */}
      {subTab === "team" && (
        <div className="max-w-4xl space-y-4">
          <div className="p-4 rounded-xl t3-card space-y-3">
            <div className="flex items-center justify-between">
              <div className="text-sm font-semibold text-zinc-100">
                {editingAgentId ? `Edit Agent Persona (${editingAgentId})` : "Add Autonomous Agent Persona"}
              </div>
              {editingAgentId && (
                <button
                  onClick={resetAgentForm}
                  className="text-xs text-zinc-400 hover:text-zinc-200 cursor-pointer"
                >
                  Cancel Edit
                </button>
              )}
            </div>
            <div className="grid grid-cols-1 md:grid-cols-2 gap-2">
              <input
                value={agName}
                onChange={(e) => setAgName(e.target.value)}
                placeholder="Agent Name (e.g. Perf Engineer)"
                className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs"
              />
              <input
                value={agRole}
                onChange={(e) => setAgRole(e.target.value)}
                placeholder="Role (e.g. Benchmarking & Optimization)"
                className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs"
              />
              <select
                value={agProvider}
                onChange={(e) => setAgProvider(e.target.value)}
                className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs"
              >
                <option value="ollama">Ollama (Local)</option>
                <option value="gemini">Google Gemini</option>
                <option value="openai">OpenAI</option>
                <option value="anthropic">Anthropic</option>
              </select>
              <input
                value={agModel}
                onChange={(e) => setAgModel(e.target.value)}
                placeholder="Model (e.g. llama3.2, gemini-2.5-flash)"
                className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs font-mono"
              />
              <input
                value={agSecret}
                onChange={(e) => setAgSecret(e.target.value)}
                placeholder="Secret Key / Env Var (optional)"
                className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs font-mono md:col-span-2"
              />
            </div>
            <textarea
              value={agSysPrompt}
              onChange={(e) => setAgSysPrompt(e.target.value)}
              rows={2}
              placeholder="System prompt defining how this agent thinks, plans, and acts..."
              className="w-full px-3 py-2 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs"
            />
            <button
              disabled={!agName.trim() || !agModel.trim()}
              onClick={async () => {
                const id = editingAgentId || agName.trim().toLowerCase().replace(/[^a-z0-9_-]/g, "-");
                await api.saveManagedAgent({
                  id,
                  name: agName.trim(),
                  role: agRole.trim() || "Autonomous Agent",
                  provider: agProvider,
                  model: agModel.trim(),
                  endpoint: null,
                  api_key_secret: agSecret.trim() || null,
                  system_prompt: agSysPrompt.trim() || "You are an autonomous software engineering agent.",
                  max_turns: 4,
                  enabled: true,
                });
                resetAgentForm();
                notify(`Saved agent '${id}'`, "agentic", "ok");
                reload();
              }}
              className="px-3.5 py-1.5 rounded-lg bg-zinc-100 hover:bg-white disabled:opacity-40 text-zinc-950 text-xs font-semibold cursor-pointer"
            >
              {editingAgentId ? "Update Agent" : "+ Save Agent"}
            </button>
          </div>

          <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-3">
            {agents.map((a) => (
              <div key={a.id} className="p-4 rounded-xl t3-card space-y-2 flex flex-col justify-between">
                <div className="space-y-1">
                  <div className="flex items-center justify-between gap-2">
                    <span className="text-sm font-semibold text-zinc-100 truncate">{a.name}</span>
                    <div className="flex items-center gap-1.5 shrink-0">
                      <button
                        onClick={() => {
                          setEditingAgentId(a.id);
                          setAgName(a.name);
                          setAgRole(a.role);
                          setAgProvider(a.provider);
                          setAgModel(a.model);
                          setAgSecret(a.api_key_secret || "");
                          setAgSysPrompt(a.system_prompt);
                        }}
                        className="text-zinc-500 hover:text-zinc-200 cursor-pointer"
                        title="Edit agent"
                      >
                        <Pencil className="w-3.5 h-3.5" />
                      </button>
                      <button
                        onClick={async () => {
                          await api.deleteManagedAgent(a.id);
                          if (editingAgentId === a.id) resetAgentForm();
                          reload();
                        }}
                        className="text-zinc-500 hover:text-rose-400 cursor-pointer"
                        title="Delete agent"
                      >
                        <Trash2 className="w-3.5 h-3.5" />
                      </button>
                    </div>
                  </div>
                  <div className="text-[11px] text-sky-300">{a.role}</div>
                  <div className="text-[11px] font-mono text-zinc-500">
                    {a.provider}: {a.model}
                  </div>
                  <div className="text-xs text-zinc-400 line-clamp-2 pt-1">{a.system_prompt}</div>
                </div>
              </div>
            ))}
          </div>
        </div>
      )}

      {/* MULTI-AGENT PIPELINE VIEW */}
      {subTab === "pipeline" && (
        <div className="max-w-3xl p-5 rounded-xl t3-card space-y-4">
          <div>
            <div className="text-sm font-semibold text-zinc-100">Multi-Agent Pipeline</div>
            <div className="text-xs text-zinc-400">
              Chain agents sequentially—each agent receives the previous agent&apos;s output automatically.
            </div>
          </div>
          <div className="flex flex-wrap items-center gap-2">
            {pipeChain.map((aid, idx) => (
              <div key={idx} className="flex items-center gap-2">
                <select
                  value={aid}
                  onChange={(e) => {
                    const next = [...pipeChain];
                    next[idx] = e.target.value;
                    setPipeChain(next);
                  }}
                  className="px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs font-mono"
                >
                  {agents.map((a) => (
                    <option key={a.id} value={a.id}>
                      {a.name}
                    </option>
                  ))}
                </select>
                {idx < pipeChain.length - 1 && <span className="text-zinc-500">→</span>}
              </div>
            ))}
            <button
              onClick={() => setPipeChain((p) => [...p, agents[0]?.id || "debugger"])}
              className="px-2.5 py-1.5 rounded-lg bg-[#1c1c21] border border-[#2a2a32] text-xs cursor-pointer"
            >
              + Step
            </button>
          </div>
          <textarea
            value={pipePrompt}
            onChange={(e) => setPipePrompt(e.target.value)}
            rows={3}
            placeholder="Initial mission for the first agent in the pipeline..."
            className="w-full px-3 py-2 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs"
          />
          <button
            disabled={pipeRunning || !pipePrompt.trim() || pipeChain.length === 0}
            onClick={async () => {
              setPipeRunning(true);
              try {
                const res = await api.runAgentPipeline(pipeChain, pipePrompt.trim());
                setPipePrompt("");
                setSubTab("tasks");
                if (res.length > 0) setSelectedTaskId(res[res.length - 1].id);
                notify(`Pipeline finished (${res.length} step(s))`, "agentic", "ok");
                reload();
              } catch (e) {
                notify(String(e), "agentic", "error");
              } finally {
                setPipeRunning(false);
              }
            }}
            className="px-4 py-1.5 rounded-lg bg-zinc-100 hover:bg-white disabled:opacity-40 text-zinc-950 text-xs font-semibold cursor-pointer"
          >
            {pipeRunning ? "Running Pipeline..." : "Run Multi-Agent Pipeline"}
          </button>
        </div>
      )}

      {/* CONTINUOUS GOAL LOOP VIEW */}
      {subTab === "loop" && (
        <div className="max-w-3xl p-5 rounded-xl t3-card space-y-4">
          <div className="flex items-start gap-2.5">
            <Repeat className="w-4 h-4 text-emerald-400 mt-0.5 shrink-0" />
            <div>
              <div className="text-sm font-semibold text-zinc-100">Continuous Goal Loop</div>
              <div className="text-xs text-zinc-400">
                Iteratively runs an agent against a goal, feeding each iteration&apos;s output into the next until the stop phrase appears or max iterations is reached.
              </div>
            </div>
          </div>

          <div className="grid grid-cols-1 md:grid-cols-3 gap-3">
            <div className="md:col-span-1 space-y-1">
              <label className="text-[11px] font-mono text-zinc-400">Agent</label>
              <select
                value={loopAgentId}
                onChange={(e) => setLoopAgentId(e.target.value)}
                className="w-full px-2.5 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs"
              >
                <option value="">Smart Model Router</option>
                {agents.map((a) => (
                  <option key={a.id} value={a.id}>
                    {a.name} — {a.role}
                  </option>
                ))}
              </select>
            </div>
            <div className="space-y-1">
              <label className="text-[11px] font-mono text-zinc-400">Max Iterations</label>
              <input
                type="number"
                min={1}
                max={20}
                value={loopMaxIters}
                onChange={(e) => setLoopMaxIters(Math.max(1, Math.min(20, Number(e.target.value) || 1)))}
                className="w-full px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs font-mono"
              />
            </div>
            <div className="space-y-1">
              <label className="text-[11px] font-mono text-zinc-400">Stop Phrase</label>
              <input
                value={loopStopPhrase}
                onChange={(e) => setLoopStopPhrase(e.target.value)}
                placeholder="DONE"
                className="w-full px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs font-mono"
              />
            </div>
          </div>

          <textarea
            value={loopGoal}
            onChange={(e) => setLoopGoal(e.target.value)}
            rows={4}
            placeholder="Describe the objective to iterate on until complete..."
            className="w-full px-3 py-2 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs"
          />

          <button
            disabled={loopRunning || !loopGoal.trim()}
            onClick={async () => {
              setLoopRunning(true);
              try {
                const res = await api.runContinuousGoalLoop(
                  loopAgentId || null,
                  loopGoal.trim(),
                  loopMaxIters,
                  loopStopPhrase.trim() || "DONE"
                );
                setLoopGoal("");
                setSubTab("tasks");
                if (res.length > 0) setSelectedTaskId(res[res.length - 1].id);
                notify(`Goal loop completed (${res.length} iteration(s))`, "agentic", "ok");
                reload();
              } catch (e) {
                notify(String(e), "agentic", "error");
              } finally {
                setLoopRunning(false);
              }
            }}
            className="px-4 py-1.5 rounded-lg bg-zinc-100 hover:bg-white disabled:opacity-40 text-zinc-950 text-xs font-semibold flex items-center gap-1.5 cursor-pointer"
          >
            <Repeat className="w-3.5 h-3.5" />
            {loopRunning ? "Running Goal Loop..." : "Start Goal Loop"}
          </button>
        </div>
      )}
    </div>
  );
}
