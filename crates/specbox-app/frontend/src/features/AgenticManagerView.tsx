import { useCallback, useEffect, useState } from "react";
import { Play, Plus, RefreshCw, Trash2 } from "lucide-react";
import { api } from "../api";
import type { AgentTask, ManagedAgent } from "../types";

export function AgenticManagerView({
  notify,
}: {
  notify: (msg: string, src: string, level?: "ok" | "warn" | "error" | "info") => void;
}) {
  const [subTab, setSubTab] = useState<"tasks" | "team" | "pipeline">("tasks");
  const [agents, setAgents] = useState<ManagedAgent[]>([]);
  const [tasks, setTasks] = useState<AgentTask[]>([]);
  const [selectedTaskId, setSelectedTaskId] = useState<string | null>(null);
  const [runningId, setRunningId] = useState<string | null>(null);

  // Task creation
  const [taskTitle, setTaskTitle] = useState("");
  const [taskPrompt, setTaskPrompt] = useState("");
  const [taskAgentId, setTaskAgentId] = useState("");

  // Agent persona creation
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

  const selectedTask = tasks.find((t) => t.id === selectedTaskId) ?? tasks[0] ?? null;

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

        <button
          onClick={reload}
          className="px-2.5 py-1 rounded-md bg-[#131316] hover:bg-[#1c1c21] border border-[#222227] text-xs text-zinc-300 flex items-center gap-1.5 cursor-pointer"
        >
          <RefreshCw className="w-3.5 h-3.5" /> Refresh
        </button>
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

            <div className="flex-1 overflow-y-auto space-y-1.5 pr-0.5">
              {tasks.length === 0 ? (
                <div className="p-6 rounded-xl t3-card text-center text-xs text-zinc-500">
                  No tasks queued yet. Create your first autonomous task above.
                </div>
              ) : (
                tasks.map((t) => (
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
                    </div>
                  </div>
                  <span className={`text-[11px] font-mono px-2 py-0.5 rounded border ${statusColor(selectedTask.status)}`}>
                    {selectedTask.status}
                  </span>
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
            <div className="text-sm font-semibold text-zinc-100">Add Autonomous Agent Persona</div>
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
                const id = agName.trim().toLowerCase().replace(/[^a-z0-9_-]/g, "-");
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
                setAgName("");
                setAgRole("");
                setAgSecret("");
                setAgSysPrompt("");
                notify(`Saved agent '${id}'`, "agentic", "ok");
                reload();
              }}
              className="px-3.5 py-1.5 rounded-lg bg-zinc-100 hover:bg-white disabled:opacity-40 text-zinc-950 text-xs font-semibold cursor-pointer"
            >
              + Save Agent
            </button>
          </div>

          <div className="grid grid-cols-1 md:grid-cols-2 lg:grid-cols-3 gap-3">
            {agents.map((a) => (
              <div key={a.id} className="p-4 rounded-xl t3-card space-y-2 flex flex-col justify-between">
                <div className="space-y-1">
                  <div className="flex items-center justify-between">
                    <span className="text-sm font-semibold text-zinc-100">{a.name}</span>
                    <button
                      onClick={async () => {
                        await api.deleteManagedAgent(a.id);
                        reload();
                      }}
                      className="text-zinc-500 hover:text-rose-400 cursor-pointer"
                    >
                      <Trash2 className="w-3.5 h-3.5" />
                    </button>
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
    </div>
  );
}
