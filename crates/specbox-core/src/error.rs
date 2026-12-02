use std::path::PathBuf;
use thiserror::Error;

/// Errors returned by `specbox-core` operations.
#[derive(Debug, Error)]
pub enum SpecBoxError {
    #[error("SpecBox is not initialized at {0}. Run `specbox init` first.")]
    NotInitialized(PathBuf),

    #[error("Could not determine home directory")]
    NoHomeDir,

    #[error("Item '{0}' not found")]
    NotFound(String),

    #[error("Item '{0}' already exists")]
    AlreadyExists(String),

    #[error("Invalid configuration: {0}")]
    InvalidConfig(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("TOML parse error: {0}")]
    TomlDe(#[from] toml::de::Error),

    #[error("TOML serialize error: {0}")]
    TomlSer(#[from] toml::ser::Error),

    #[error("JSON error: {0}")]
    Json(#[from] serde_json::Error),
}

pub type Result<T> = std::result::Result<T, SpecBoxError>;
