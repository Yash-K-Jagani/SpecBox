import { useEffect, useState } from "react";
import { Search, Terminal, RefreshCw, Eye, Sparkles, Command } from "lucide-react";

export interface PaletteItem {
  id: string;
  label: string;
  hint?: string;
  group: string;
  onSelect: () => void;
}

interface Props {
  open: boolean;
  onClose: () => void;
  items: PaletteItem[];
}

export function CommandPalette({ open, onClose, items }: Props) {
  const [query, setQuery] = useState("");
  const [selectedIdx, setSelectedIdx] = useState(0);

  useEffect(() => {
    if (open) {
      setQuery("");
      setSelectedIdx(0);
    }
  }, [open]);

  if (!open) return null;

  const filtered = items.filter((it) => {
    const q = query.trim().toLowerCase();
    if (!q) return true;
    return (
      it.label.toLowerCase().includes(q) ||
      it.group.toLowerCase().includes(q) ||
      (it.hint?.toLowerCase().includes(q) ?? false)
    );
  });

  const handleKeyDown = (e: React.KeyboardEvent) => {
    if (e.key === "Escape") {
      onClose();
    } else if (e.key === "ArrowDown") {
      e.preventDefault();
      setSelectedIdx((i) => Math.min(i + 1, Math.max(filtered.length - 1, 0)));
    } else if (e.key === "ArrowUp") {
      e.preventDefault();
      setSelectedIdx((i) => Math.max(i - 1, 0));
    } else if (e.key === "Enter" && filtered[selectedIdx]) {
      e.preventDefault();
      filtered[selectedIdx].onSelect();
      onClose();
    }
  };

  const iconFor = (group: string) => {
    if (group === "Actions") return <RefreshCw className="w-4 h-4 text-violet-400" />;
    if (group === "Navigate") return <Terminal className="w-4 h-4 text-zinc-400" />;
    if (group === "Profiles") return <Sparkles className="w-4 h-4 text-fuchsia-400" />;
    return <Eye className="w-4 h-4 text-zinc-400" />;
  };

  return (
    <div
      className="fixed inset-0 z-50 bg-black/70 backdrop-blur-sm flex items-start justify-center pt-[14vh]"
      onClick={onClose}
    >
      <div
        className="w-full max-w-xl bg-[#12101a] border border-white/10 rounded-2xl shadow-[0_24px_80px_rgba(0,0,0,0.75)] overflow-hidden"
        onClick={(e) => e.stopPropagation()}
        onKeyDown={handleKeyDown}
      >
        <div className="flex items-center gap-3 px-4 py-3.5 border-b border-white/10">
          <Search className="w-4 h-4 text-violet-400" />
          <input
            autoFocus
            value={query}
            onChange={(e) => {
              setQuery(e.target.value);
              setSelectedIdx(0);
            }}
            placeholder="Jump to agent, MCP, skill, profile, or action..."
            className="w-full bg-transparent text-sm text-zinc-100 placeholder:text-zinc-500 focus:outline-none"
          />
          <kbd className="text-[10px] px-1.5 py-0.5 rounded bg-white/5 text-zinc-400 border border-white/10 font-mono">
            ESC
          </kbd>
        </div>
        <div className="max-h-80 overflow-y-auto p-1.5">
          {filtered.length === 0 ? (
            <div className="py-10 text-center text-xs text-zinc-500">
              No matching commands
            </div>
          ) : (
            filtered.map((item, idx) => (
              <button
                key={item.id}
                onClick={() => {
                  item.onSelect();
                  onClose();
                }}
                className={`w-full flex items-center justify-between px-3 py-2.5 rounded-xl text-left text-sm transition-colors cursor-pointer ${
                  idx === selectedIdx
                    ? "bg-violet-500/20 text-violet-200 border border-violet-500/30"
                    : "text-zinc-300 hover:bg-white/5 border border-transparent"
                }`}
              >
                <span className="flex items-center gap-2.5">
                  {iconFor(item.group)}
                  <span>{item.label}</span>
                </span>
                <span className="text-[11px] text-zinc-500 font-mono">
                  {item.hint || item.group}
                </span>
              </button>
            ))
          )}
        </div>
        <div className="px-4 py-2 border-t border-white/10 bg-[#0b0a10] flex items-center justify-between text-[11px] text-zinc-500">
          <span className="flex items-center gap-1.5">
            <Command className="w-3 h-3 text-violet-400" /> SpecBox Command Palette
          </span>
          <span>↑↓ navigate · ↵ run</span>
        </div>
      </div>
    </div>
  );
}
