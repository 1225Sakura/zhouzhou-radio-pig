//! Native provider for the desktop host-health bridge.
//!
//! It calls the same in-process overlay-server methods that back the HTTP
//! diagnostics routes, so the console receives the already redacted report
//! without going through a loopback request.

use std::future::Future;

use serde_json::Value;
use tokio::runtime::Handle;
use zhouzhou_desktop_ui::{ConsoleError, HostFix, HostHealthProvider};
use zhouzhou_overlay_server::{now_ms, ServerContext};

pub(super) struct NativeHealthProvider {
    context: ServerContext,
    handle: Handle,
}

impl NativeHealthProvider {
    pub(super) fn new(context: ServerContext, handle: Handle) -> Self {
        Self { context, handle }
    }

    fn block_on<T>(&self, future: impl Future<Output = T>) -> T {
        if Handle::try_current().is_ok() {
            tokio::task::block_in_place(|| self.handle.block_on(future))
        } else {
            self.handle.block_on(future)
        }
    }

    fn fix_error(message: String) -> ConsoleError {
        ConsoleError::new("host-fix-failed", message.clone()).with_detail(message)
    }
}

impl HostHealthProvider for NativeHealthProvider {
    fn health(&self) -> Result<Value, ConsoleError> {
        Ok(self.block_on(self.context.diagnostics_report(now_ms())))
    }

    fn run_fix(&self, fix: HostFix) -> Result<Value, ConsoleError> {
        match fix {
            HostFix::ReconnectDyHub => self
                .context
                .diagnostic_fix_dyhub_reconnect()
                .map_err(Self::fix_error),
            HostFix::SyncObsBounds => self
                .block_on(self.context.diagnostic_fix_obs_sync_bounds())
                .map_err(Self::fix_error),
        }
    }
}
