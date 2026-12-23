import { useEffect, useState } from "react";
import { api } from "../api";
import type { ResourceGraph } from "../types";

export function ResourceGraphCard() {
  const [graph, setGraph] = useState<ResourceGraph | null>(null);
  const [view, setView] = useState<"mcp" | "secret" | "skill" | "rule">("mcp");

  useEffect(() => {
    api.getResourceGraph().then(setGraph).catch(() => {});
  }, []);

  if (!graph) return null;

  const map =
    view === "mcp"
      ? graph.mcp_usage
      : view === "secret"
      ? graph.secret_usage
      : view === "skill"
      ? graph.skill_usage
      : graph.rule_usage;
  const entries = Object.entries(map);

  return (
    <div className="t3-card rounded-xl p-4 space-y-3">
      <div className="flex flex-wrap items-center justify-between gap-2">
        <div>
          <div className="text-xs font-semibold text-zinc-200">
            Unified Resource Graph
          </div>
          <div className="text-[11px] text-zinc-400">
            Reverse dependency map: see which Profiles, Workflows, and Evals use each item
          </div>
        </div>
        <div className="flex gap-1 p-0.5 rounded-md bg-[#0b0b0d] border border-[#25252b]">
          {(["mcp", "secret", "skill", "rule"] as const).map((k) => (
            <button
              key={k}
              onClick={() => setView(k)}
              className={`px-2 py-0.5 rounded text-[11px] capitalize cursor-pointer ${
                view === k ? "bg-[#222228] text-zinc-100" : "text-zinc-500 hover:text-zinc-300"
              }`}
            >
              {k}s
            </button>
          ))}
        </div>
      </div>

      {entries.length === 0 ? (
        <div className="text-[11px] text-zinc-500">No {view} links detected yet.</div>
      ) : (
        <div className="grid grid-cols-1 md:grid-cols-2 gap-2">
          {entries.slice(0, 8).map(([name, usedBy]) => (
            <div
              key={name}
              className="px-3 py-2 rounded-lg bg-[#0b0b0d] border border-[#222227] space-y-1"
            >
              <div className="flex items-center justify-between text-xs">
                <span className="font-mono font-semibold text-zinc-200">{name}</span>
                <span className="text-[10px] font-mono text-zinc-500">
                  {usedBy.length} link{usedBy.length === 1 ? "" : "s"}
                </span>
              </div>
              <div className="flex flex-wrap gap-1">
                {usedBy.length === 0 ? (
                  <span className="text-[10px] font-mono text-amber-400">unused</span>
                ) : (
                  usedBy.slice(0, 5).map((u) => (
                    <span
                      key={u}
                      className="text-[10px] font-mono px-1.5 py-0.5 rounded bg-white/5 text-zinc-400"
                    >
                      {u}
                    </span>
                  ))
                )}
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
