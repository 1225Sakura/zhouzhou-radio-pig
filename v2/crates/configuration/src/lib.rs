//! Configuration documents and library loading.
//!
//! Settings and library data are kept as `serde_json::Value` objects so unknown
//! fields survive a round trip. Legacy v1 migration was intentionally removed.

mod error;
mod settings;
mod store;

pub use error::{ConfigurationError, DataFileKind};
pub use settings::{empty_library, validate_library, AppConfig, SettingsDocument};
pub use store::ConfigurationStore;
