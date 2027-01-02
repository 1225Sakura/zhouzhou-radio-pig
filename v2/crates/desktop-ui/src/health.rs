//! Host health / diagnostics bridge shared by native frontends.
//!
//! The concrete provider lives in the `app` crate so the UI crate does not need
//! to know about overlay-server internals. Responses are already redacted by
//! `overlay_server::ServerContext::diagnostics_report`; this module only carries
//! them across the bridge.

use serde_json::Value;

use crate::error::ConsoleError;

/// The only two mutating actions that the host-side diagnostic repair flow may
/// run. They are intentionally narrower than arbitrary host actions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HostFix {
    ReconnectDyHub,
    SyncObsBounds,
}

/// A host-provided, thread-safe source for normalized diagnostics and the two
/// safe repair actions.
pub trait HostHealthProvider: Send + Sync + 'static {
    fn health(&self) -> Result<Value, ConsoleError>;
    fn run_fix(&self, fix: HostFix) -> Result<Value, ConsoleError>;
}
