import { useEffect, useState } from "react";
import { api } from "../api";
import type { PromptTemplate } from "../types";

export function PromptStudioCard({
  onUsePrompt,
  notify,
}: {
  onUsePrompt: (body: string) => void;
  notify: (msg: string, src: string, level: "ok" | "warn" | "error" | "info") => void;
}) {
  const [prompts, setPrompts] = useState<PromptTemplate[]>([]);
  const [name, setName] = useState("");
  const [body, setBody] = useState("");

  const reload = () => api.listPrompts().then(setPrompts).catch(() => {});

  useEffect(() => {
    reload();
  }, []);

  return (
    <div className="t3-card rounded-xl p-4 space-y-3">
      <div>
        <div className="text-sm font-semibold text-zinc-100">Prompt Studio</div>
        <div className="text-xs text-zinc-400">
          Save reusable prompt templates with <code className="font-mono">{`{{variables}}`}</code> and load them into Runner in 1 click
        </div>
      </div>

      <div className="flex gap-2">
        <input
          value={name}
          onChange={(e) => setName(e.target.value)}
          placeholder="Template name (e.g. Strict Rust Review)"
          className="px-3 py-1.5 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs flex-1"
        />
        <button
          disabled={!name.trim() || !body.trim()}
          onClick={async () => {
            const id = name.trim().toLowerCase().replace(/[^a-z0-9_-]/g, "-");
            await api.savePrompt({
              id,
              name: name.trim(),
              description: `${body.trim().length} chars`,
              body: body.trim(),
              tags: [],
            });
            setName("");
            setBody("");
            notify(`Saved prompt template '${id}'`, "prompts", "ok");
            reload();
          }}
          className="px-3 py-1.5 rounded-lg bg-zinc-100 hover:bg-white disabled:opacity-40 text-zinc-950 text-xs font-semibold cursor-pointer"
        >
          Save Template
        </button>
      </div>

      <textarea
        value={body}
        onChange={(e) => setBody(e.target.value)}
        rows={2}
        placeholder="You are reviewing {{language}} code for correctness and performance..."
        className="w-full px-3 py-2 rounded-lg bg-[#0b0b0d] border border-[#25252b] text-xs font-mono text-zinc-200"
      />

      {prompts.length > 0 && (
        <div className="grid grid-cols-1 md:grid-cols-2 gap-2">
          {prompts.map((p) => (
            <div
              key={p.id}
              className="p-2.5 rounded-lg bg-[#0b0b0d] border border-[#222227] flex items-center justify-between gap-2 text-xs"
            >
              <div className="min-w-0">
                <div className="font-semibold text-zinc-200 truncate">{p.name}</div>
                <div className="text-[11px] font-mono text-zinc-500 truncate">{p.body}</div>
              </div>
              <div className="flex items-center gap-1.5 shrink-0">
                <button
                  onClick={() => {
                    onUsePrompt(p.body);
                    notify(`Loaded '${p.name}' into Runner`, "prompts", "ok");
                  }}
                  className="px-2 py-0.5 rounded bg-[#1c1c21] border border-[#2a2a32] text-[11px] text-zinc-200 cursor-pointer"
                >
                  Use
                </button>
                <button
                  onClick={async () => {
                    await api.deletePrompt(p.id);
                    reload();
                  }}
                  className="text-zinc-500 hover:text-rose-400 cursor-pointer"
                >
                  ×
                </button>
              </div>
            </div>
          ))}
        </div>
      )}
    </div>
  );
}
