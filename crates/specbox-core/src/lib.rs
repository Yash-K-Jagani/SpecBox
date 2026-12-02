pub mod adapters;
pub mod error;
pub mod models;
pub mod store;
pub mod sync;

pub use error::{Result, SpecBoxError};
pub use models::{
    GlobalConfig, McpRegistry, McpServer, MemoryEntry, MemoryScope, MemoryStore, Profile,
    ProjectConfig, ResolvedBundle, RuleEntry, SkillEntry, SkillSyncMode, SyncState, TargetId,
};
pub use store::Store;
pub use sync::{doctor, import_from_targets, sync_all, DoctorCheck, ImportReport, SyncReport};
