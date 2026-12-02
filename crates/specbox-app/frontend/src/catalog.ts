export interface SdkPreset {
  id: string;
  name: string;
  language: "type-script" | "python" | "rust" | "go" | "other";
  package: string;
  envKey?: string;
}

export const SDK_CATALOG: SdkPreset[] = [
  { id: "mcp-ts", name: "MCP TypeScript SDK", language: "type-script", package: "@modelcontextprotocol/sdk" },
  { id: "mcp-py", name: "MCP Python SDK", language: "python", package: "mcp" },
  { id: "openai-ts", name: "OpenAI JS/TS SDK", language: "type-script", package: "openai", envKey: "OPENAI_API_KEY" },
  { id: "anthropic-ts", name: "Anthropic TS SDK", language: "type-script", package: "@anthropic-ai/sdk", envKey: "ANTHROPIC_API_KEY" },
  { id: "google-genai", name: "Google GenAI SDK", language: "type-script", package: "@google/genai", envKey: "GEMINI_API_KEY" },
  { id: "vercel-ai", name: "Vercel AI SDK", language: "type-script", package: "ai" },
  { id: "rmcp", name: "Rust MCP SDK", language: "rust", package: "rmcp" },
];

export interface McpPreset {
  name: string;
  description: string;
  command: string;
  args: string[];
  env?: Record<string, string>;
}

export interface SkillPreset {
  name: string;
  description: string;
  content: string;
}

export const MCP_CATALOG: McpPreset[] = [
  {
    name: "filesystem",
    description: "Read/write local files within allowed directories",
    command: "npx",
    args: ["-y", "@modelcontextprotocol/server-filesystem", "."],
  },
  {
    name: "github",
    description: "GitHub repositories, PRs, issues, and code search",
    command: "npx",
    args: ["-y", "@modelcontextprotocol/server-github"],
    env: { GITHUB_PERSONAL_ACCESS_TOKEN: "${secret:GITHUB_TOKEN}" },
  },
  {
    name: "playwright",
    description: "Browser automation and end-to-end web testing",
    command: "npx",
    args: ["-y", "@playwright/mcp@latest"],
  },
  {
    name: "context7",
    description: "Up-to-date library docs and code examples",
    command: "npx",
    args: ["-y", "@upstash/context7-mcp@latest"],
  },
  {
    name: "sequential-thinking",
    description: "Structured step-by-step problem solving",
    command: "npx",
    args: ["-y", "@modelcontextprotocol/server-sequential-thinking"],
  },
  {
    name: "postgres",
    description: "Read-only SQL querying and schema inspection",
    command: "npx",
    args: ["-y", "@modelcontextprotocol/server-postgres", "postgresql://localhost:5432/postgres"],
  },
];

export const SKILL_CATALOG: SkillPreset[] = [
  {
    name: "rust-reviewer",
    description: "Review Rust code for ownership, error handling, and idiomatic patterns",
    content: `---
name: rust-reviewer
description: Review Rust code for ownership, error handling, and idiomatic patterns
---

# Rust Code Reviewer

When reviewing Rust code:
- Prefer \`thiserror\` for library errors and \`anyhow\` for CLI/binaries.
- Avoid unnecessary \`.clone()\` and \`.unwrap()\` in non-test code.
- Check for blocking I/O inside async contexts.
- Verify public APIs have concise docstrings.
`,
  },
  {
    name: "security-audit",
    description: "Audit code for injection, auth bypass, and secret exposure",
    content: `---
name: security-audit
description: Audit code for injection, auth bypass, and secret exposure
---

# Security Audit

Check every change for:
- Hardcoded API keys, tokens, or credentials.
- Unsanitized shell, SQL, or HTML/DOM inputs.
- Missing authorization checks on mutating endpoints.
- Path traversal in file-handling code.
`,
  },
  {
    name: "pr-summarizer",
    description: "Generate concise, structured pull request summaries",
    content: `---
name: pr-summarizer
description: Generate concise, structured pull request summaries
---

# PR Summarizer

Summarize changes into:
1. **What changed** (bulleted by module)
2. **Why** (motivation / bug fixed)
3. **Verification** (tests and manual checks run)
`,
  },
];
