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
      className="fixed inset-0 z-40 bg-black/60 backdrop-blur-xs flex justify-end"
      onClick={onClose}
    >
      <div
        className="w-full max-w-3xl bg-zinc-950 border-l border-zinc-800 h-full flex flex-col shadow-2xl"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="px-5 py-4 border-b border-zinc-800 flex items-center justify-between bg-zinc-900/60">
          <div className="flex items-center gap-2.5">
            <DiffIcon className="w-4 h-4 text-sky-400" />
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
              className="px-3 py-1.5 rounded-lg bg-sky-500 hover:bg-sky-400 text-zinc-950 text-xs font-semibold cursor-pointer"
            >
              Apply Sync
            </button>
            <button
              onClick={onClose}
              className="p-1.5 rounded-lg hover:bg-zinc-800 text-zinc-400 cursor-pointer"
            >
              <X className="w-4 h-4" />
            </button>
          </div>
        </div>

        <div className="flex-1 overflow-y-auto p-5 space-y-4">
          {changed.length === 0 ? (
            <div className="flex flex-col items-center justify-center py-16 text-zinc-400">
              <CheckCircle2 className="w-8 h-8 text-emerald-400 mb-2" />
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
                className="border border-zinc-800 rounded-xl overflow-hidden bg-zinc-900/40"
              >
                <div className="px-4 py-2.5 bg-zinc-900 border-b border-zinc-800 flex items-center justify-between">
                  <span className="text-xs font-semibold text-zinc-200">
                    {d.target} · <span className="text-sky-400">{d.kind}</span>
                  </span>
                  <span className="text-[11px] font-mono text-zinc-500 truncate max-w-md">
                    {d.path}
                  </span>
                </div>
                <div className="grid grid-cols-2 divide-x divide-zinc-800 text-xs font-mono">
                  <div className="p-3 overflow-x-auto">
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
