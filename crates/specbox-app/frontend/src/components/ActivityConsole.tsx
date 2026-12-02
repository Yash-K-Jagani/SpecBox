import { ChevronDown, ChevronUp, Terminal, Trash2 } from "lucide-react";

export interface ActivityLog {
  id: number;
  time: string;
  level: "info" | "ok" | "warn" | "error";
  source: string;
  message: string;
}

interface Props {
  open: boolean;
  onToggle: () => void;
  logs: ActivityLog[];
  onClear: () => void;
}

export function ActivityConsole({ open, onToggle, logs, onClear }: Props) {
  const badgeColor = (lvl: ActivityLog["level"]) => {
    if (lvl === "ok") return "text-emerald-400";
    if (lvl === "warn") return "text-amber-400";
    if (lvl === "error") return "text-rose-400";
    return "text-violet-300";
  };

  return (
    <div className="border-t border-white/[0.07] bg-[#0b0a10] shrink-0">
      <div
        onClick={onToggle}
        className="h-8 px-4 flex items-center justify-between cursor-pointer hover:bg-white/[0.02] select-none"
      >
        <div className="flex items-center gap-2 text-xs text-zinc-400">
          <Terminal className="w-3.5 h-3.5 text-violet-400" />
          <span className="font-medium text-zinc-300">Activity Console</span>
          <span className="text-[10px] px-1.5 py-0.2 rounded bg-white/5 text-zinc-400 font-mono">
            {logs.length}
          </span>
        </div>
        <div className="flex items-center gap-2">
          {open && logs.length > 0 && (
            <button
              onClick={(e) => {
                e.stopPropagation();
                onClear();
              }}
              className="p-1 rounded hover:bg-white/10 text-zinc-500 hover:text-zinc-300 cursor-pointer"
              title="Clear logs"
            >
              <Trash2 className="w-3 h-3" />
            </button>
          )}
          {open ? (
            <ChevronDown className="w-3.5 h-3.5 text-zinc-400" />
          ) : (
            <ChevronUp className="w-3.5 h-3.5 text-zinc-400" />
          )}
        </div>
      </div>

      {open && (
        <div className="h-44 overflow-y-auto px-4 py-2 border-t border-white/[0.06] font-mono text-[11px] space-y-1 bg-[#07060a]">
          {logs.length === 0 ? (
            <div className="text-zinc-600 py-4 text-center">
              No activity yet. Actions like Sync, Probe, Import, and Rollback appear here.
            </div>
          ) : (
            logs.map((l) => (
              <div key={l.id} className="flex items-start gap-2.5 leading-relaxed">
                <span className="text-zinc-600 shrink-0">{l.time}</span>
                <span className={`uppercase w-11 shrink-0 ${badgeColor(l.level)}`}>
                  [{l.source}]
                </span>
                <span className="text-zinc-300 break-all">{l.message}</span>
              </div>
            ))
          )}
        </div>
      )}
    </div>
  );
}
