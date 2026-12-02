import { X, CheckCircle2, FileDiff as DiffIcon } from "lucide-react";
import type { FileDiff } from "../types";

interface Props {
  open: boolean;
  diffs: FileDiff[];
  onClose: () => void;
  onApplySync: () => void;
}

export function DiffDrawer({ open, diffs, onClose, onApplySync }: Props) {
  if (!open) return null;

  const changed = diffs.filter((d) => d.changed);

  return (
    <div
      className="fixed inset-0 z-40 bg-black/70 backdrop-blur-sm flex justify-end"
      onClick={onClose}
    >
      <div
        className="w-full max-w-3xl bg-[#0b0a10] border-l border-white/10 h-full flex flex-col shadow-2xl"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="px-5 py-4 border-b border-white/10 flex items-center justify-between bg-[#12101a]">
          <div className="flex items-center gap-2.5">
            <div className="p-1.5 rounded-lg bg-violet-500/15 text-violet-300">
              <DiffIcon className="w-4 h-4" />
            </div>
            <div>
              <h2 className="text-sm font-semibold text-zinc-100">
                Sync Diff Preview
              </h2>
              <p className="text-xs text-zinc-400">
                {changed.length} file(s) will be updated across enabled agents
              </p>
            </div>
          </div>
          <div className="flex items-center gap-2">
            <button
              onClick={onApplySync}
              className="px-3.5 py-1.5 rounded-lg bg-violet-600 hover:bg-violet-500 text-white text-xs font-semibold cursor-pointer shadow-[0_0_20px_rgba(139,92,246,0.35)]"
            >
              Apply Sync
            </button>
            <button
              onClick={onClose}
              className="p-1.5 rounded-lg hover:bg-white/10 text-zinc-400 cursor-pointer"
            >
              <X className="w-4 h-4" />
            </button>
          </div>
        </div>

        <div className="flex-1 overflow-y-auto p-5 space-y-4">
          {changed.length === 0 ? (
            <div className="flex flex-col items-center justify-center py-20 text-zinc-400">
              <CheckCircle2 className="w-9 h-9 text-emerald-400 mb-2.5" />
              <p className="text-sm font-medium text-zinc-200">
                All targets are already in sync
              </p>
              <p className="text-xs text-zinc-500 mt-1">
                No pending config or instruction changes.
              </p>
            </div>
          ) : (
            changed.map((d, idx) => (
              <div
                key={idx}
                className="border border-white/10 rounded-xl overflow-hidden bg-[#12101a]"
              >
                <div className="px-4 py-2.5 bg-white/[0.03] border-b border-white/10 flex items-center justify-between">
                  <span className="text-xs font-semibold text-zinc-200">
                    {d.target} · <span className="text-violet-300">{d.kind}</span>
                  </span>
                  <span className="text-[11px] font-mono text-zinc-500 truncate max-w-md">
                    {d.path}
                  </span>
                </div>
                <div className="grid grid-cols-2 divide-x divide-white/10 text-xs font-mono">
                  <div className="p-3 overflow-x-auto bg-rose-950/10">
                    <div className="text-[10px] uppercase tracking-wider text-rose-400 mb-1.5">
                      Before
                    </div>
                    <pre className="text-zinc-400 whitespace-pre-wrap break-all">
                      {d.before || "(file does not exist yet)"}
                    </pre>
                  </div>
                  <div className="p-3 overflow-x-auto bg-emerald-950/10">
                    <div className="text-[10px] uppercase tracking-wider text-emerald-400 mb-1.5">
                      After
                    </div>
                    <pre className="text-zinc-200 whitespace-pre-wrap break-all">
                      {d.after}
                    </pre>
                  </div>
                </div>
              </div>
            ))
          )}
        </div>
      </div>
    </div>
  );
}
