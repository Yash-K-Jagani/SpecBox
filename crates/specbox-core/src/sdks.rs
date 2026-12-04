use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

use crate::error::{Result, SpecBoxError};
use crate::store::Store;

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "kebab-case")]
pub enum SdkLanguage {
    #[default]
    TypeScript,
    JavaScript,
    Python,
    Rust,
    Go,
    Java,
    CSharp,
    Cpp,
    Ruby,
    Php,
    Swift,
    Kotlin,
    Dart,
    Elixir,
    Other,
}

impl SdkLanguage {
    pub fn from_str_lossy(s: &str) -> Self {
        match s.trim().to_ascii_lowercase().as_str() {
            "typescript" | "type-script" | "ts" => Self::TypeScript,
            "javascript" | "java-script" | "js" => Self::JavaScript,
            "python" | "py" => Self::Python,
            "rust" | "rs" => Self::Rust,
            "go" | "golang" => Self::Go,
            "java" => Self::Java,
            "csharp" | "c-sharp" | "c#" | "cs" | "dotnet" | ".net" => Self::CSharp,
            "cpp" | "c++" | "c" | "cxx" => Self::Cpp,
            "ruby" | "rb" => Self::Ruby,
            "php" => Self::Php,
            "swift" => Self::Swift,
            "kotlin" | "kt" => Self::Kotlin,
            "dart" | "flutter" => Self::Dart,
            "elixir" | "ex" => Self::Elixir,
            "other" => Self::Other,
            _ => Self::TypeScript,
        }
    }

    pub fn label(&self) -> &'static str {
        match self {
            Self::TypeScript => "TypeScript",
            Self::JavaScript => "JavaScript",
            Self::Python => "Python",
            Self::Rust => "Rust",
            Self::Go => "Go",
            Self::Java => "Java",
            Self::CSharp => "C# / .NET",
            Self::Cpp => "C / C++",
            Self::Ruby => "Ruby",
            Self::Php => "PHP",
            Self::Swift => "Swift",
            Self::Kotlin => "Kotlin",
            Self::Dart => "Dart",
            Self::Elixir => "Elixir",
            Self::Other => "Other",
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SdkEntry {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub language: SdkLanguage,
    pub package: String,
    pub version: Option<String>,
    pub docs_url: Option<String>,
    pub env_key: Option<String>,
    pub notes: Option<String>,
    #[serde(default = "default_true")]
    pub enabled: bool,
}

fn default_true() -> bool {
    true
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SdkStore {
    #[serde(default)]
    pub sdks: Vec<SdkEntry>,
}

fn sdks_path(store: &Store) -> PathBuf {
    store.root().join("sdks.toml")
}

pub fn load_sdks(store: &Store) -> Result<SdkStore> {
    let path = sdks_path(store);
    if !path.exists() {
        return Ok(SdkStore::default());
    }
    let raw = fs::read_to_string(path)?;
    Ok(toml::from_str(&raw)?)
}

pub fn save_sdks(store: &Store, data: &SdkStore) -> Result<()> {
    let raw = toml::to_string_pretty(data)?;
    fs::write(sdks_path(store), raw)?;
    Ok(())
}

pub fn upsert_sdk(store: &Store, sdk: SdkEntry) -> Result<()> {
    let mut data = load_sdks(store)?;
    if let Some(existing) = data.sdks.iter_mut().find(|s| s.id == sdk.id) {
        *existing = sdk;
    } else {
        data.sdks.push(sdk);
    }
    save_sdks(store, &data)
}

pub fn remove_sdk(store: &Store, id: &str) -> Result<()> {
    let mut data = load_sdks(store)?;
    let before = data.sdks.len();
    data.sdks.retain(|s| s.id != id);
    if data.sdks.len() == before {
        return Err(SpecBoxError::NotFound(format!("SDK '{id}'")));
    }
    save_sdks(store, &data)
}

fn scan_manifest(
    found: &mut Vec<SdkEntry>,
    raw: &str,
    language: SdkLanguage,
    id_prefix: &str,
    source_label: &str,
    entries: &[(&str, &str, Option<&str>)],
) {
    for &(pkg, name, env_key) in entries {
        if raw.contains(pkg) {
            let slug = pkg.replace(['@', '/', '.', ':'], "-").trim_matches('-').to_string();
            found.push(SdkEntry {
                id: if id_prefix.is_empty() {
                    slug
                } else {
                    format!("{id_prefix}-{slug}")
                },
                name: name.to_string(),
                language,
                package: pkg.to_string(),
                version: None,
                docs_url: None,
                env_key: env_key.map(str::to_string),
                notes: Some(format!("Detected in {source_label}")),
                enabled: true,
            });
        }
    }
}

/// Scans a project directory across polyglot manifests (`package.json`, `Cargo.toml`,
/// `pyproject.toml`, `requirements.txt`, `go.mod`, `pom.xml`, `build.gradle*`, `*.csproj`,
/// `Gemfile`, `composer.json`, `Package.swift`, `pubspec.yaml`, `mix.exs`, `CMakeLists.txt`)
/// for known AI/MCP SDK dependencies.
pub fn detect_workspace_sdks(project_dir: &Path) -> Vec<SdkEntry> {
    let mut found = Vec::new();

    if let Ok(raw) = fs::read_to_string(project_dir.join("package.json")) {
        let lang = if project_dir.join("tsconfig.json").exists() || raw.contains("typescript") {
            SdkLanguage::TypeScript
        } else {
            SdkLanguage::JavaScript
        };
        scan_manifest(
            &mut found,
            &raw,
            lang,
            "",
            "package.json",
            &[
                ("@modelcontextprotocol/sdk", "MCP TypeScript/JS SDK", None),
                ("openai", "OpenAI JS/TS SDK", Some("OPENAI_API_KEY")),
                ("@anthropic-ai/sdk", "Anthropic JS/TS SDK", Some("ANTHROPIC_API_KEY")),
                ("@google/genai", "Google GenAI JS/TS SDK", Some("GEMINI_API_KEY")),
                ("ai", "Vercel AI SDK", None),
                ("@langchain/core", "LangChain JS/TS Core", None),
            ],
        );
    }

    if let Ok(raw) = fs::read_to_string(project_dir.join("Cargo.toml")) {
        scan_manifest(
            &mut found,
            &raw,
            SdkLanguage::Rust,
            "rust",
            "Cargo.toml",
            &[
                ("rmcp", "Rust MCP SDK", None),
                ("async-openai", "Rust OpenAI SDK", Some("OPENAI_API_KEY")),
                ("rig-core", "Rig Rust AI Framework", None),
            ],
        );
    }

    if let Some(raw) = fs::read_to_string(project_dir.join("pyproject.toml"))
        .ok()
        .or_else(|| fs::read_to_string(project_dir.join("requirements.txt")).ok())
    {
        scan_manifest(
            &mut found,
            &raw,
            SdkLanguage::Python,
            "py",
            "Python project",
            &[
                ("mcp", "MCP Python SDK", None),
                ("fastmcp", "FastMCP Python SDK", None),
                ("openai", "OpenAI Python SDK", Some("OPENAI_API_KEY")),
                ("anthropic", "Anthropic Python SDK", Some("ANTHROPIC_API_KEY")),
                ("google-genai", "Google GenAI Python SDK", Some("GEMINI_API_KEY")),
                ("langchain", "LangChain Python", None),
                ("langgraph", "LangGraph Python", None),
                ("llama-index", "LlamaIndex Python", None),
            ],
        );
    }

    if let Ok(raw) = fs::read_to_string(project_dir.join("go.mod")) {
        scan_manifest(
            &mut found,
            &raw,
            SdkLanguage::Go,
            "go",
            "go.mod",
            &[
                ("github.com/mark3labs/mcp-go", "Go MCP SDK", None),
                ("github.com/sashabaranov/go-openai", "Go OpenAI SDK", Some("OPENAI_API_KEY")),
                ("github.com/anthropics/anthropic-sdk-go", "Go Anthropic SDK", Some("ANTHROPIC_API_KEY")),
                ("google.golang.org/genai", "Google GenAI Go SDK", Some("GEMINI_API_KEY")),
            ],
        );
    }

    for (file, lang) in [
        ("pom.xml", SdkLanguage::Java),
        ("build.gradle", SdkLanguage::Java),
        ("build.gradle.kts", SdkLanguage::Kotlin),
    ] {
        if let Ok(raw) = fs::read_to_string(project_dir.join(file)) {
            scan_manifest(
                &mut found,
                &raw,
                lang,
                "jvm",
                file,
                &[
                    ("io.modelcontextprotocol", "MCP Java SDK", None),
                    ("dev.langchain4j", "LangChain4j", None),
                    ("org.springframework.ai", "Spring AI", None),
                    ("openai-java", "OpenAI Java SDK", Some("OPENAI_API_KEY")),
                ],
            );
        }
    }

    if let Ok(entries) = fs::read_dir(project_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().and_then(|e| e.to_str()) == Some("csproj") {
                if let Ok(raw) = fs::read_to_string(&path) {
                    scan_manifest(
                        &mut found,
                        &raw,
                        SdkLanguage::CSharp,
                        "dotnet",
                        ".csproj",
                        &[
                            ("ModelContextProtocol", "MCP C# / .NET SDK", None),
                            ("Microsoft.SemanticKernel", "Microsoft Semantic Kernel", None),
                            ("OpenAI", "OpenAI .NET SDK", Some("OPENAI_API_KEY")),
                        ],
                    );
                }
            }
        }
    }

    if let Ok(raw) = fs::read_to_string(project_dir.join("Gemfile")) {
        scan_manifest(
            &mut found,
            &raw,
            SdkLanguage::Ruby,
            "rb",
            "Gemfile",
            &[
                ("ruby-openai", "Ruby OpenAI SDK", Some("OPENAI_API_KEY")),
                ("anthropic", "Anthropic Ruby SDK", Some("ANTHROPIC_API_KEY")),
                ("mcp", "MCP Ruby SDK", None),
            ],
        );
    }

    if let Ok(raw) = fs::read_to_string(project_dir.join("composer.json")) {
        scan_manifest(
            &mut found,
            &raw,
            SdkLanguage::Php,
            "php",
            "composer.json",
            &[
                ("openai-php/client", "OpenAI PHP SDK", Some("OPENAI_API_KEY")),
                ("php-mcp/server", "PHP MCP Server SDK", None),
            ],
        );
    }

    if let Ok(raw) = fs::read_to_string(project_dir.join("Package.swift")) {
        scan_manifest(
            &mut found,
            &raw,
            SdkLanguage::Swift,
            "swift",
            "Package.swift",
            &[
                ("OpenAI", "Swift OpenAI SDK", Some("OPENAI_API_KEY")),
                ("SwiftAnthropic", "Swift Anthropic SDK", Some("ANTHROPIC_API_KEY")),
                ("MCP", "Swift MCP SDK", None),
            ],
        );
    }

    if let Ok(raw) = fs::read_to_string(project_dir.join("pubspec.yaml")) {
        scan_manifest(
            &mut found,
            &raw,
            SdkLanguage::Dart,
            "dart",
            "pubspec.yaml",
            &[
                ("google_generative_ai", "Google GenAI Dart SDK", Some("GEMINI_API_KEY")),
                ("openai_dart", "OpenAI Dart SDK", Some("OPENAI_API_KEY")),
            ],
        );
    }

    if let Ok(raw) = fs::read_to_string(project_dir.join("mix.exs")) {
        scan_manifest(
            &mut found,
            &raw,
            SdkLanguage::Elixir,
            "ex",
            "mix.exs",
            &[
                ("langchain", "Elixir LangChain", None),
                ("openai_ex", "OpenAI Elixir SDK", Some("OPENAI_API_KEY")),
            ],
        );
    }

    if let Ok(raw) = fs::read_to_string(project_dir.join("vcpkg.json"))
        .or_else(|_| fs::read_to_string(project_dir.join("CMakeLists.txt")))
    {
        scan_manifest(
            &mut found,
            &raw,
            SdkLanguage::Cpp,
            "cpp",
            "C/C++ manifest",
            &[
                ("llama", "llama.cpp", None),
                ("nlohmann_json", "nlohmann/json (C++ MCP/AI)", None),
            ],
        );
    }

    found
}
