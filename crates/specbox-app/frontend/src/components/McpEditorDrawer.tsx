import { useEffect, useState } from "react";
import { KeyRound, Plus, Trash2, X } from "lucide-react";
import type { McpServer } from "../types";

interface Props {
  open: boolean;
  name: string | null;
  server: McpServer | null;
  secretKeys: string[];
  onClose: () => void;
  onSave: (payload: {
    name: string;
    command: string | null;
    args: string[];
    env: Record<string, string>;
    url: string | null;
    headers: Record<string, string>;
    description: string | null;
  }) => Promise<void>;
}

interface KvRow {
  key: string;
  val: string;
}

export function McpEditorDrawer({
  open,
  name,
  server,
  secretKeys,
  onClose,
  onSave,
}: Props) {
  const [command, setCommand] = useState("");
  const [args, setArgs] = useState("");
  const [url, setUrl] = useState("");
  const [description, setDescription] = useState("");
  const [envRows, setEnvRows] = useState<KvRow[]>([]);
  const [headerRows, setHeaderRows] = useState<KvRow[]>([]);
  const [saving, setSaving] = useState(false);

  useEffect(() => {
    if (open && server) {
      setCommand(server.command ?? "");
      setArgs((server.args ?? []).join(" "));
      setUrl(server.url ?? "");
      setDescription(server.description ?? "");
      setEnvRows(
        Object.entries(server.env ?? {}).map(([key, val]) => ({ key, val }))
      );
      setHeaderRows(
        Object.entries(server.headers ?? {}).map(([key, val]) => ({ key, val }))
      );
    }
  }, [open, server]);

  if (!open || !name || !server) return null;

  const toMap = (rows: KvRow[]) => {
    const out: Record<string, string> = {};
    for (const r of rows) {
      const k = r.key.trim();
      if (k) out[k] = r.val;
    }
    return out;
  };

  const renderKvSection = (
    title: string,
    rows: KvRow[],
    setRows: (next: KvRow[]) => void
  ) => (
    <div className="space-y-2">
      <div className="flex items-center justify-between">
        <span className="text-xs font-semibold text-zinc-200">{title}</span>
        <button
          type="button"
          onClick={() => setRows([...rows, { key: "", val: "" }])}
          className="px-2 py-1 rounded-lg bg-white/5 hover:bg-white/10 border border-white/10 text-[11px] flex items-center gap-1 cursor-pointer"
        >
          <Plus className="w-3 h-3" /> Add Row
        </button>
      </div>
      {rows.length === 0 ? (
        <div className="text-xs text-zinc-500 py-2">No entries.</div>
      ) : (
        <div className="space-y-2">
          {rows.map((r, idx) => (
            <div key={idx} className="flex items-center gap-2">
              <input
                value={r.key}
                onChange={(e) => {
                  const next = [...rows];
                  next[idx] = { ...r, key: e.target.value };
                  setRows(next);
                }}
                placeholder="KEY"
                className="px-2.5 py-1.5 rounded-lg bg-[#09080d] border border-white/10 text-xs font-mono w-40"
              />
              <input
                value={r.val}
                onChange={(e) => {
                  const next = [...rows];
                  next[idx] = { ...r, val: e.target.value };
                  setRows(next);
                }}
                placeholder="VALUE or ${secret:KEY}"
                className="px-2.5 py-1.5 rounded-lg bg-[#09080d] border border-white/10 text-xs font-mono flex-1"
              />
              {secretKeys.length > 0 && (
                <select
                  value=""
                  onChange={(e) => {
                    if (!e.target.value) return;
                    const next = [...rows];
                    next[idx] = {
                      key: r.key || e.target.value,
                      val: `\${secret:${e.target.value}}`,
                    };
                    setRows(next);
                  }}
                  title="Pick secret from OS keyring"
                  className="px-2 py-1.5 rounded-lg bg-[#09080d] border border-violet-500/30 text-[11px] text-violet-300 cursor-pointer"
                >
                  <option value="">🔑 Secret...</option>
                  {secretKeys.map((sk) => (
                    <option key={sk} value={sk} className="bg-[#12101a]">
                      {sk}
                    </option>
                  ))}
                </select>
              )}
              <button
                type="button"
                onClick={() => setRows(rows.filter((_, i) => i !== idx))}
                className="p-1.5 rounded-lg hover:bg-rose-500/15 text-rose-400 cursor-pointer"
              >
                <Trash2 className="w-3.5 h-3.5" />
              </button>
            </div>
          ))}
        </div>
      )}
    </div>
  );

  return (
    <div
      className="fixed inset-0 z-40 bg-black/70 backdrop-blur-sm flex justify-end"
      onClick={onClose}
    >
      <div
        className="w-full max-w-xl bg-[#0b0a10] border-l border-white/10 h-full flex flex-col shadow-2xl"
        onClick={(e) => e.stopPropagation()}
      >
        <div className="px-5 py-4 border-b border-white/10 flex items-center justify-between bg-[#12101a]">
          <div>
            <h2 className="text-sm font-semibold text-zinc-100">
              Edit MCP: <span className="text-violet-300">{name}</span>
            </h2>
            <p className="text-xs text-zinc-400">
              Configure transport, environment variables, and keyring secrets
            </p>
          </div>
          <button
            onClick={onClose}
            className="p-1.5 rounded-lg hover:bg-white/10 text-zinc-400 cursor-pointer"
          >
            <X className="w-4 h-4" />
          </button>
        </div>

        <div className="flex-1 overflow-y-auto p-5 space-y-5">
          <div className="space-y-3">
            <div>
              <label className="text-[11px] text-zinc-400 uppercase tracking-wider">
                Description
              </label>
              <input
                value={description}
                onChange={(e) => setDescription(e.target.value)}
                placeholder="Optional description"
                className="mt-1 w-full px-3 py-1.5 rounded-lg bg-[#09080d] border border-white/10 text-xs"
              />
            </div>

            <div className="grid grid-cols-2 gap-3">
              <div>
                <label className="text-[11px] text-zinc-400 uppercase tracking-wider">
                  Stdio Command
                </label>
                <input
                  value={command}
                  onChange={(e) => setCommand(e.target.value)}
                  placeholder="npx"
                  className="mt-1 w-full px-3 py-1.5 rounded-lg bg-[#09080d] border border-white/10 text-xs font-mono"
                />
              </div>
              <div>
                <label className="text-[11px] text-zinc-400 uppercase tracking-wider">
                  Args (space-separated)
                </label>
                <input
                  value={args}
                  onChange={(e) => setArgs(e.target.value)}
                  placeholder="-y @modelcontextprotocol/server-github"
                  className="mt-1 w-full px-3 py-1.5 rounded-lg bg-[#09080d] border border-white/10 text-xs font-mono"
                />
              </div>
            </div>

            <div>
              <label className="text-[11px] text-zinc-400 uppercase tracking-wider">
                Or Remote URL (HTTP / SSE)
              </label>
              <input
                value={url}
                onChange={(e) => setUrl(e.target.value)}
                placeholder="https://..."
                className="mt-1 w-full px-3 py-1.5 rounded-lg bg-[#09080d] border border-white/10 text-xs font-mono"
              />
            </div>
          </div>

          <div className="pt-2 border-t border-white/10">
            {renderKvSection("Environment Variables (Stdio)", envRows, setEnvRows)}
          </div>

          <div className="pt-2 border-t border-white/10">
            {renderKvSection("HTTP Headers (Remote)", headerRows, setHeaderRows)}
          </div>

          {secretKeys.length > 0 && (
            <div className="p-3 rounded-xl bg-violet-500/10 border border-violet-500/20 text-[11px] text-violet-200 flex items-center gap-2">
              <KeyRound className="w-3.5 h-3.5 text-violet-300 shrink-0" />
              <span>
                Tip: Use the <strong>🔑 Secret...</strong> dropdown on any row to bind an OS keyring secret as{" "}
                <code className="font-mono">${"{secret:KEY}"}</code>.
              </span>
            </div>
          )}
        </div>

        <div className="px-5 py-3.5 border-t border-white/10 bg-[#12101a] flex justify-end gap-2">
          <button
            onClick={onClose}
            className="px-3.5 py-1.5 rounded-lg bg-white/5 hover:bg-white/10 text-xs cursor-pointer"
          >
            Cancel
          </button>
          <button
            disabled={saving}
            onClick={async () => {
              setSaving(true);
              try {
                await onSave({
                  name,
                  command: command.trim() || null,
                  args: args.trim() ? args.trim().split(/\s+/) : [],
                  env: toMap(envRows),
                  url: url.trim() || null,
                  headers: toMap(headerRows),
                  description: description.trim() || null,
                });
                onClose();
              } finally {
                setSaving(false);
              }
            }}
            className="px-4 py-1.5 rounded-lg bg-violet-600 hover:bg-violet-500 text-white text-xs font-semibold cursor-pointer disabled:opacity-50"
          >
            {saving ? "Saving..." : "Save MCP"}
          </button>
        </div>
      </div>
    </div>
  );
}
