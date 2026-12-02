pub mod adapters;
pub mod error;
pub mod models;
pub mod secrets;
pub mod store;
pub mod sync;

pub use error::{Result, SpecBoxError};
pub use models::{
    GlobalConfig, McpRegistry, McpServer, MemoryEntry, MemoryScope, MemoryStore, Profile,
    ProjectConfig, ResolvedBundle, RuleEntry, SkillEntry, SkillSyncMode, SyncState, TargetId,
};
pub use secrets::{get_secret, list_secret_keys, remove_secret, set_secret};
pub use store::Store;
pub use sync::{doctor, import_from_targets, sync_all, DoctorCheck, ImportReport, SyncReport};
