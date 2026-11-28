//! The `SetupAttemptLimiter` port.

use std::time::Duration;

#[cfg_attr(test, mockall::automock)]
pub(crate) trait SetupAttemptLimiter: Send + Sync {
    fn check(&self) -> Option<Duration>;
}
