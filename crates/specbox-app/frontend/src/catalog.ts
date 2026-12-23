import type { SdkLanguage } from "./types";

export const LANGUAGE_OPTIONS: { id: SdkLanguage; label: string }[] = [
  { id: "type-script", label: "TypeScript" },
  { id: "java-script", label: "JavaScript" },
  { id: "python", label: "Python" },
  { id: "rust", label: "Rust" },
  { id: "go", label: "Go" },
  { id: "java", label: "Java" },
  { id: "c-sharp", label: "C# / .NET" },
  { id: "cpp", label: "C / C++" },
  { id: "ruby", label: "Ruby" },
  { id: "php", label: "PHP" },
  { id: "swift", label: "Swift" },
  { id: "kotlin", label: "Kotlin" },
  { id: "dart", label: "Dart" },
  { id: "elixir", label: "Elixir" },
  { id: "other", label: "Other" },
];

export interface SdkPreset {
  id: string;
  name: string;
  language: SdkLanguage;
  package: string;
  envKey?: string;
  notes?: string;
}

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

export interface RulePreset {
  name: string;
  description: string;
  content: string;
}

export interface AgentPreset {
  id: string;
  displayName: string;
  description: string;
  mcpConfigPath: string;
  mcpFormat: "standard-json" | "opencode-json" | "codex-toml" | "vscode-json";
  skillsDir?: string;
  instructionsFile?: string;
}

export interface ToolPreset {
  tool: string;
  mcp: string;
  category: string;
  description: string;
  risk: "safe" | "write" | "destructive";
}

export interface EnvPreset {
  id: string;
  name: string;
  kind: "local" | "docker" | "wsl" | "worktree" | "devcontainer" | "custom";
  target: string;
  path?: string;
  notes: string;
}

export const MCP_CATALOG: McpPreset[] = [
  {
    name: "filesystem",
    description: "Read, write, search, and manage local files within allowed directories",
    command: "npx",
    args: ["-y", "@modelcontextprotocol/server-filesystem", "."],
  },
  {
    name: "github",
    description: "GitHub repositories, PRs, issues, branches, and code search",
    command: "npx",
    args: ["-y", "@modelcontextprotocol/server-github"],
    env: { GITHUB_PERSONAL_ACCESS_TOKEN: "${secret:GITHUB_TOKEN}" },
  },
  {
    name: "gitlab",
    description: "GitLab projects, merge requests, issues, and pipelines",
    command: "npx",
    args: ["-y", "@modelcontextprotocol/server-gitlab"],
    env: { GITLAB_PERSONAL_ACCESS_TOKEN: "${secret:GITLAB_TOKEN}" },
  },
  {
    name: "playwright",
    description: "Browser automation, screenshots, and end-to-end web testing",
    command: "npx",
    args: ["-y", "@playwright/mcp@latest"],
  },
  {
    name: "puppeteer",
    description: "Headless Chrome browser navigation, DOM inspection, and screenshots",
    command: "npx",
    args: ["-y", "@modelcontextprotocol/server-puppeteer"],
  },
  {
    name: "context7",
    description: "Up-to-date library documentation and version-accurate code examples",
    command: "npx",
    args: ["-y", "@upstash/context7-mcp@latest"],
  },
  {
    name: "sequential-thinking",
    description: "Structured step-by-step reasoning and hypothesis verification",
    command: "npx",
    args: ["-y", "@modelcontextprotocol/server-sequential-thinking"],
  },
  {
    name: "postgres",
    description: "Read-only SQL querying and database schema inspection",
    command: "npx",
    args: ["-y", "@modelcontextprotocol/server-postgres", "postgresql://localhost:5432/postgres"],
  },
  {
    name: "sqlite",
    description: "Query and inspect local SQLite databases",
    command: "uvx",
    args: ["mcp-server-sqlite", "--db-path", "./data.db"],
  },
  {
    name: "memory",
    description: "Knowledge graph persistent memory across sessions",
    command: "npx",
    args: ["-y", "@modelcontextprotocol/server-memory"],
  },
  {
    name: "fetch",
    description: "Fetch web pages and convert HTML to clean Markdown for LLMs",
    command: "uvx",
    args: ["mcp-server-fetch"],
  },
  {
    name: "brave-search",
    description: "Web and local search via Brave Search API",
    command: "npx",
    args: ["-y", "@modelcontextprotocol/server-brave-search"],
    env: { BRAVE_API_KEY: "${secret:BRAVE_API_KEY}" },
  },
  {
    name: "slack",
    description: "Read channels, post messages, and search Slack workspace history",
    command: "npx",
    args: ["-y", "@modelcontextprotocol/server-slack"],
    env: { SLACK_BOT_TOKEN: "${secret:SLACK_BOT_TOKEN}" },
  },
  {
    name: "linear",
    description: "Manage Linear issues, cycles, and project roadmaps",
    command: "npx",
    args: ["-y", "mcp-linear"],
    env: { LINEAR_API_KEY: "${secret:LINEAR_API_KEY}" },
  },
  {
    name: "sentry",
    description: "Inspect Sentry issues, stack traces, and release health",
    command: "uvx",
    args: ["mcp-server-sentry"],
    env: { SENTRY_AUTH_TOKEN: "${secret:SENTRY_AUTH_TOKEN}" },
  },
  {
    name: "docker",
    description: "Inspect and manage local Docker containers, images, and logs",
    command: "uvx",
    args: ["mcp-server-docker"],
  },
  {
    name: "notion",
    description: "Search, read, and update Notion pages and databases",
    command: "npx",
    args: ["-y", "@notionhq/notion-mcp-server"],
    env: { OPENAPI_MCP_HEADERS: "${secret:NOTION_TOKEN}" },
  },
  {
    name: "supabase",
    description: "Manage Supabase Postgres databases, edge functions, and auth",
    command: "npx",
    args: ["-y", "@supabase/mcp-server-supabase"],
    env: { SUPABASE_ACCESS_TOKEN: "${secret:SUPABASE_ACCESS_TOKEN}" },
  },
  {
    name: "cloudflare",
    description: "Manage Cloudflare Workers, KV, R2, and D1 databases",
    command: "npx",
    args: ["-y", "@cloudflare/mcp-server-cloudflare"],
    env: { CLOUDFLARE_API_TOKEN: "${secret:CLOUDFLARE_API_TOKEN}" },
  },
  {
    name: "redis",
    description: "Inspect keys, run queries, and manage Redis caches",
    command: "npx",
    args: ["-y", "@modelcontextprotocol/server-redis", "redis://localhost:6379"],
  },
  {
    name: "stripe",
    description: "Inspect Stripe customers, payments, and subscriptions",
    command: "npx",
    args: ["-y", "@stripe/mcp"],
    env: { STRIPE_SECRET_KEY: "${secret:STRIPE_SECRET_KEY}" },
  },
];

export const SKILL_CATALOG: SkillPreset[] = [
  {
    name: "sql-optimizer",
    description: "Analyze SQL queries, indexes, and EXPLAIN plans for Postgres/SQLite",
    content: `---\nname: sql-optimizer\ndescription: Analyze SQL queries, indexes, and EXPLAIN plans\n---\n\n# SQL Optimizer\n- Check EXPLAIN ANALYZE before adding indexes.\n- Prefer parameterized queries and avoid N+1 loops.\n`,
  },
  {
    name: "docker-compose",
    description: "Author secure multi-stage Dockerfiles and compose stacks",
    content: `---\nname: docker-compose\ndescription: Author secure multi-stage Dockerfiles and compose stacks\n---\n\n# Docker & Compose\n- Use slim/alpine multi-stage builds.\n- Never bake secrets into image layers.\n`,
  },
  {
    name: "ci-cd-github",
    description: "Write fast, cached GitHub Actions workflows with security gates",
    content: `---\nname: ci-cd-github\ndescription: Write fast, cached GitHub Actions workflows\n---\n\n# GitHub Actions CI\n- Cache dependencies and pin action versions.\n- Run lint, unit tests, and security audit on every PR.\n`,
  },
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
    name: "typescript-architect",
    description: "Design strict, type-safe TypeScript modules and React components",
    content: `---
name: typescript-architect
description: Design strict, type-safe TypeScript modules and React components
---

# TypeScript Architect

- Avoid \`any\`; use discriminated unions and \`unknown\` with type guards.
- Keep components small, pure, and single-responsibility.
- Colocate types and API clients with their feature modules.
`,
  },
  {
    name: "python-fastapi",
    description: "Build async FastAPI services with Pydantic v2 validation and pytest",
    content: `---
name: python-fastapi
description: Build async FastAPI services with Pydantic v2 validation and pytest
---

# Python FastAPI Guide

- Use Pydantic v2 \`BaseModel\` schemas for all request/response contracts.
- Keep route handlers thin; push business logic into service modules.
- Write async pytest tests using \`httpx.AsyncClient\`.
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
  {
    name: "test-writer",
    description: "Write high-signal unit and integration tests for edge cases",
    content: `---
name: test-writer
description: Write high-signal unit and integration tests for edge cases
---

# Test Writer

- Cover happy path, boundary values, and error paths.
- Use isolated temporary directories or mocks; never mutate user state.
- Assert exact outputs and error variants rather than only checking success.
`,
  },
  {
    name: "sql-optimizer",
    description: "Analyze SQL queries, indexes, and N+1 patterns",
    content: `---
name: sql-optimizer
description: Analyze SQL queries, indexes, and N+1 patterns
---

# SQL Optimizer

- Inspect \`EXPLAIN ANALYZE\` before adding indexes.
- Eliminate N+1 queries with joins or batched \`IN\` lookups.
- Prefer parameterized queries over string interpolation.
`,
  },
  {
    name: "bug-triage",
    description: "Root-cause bugs systematically from logs, stack traces, and repro steps",
    content: `---
name: bug-triage
description: Root-cause bugs systematically from logs, stack traces, and repro steps
---

# Bug Triage

1. Reproduce the failure with a minimal test or command.
2. Trace the failing value back to its source.
3. Fix the root cause (not just the symptom) and add a regression test.
`,
  },
];

export const RULE_CATALOG: RulePreset[] = [
  {
    name: "concise-responses",
    description: "Keep assistant responses direct, accurate, and free of filler",
    content: "Keep responses concise. Cite exact file paths and observed command results; never guess untested behavior.",
  },
  {
    name: "no-secrets-in-code",
    description: "Never hardcode API keys, tokens, or passwords in source or config",
    content: "Never write plaintext API keys, tokens, or passwords into files. Always use `${secret:KEY}` or environment variables.",
  },
  {
    name: "test-before-done",
    description: "Always run relevant tests and builds after the final edit",
    content: "Always run the project's build and test suite after making your final edit and report exact pass/fail counts.",
  },
  {
    name: "strict-typescript",
    description: "Enforce strict TypeScript without any or unsafe casts",
    content: "Use strict TypeScript: no `any`, no non-null assertions without guards, and handle all error branches explicitly.",
  },
  {
    name: "idiomatic-rust",
    description: "Prefer Result/Option propagation, shallow nesting, and zero warnings",
    content: "Write idiomatic Rust: propagate errors with `?`, avoid `.unwrap()` in library code, and keep `cargo test` warning-free.",
  },
  {
    name: "minimal-diffs",
    description: "Keep edits focused and preserve unrelated comments and formatting",
    content: "Make minimal, surgical edits. Preserve existing comments and docstrings unrelated to the requested change.",
  },
  {
    name: "clean-git-commits",
    description: "Use Conventional Commits (feat:, fix:, perf:, chore:)",
    content: "Format commit messages using Conventional Commits (`feat:`, `fix:`, `perf:`, `docs:`, `ci:`, `chore:`).",
  },
  {
    name: "security-first",
    description: "Validate file paths, sanitize inputs, and enforce least privilege",
    content: "Validate all external paths against traversal (`..`), sanitize shell/SQL inputs, and apply least-privilege tool access.",
  },
];

export const AGENT_CATALOG: AgentPreset[] = [
  {
    id: "zed",
    displayName: "Zed AI",
    description: "Zed editor built-in AI assistant MCP configuration",
    mcpConfigPath: "~/.config/zed/settings.json",
    mcpFormat: "standard-json",
  },
  {
    id: "roo-code",
    displayName: "Roo Code",
    description: "Roo Code VS Code autonomous agent extension",
    mcpConfigPath: "~/.roo/mcp.json",
    mcpFormat: "standard-json",
    skillsDir: "~/.roo/skills",
    instructionsFile: "~/.roo/rules/specbox.md",
  },
  {
    id: "continue-dev",
    displayName: "Continue.dev",
    description: "Continue open-source AI code assistant",
    mcpConfigPath: "~/.continue/mcp.json",
    mcpFormat: "standard-json",
    instructionsFile: "~/.continue/rules/specbox.md",
  },
  {
    id: "goose",
    displayName: "Block Goose",
    description: "Goose local extensible AI agent",
    mcpConfigPath: "~/.config/goose/mcp.json",
    mcpFormat: "standard-json",
  },
  {
    id: "amazon-q",
    displayName: "Amazon Q CLI",
    description: "AWS Amazon Q Developer CLI agent",
    mcpConfigPath: "~/.aws/amazonq/mcp.json",
    mcpFormat: "standard-json",
  },
  {
    id: "trae",
    displayName: "Trae IDE",
    description: "Trae AI IDE MCP and rules configuration",
    mcpConfigPath: "~/.trae/mcp.json",
    mcpFormat: "standard-json",
    instructionsFile: "~/.trae/rules/specbox.md",
  },
  {
    id: "amp",
    displayName: "Sourcegraph Amp",
    description: "Sourcegraph Amp coding agent",
    mcpConfigPath: "~/.config/amp/mcp.json",
    mcpFormat: "standard-json",
    instructionsFile: "~/.config/amp/AGENTS.md",
  },
  {
    id: "kilo-code",
    displayName: "Kilo Code",
    description: "Kilo Code VS Code agent",
    mcpConfigPath: "~/.kilocode/mcp.json",
    mcpFormat: "standard-json",
  },
];

export const TOOL_CATALOG: ToolPreset[] = [
  { tool: "read_file", mcp: "filesystem", category: "Filesystem", description: "Read file contents from allowed workspace paths", risk: "safe" },
  { tool: "write_file", mcp: "filesystem", category: "Filesystem", description: "Create or overwrite a file on disk", risk: "write" },
  { tool: "search_files", mcp: "filesystem", category: "Filesystem", description: "Recursively search files by glob pattern", risk: "safe" },
  { tool: "get_file_contents", mcp: "github", category: "Git/GitHub", description: "Read files or directories from a GitHub repo", risk: "safe" },
  { tool: "create_pull_request", mcp: "github", category: "Git/GitHub", description: "Open a pull request on GitHub", risk: "write" },
  { tool: "push_files", mcp: "github", category: "Git/GitHub", description: "Push multiple file commits directly to a branch", risk: "destructive" },
  { tool: "browser_navigate", mcp: "playwright", category: "Browser", description: "Navigate browser tab to a URL", risk: "safe" },
  { tool: "browser_click", mcp: "playwright", category: "Browser", description: "Click an element on the active web page", risk: "write" },
  { tool: "resolve-library-id", mcp: "context7", category: "Docs", description: "Resolve a library name to its Context7 docs ID", risk: "safe" },
  { tool: "query-docs", mcp: "context7", category: "Docs", description: "Fetch up-to-date documentation snippets", risk: "safe" },
  { tool: "sequentialthinking", mcp: "sequential-thinking", category: "Reasoning", description: "Run structured multi-step reasoning", risk: "safe" },
  { tool: "query", mcp: "postgres", category: "Database", description: "Execute read-only SQL SELECT queries", risk: "safe" },
  { tool: "fetch", mcp: "fetch", category: "Web", description: "Fetch a URL and extract Markdown content", risk: "safe" },
  { tool: "specbox_overview", mcp: "specbox", category: "SpecBox", description: "Inspect active profile, workspaces, and stack counts", risk: "safe" },
  { tool: "specbox_list_tools", mcp: "specbox", category: "SpecBox", description: "List all allowed MCP tools across servers", risk: "safe" },
  { tool: "specbox_list_languages", mcp: "specbox", category: "SpecBox", description: "List supported programming languages, runtimes, and SDKs", risk: "safe" },
];

export const SDK_CATALOG: SdkPreset[] = [
  { id: "mcp-ts", name: "MCP TypeScript SDK", language: "type-script", package: "@modelcontextprotocol/sdk", notes: "Official TypeScript MCP client & server SDK" },
  { id: "mcp-py", name: "MCP Python SDK", language: "python", package: "mcp", notes: "Official Python MCP & FastMCP SDK" },
  { id: "rmcp", name: "Rust MCP SDK", language: "rust", package: "rmcp", notes: "Official Rust async MCP SDK" },
  { id: "mcp-go", name: "Go MCP SDK", language: "go", package: "github.com/mark3labs/mcp-go", notes: "Popular Go MCP server/client SDK" },
  { id: "mcp-java", name: "MCP Java SDK", language: "java", package: "io.modelcontextprotocol.sdk:mcp", notes: "Official Java MCP client & server SDK" },
  { id: "mcp-csharp", name: "MCP C# / .NET SDK", language: "c-sharp", package: "ModelContextProtocol", notes: "Official .NET MCP NuGet package" },
  { id: "mcp-swift", name: "MCP Swift SDK", language: "swift", package: "modelcontextprotocol/swift-sdk", notes: "Official Swift MCP SDK" },
  { id: "mcp-ruby", name: "MCP Ruby SDK", language: "ruby", package: "mcp", notes: "Official Ruby MCP gem" },
  { id: "mcp-php", name: "MCP PHP SDK", language: "php", package: "php-mcp/server", notes: "PHP MCP server & client SDK" },
  { id: "openai-ts", name: "OpenAI JS/TS SDK", language: "type-script", package: "openai", envKey: "OPENAI_API_KEY" },
  { id: "openai-py", name: "OpenAI Python SDK", language: "python", package: "openai", envKey: "OPENAI_API_KEY" },
  { id: "openai-go", name: "OpenAI Go SDK", language: "go", package: "github.com/sashabaranov/go-openai", envKey: "OPENAI_API_KEY" },
  { id: "openai-java", name: "OpenAI Java SDK", language: "java", package: "com.openai:openai-java", envKey: "OPENAI_API_KEY" },
  { id: "openai-dotnet", name: "OpenAI .NET SDK", language: "c-sharp", package: "OpenAI", envKey: "OPENAI_API_KEY" },
  { id: "openai-rb", name: "OpenAI Ruby SDK", language: "ruby", package: "ruby-openai", envKey: "OPENAI_API_KEY" },
  { id: "openai-php", name: "OpenAI PHP SDK", language: "php", package: "openai-php/client", envKey: "OPENAI_API_KEY" },
  { id: "anthropic-ts", name: "Anthropic TS SDK", language: "type-script", package: "@anthropic-ai/sdk", envKey: "ANTHROPIC_API_KEY" },
  { id: "anthropic-py", name: "Anthropic Python SDK", language: "python", package: "anthropic", envKey: "ANTHROPIC_API_KEY" },
  { id: "anthropic-go", name: "Anthropic Go SDK", language: "go", package: "github.com/anthropics/anthropic-sdk-go", envKey: "ANTHROPIC_API_KEY" },
  { id: "anthropic-swift", name: "Anthropic Swift SDK", language: "swift", package: "SwiftAnthropic", envKey: "ANTHROPIC_API_KEY" },
  { id: "google-genai-ts", name: "Google GenAI TS SDK", language: "type-script", package: "@google/genai", envKey: "GEMINI_API_KEY" },
  { id: "google-genai-py", name: "Google GenAI Python SDK", language: "python", package: "google-genai", envKey: "GEMINI_API_KEY" },
  { id: "google-genai-go", name: "Google GenAI Go SDK", language: "go", package: "google.golang.org/genai", envKey: "GEMINI_API_KEY" },
  { id: "google-genai-dart", name: "Google GenAI Dart SDK", language: "dart", package: "google_generative_ai", envKey: "GEMINI_API_KEY" },
  { id: "vercel-ai", name: "Vercel AI SDK", language: "type-script", package: "ai", notes: "Unified TypeScript streaming & tool-calling SDK" },
  { id: "langchain-py", name: "LangChain Python", language: "python", package: "langchain" },
  { id: "langgraph-py", name: "LangGraph Python", language: "python", package: "langgraph" },
  { id: "llamaindex-py", name: "LlamaIndex Python", language: "python", package: "llama-index" },
  { id: "spring-ai", name: "Spring AI", language: "java", package: "org.springframework.ai:spring-ai-core", notes: "Spring Boot AI & MCP integration" },
  { id: "langchain4j", name: "LangChain4j", language: "java", package: "dev.langchain4j:langchain4j", notes: "Java/Kotlin LLM & tool orchestration" },
  { id: "koog-kt", name: "Koog Kotlin Agent SDK", language: "kotlin", package: "ai.koog:koog-agents", notes: "Kotlin-first AI agent framework" },
  { id: "semantic-kernel", name: "Microsoft Semantic Kernel", language: "c-sharp", package: "Microsoft.SemanticKernel", notes: ".NET AI orchestration & plugins SDK" },
  { id: "rig-rust", name: "Rig Rust AI SDK", language: "rust", package: "rig-core", notes: "Modular Rust LLM & agent library" },
  { id: "llama-cpp", name: "llama.cpp (C/C++)", language: "cpp", package: "llama.cpp", notes: "Local C/C++ LLM inference engine" },
  { id: "langchain-ex", name: "Elixir LangChain", language: "elixir", package: "langchain", notes: "Elixir/OTP LLM tool-calling library" },
];

export const ENV_CATALOG: EnvPreset[] = [
  { id: "env-node-22", name: "Node.js 22 LTS", kind: "local", target: "node@22 + npm/pnpm", notes: "Frontend, TypeScript/JS MCPs, and Vite builds" },
  { id: "env-rust-stable", name: "Rust Stable", kind: "local", target: "rustc + cargo", notes: "Systems, CLI, and Tauri desktop builds" },
  { id: "env-python-uv", name: "Python 3.12 + uv", kind: "local", target: "python3.12 + uv/uvx", notes: "Fast Python virtualenvs and uvx MCP servers" },
  { id: "env-go", name: "Go Toolchain", kind: "local", target: "go@1.23", notes: "Go services and CLI tooling" },
  { id: "env-java-21", name: "Java 21 LTS + Maven/Gradle", kind: "local", target: "java@21 + mvn/gradle", notes: "JVM, Spring AI, and Kotlin builds" },
  { id: "env-dotnet-9", name: ".NET 9 SDK", kind: "local", target: "dotnet@9", notes: "C#, F#, and Semantic Kernel apps" },
  { id: "env-cpp-clang", name: "C/C++ Clang + CMake", kind: "local", target: "clang + cmake", notes: "Native C/C++ builds and llama.cpp" },
  { id: "env-bun", name: "Bun Runtime", kind: "local", target: "bun@latest", notes: "Fast JS/TS runtime and package manager" },
  { id: "env-postgres-local", name: "Local Postgres 16", kind: "local", target: "postgres:16 (localhost:5432)", notes: "Local relational database for dev & MCP" },
];

export const SANDBOX_CATALOG: EnvPreset[] = [
  { id: "sb-docker-node22", name: "Node 22 Alpine Sandbox", kind: "docker", target: "node:22-alpine", notes: "Lightweight isolated Node.js container" },
  { id: "sb-docker-rust", name: "Rust Slim Sandbox", kind: "docker", target: "rust:1-slim", notes: "Isolated Cargo build & test container" },
  { id: "sb-docker-python", name: "Python 3.12 Sandbox", kind: "docker", target: "python:3.12-slim", notes: "Isolated Python AI/agent sandbox" },
  { id: "sb-docker-go", name: "Go 1.23 Alpine Sandbox", kind: "docker", target: "golang:1.23-alpine", notes: "Isolated Go build & test container" },
  { id: "sb-docker-java", name: "Java 21 Temurin Sandbox", kind: "docker", target: "eclipse-temurin:21-jdk", notes: "Isolated JVM / Maven / Gradle container" },
  { id: "sb-docker-dotnet", name: ".NET 9 SDK Sandbox", kind: "docker", target: "mcr.microsoft.com/dotnet/sdk:9.0", notes: "Isolated C# / .NET build container" },
  { id: "sb-docker-ubuntu", name: "Ubuntu 24.04 Sandbox", kind: "docker", target: "ubuntu:24.04", notes: "Clean Linux container for shell/agent testing" },
  { id: "sb-wsl-ubuntu", name: "WSL2 Ubuntu 24.04", kind: "wsl", target: "Ubuntu-24.04", notes: "Linux subsystem environment on Windows" },
  { id: "sb-worktree", name: "Git Worktree Sandbox", kind: "worktree", target: "git worktree", path: ".worktrees/sandbox", notes: "Isolated branch checkout without duplicating .git" },
  { id: "sb-devcontainer-ts", name: "DevContainer (TypeScript)", kind: "devcontainer", target: "mcr.microsoft.com/devcontainers/typescript-node:22", notes: "Reproducible VS Code / GitHub Codespaces sandbox" },
  { id: "sb-devcontainer-rust", name: "DevContainer (Rust)", kind: "devcontainer", target: "mcr.microsoft.com/devcontainers/rust:1", notes: "Reproducible Rust DevContainer sandbox" },
];
