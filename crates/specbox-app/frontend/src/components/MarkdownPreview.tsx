import { useMemo } from "react";

interface Props {
  content: string;
}

/** Lightweight, dependency-free Markdown renderer for SKILL.md and Rules preview. */
export function MarkdownPreview({ content }: Props) {
  const blocks = useMemo(() => {
    const lines = content.split("\n");
    const out: { type: string; text: string; lang?: string }[] = [];
    let inCode = false;
    let codeLang = "";
    let codeBuf: string[] = [];

    for (const line of lines) {
      if (line.trim().startsWith("```")) {
        if (inCode) {
          out.push({ type: "code", text: codeBuf.join("\n"), lang: codeLang });
          inCode = false;
          codeBuf = [];
          codeLang = "";
        } else {
          inCode = true;
          codeLang = line.trim().slice(3).trim();
        }
        continue;
      }
      if (inCode) {
        codeBuf.push(line);
        continue;
      }
      if (line.startsWith("### ")) {
        out.push({ type: "h3", text: line.slice(4) });
      } else if (line.startsWith("## ")) {
        out.push({ type: "h2", text: line.slice(3) });
      } else if (line.startsWith("# ")) {
        out.push({ type: "h1", text: line.slice(2) });
      } else if (line.trim().startsWith("- ") || line.trim().startsWith("* ")) {
        out.push({ type: "li", text: line.trim().slice(2) });
      } else if (line.trim() === "---") {
        out.push({ type: "hr", text: "" });
      } else if (line.trim() === "") {
        out.push({ type: "spacer", text: "" });
      } else {
        out.push({ type: "p", text: line });
      }
    }
    if (inCode && codeBuf.length > 0) {
      out.push({ type: "code", text: codeBuf.join("\n"), lang: codeLang });
    }
    return out;
  }, [content]);

  return (
    <div className="p-5 space-y-2 text-sm text-zinc-300 leading-relaxed overflow-y-auto h-full">
      {blocks.map((b, i) => {
        if (b.type === "h1") {
          return (
            <h1 key={i} className="text-lg font-bold text-zinc-100 pt-1 pb-1 border-b border-white/10">
              {b.text}
            </h1>
          );
        }
        if (b.type === "h2") {
          return (
            <h2 key={i} className="text-base font-semibold text-violet-200 pt-2">
              {b.text}
            </h2>
          );
        }
        if (b.type === "h3") {
          return (
            <h3 key={i} className="text-sm font-semibold text-zinc-200 pt-1">
              {b.text}
            </h3>
          );
        }
        if (b.type === "li") {
          return (
            <div key={i} className="flex gap-2 pl-2 text-xs text-zinc-300">
              <span className="text-violet-400">•</span>
              <span>{b.text}</span>
            </div>
          );
        }
        if (b.type === "code") {
          return (
            <pre
              key={i}
              className="p-3 rounded-lg bg-[#09080d] border border-white/10 font-mono text-xs text-violet-200 overflow-x-auto"
            >
              {b.text}
            </pre>
          );
        }
        if (b.type === "hr") {
          return <hr key={i} className="border-white/10 my-2" />;
        }
        if (b.type === "spacer") {
          return <div key={i} className="h-1" />;
        }
        return (
          <p key={i} className="text-xs text-zinc-300">
            {b.text}
          </p>
        );
      })}
    </div>
  );
}
