//! The `ReapUploads` use-case port.

use std::future::Future;
use std::pin::Pin;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub(crate) struct ReapUploadsCommand;

impl ReapUploadsCommand {
    #[must_use]
    pub(crate) fn new() -> Self {
        Self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub(crate) struct ReapUploadsResponse {
    expired: u64,
    orphaned: u64,
    unsealed: u64,
}

impl ReapUploadsResponse {
    #[must_use]
    pub(crate) fn expired(&self) -> u64 {
        self.expired
    }

    #[must_use]
    pub(crate) fn new(expired: u64, orphaned: u64, unsealed: u64) -> Self {
        Self {
            expired,
            orphaned,
            unsealed,
        }
    }

    #[must_use]
    pub(crate) fn orphaned(&self) -> u64 {
        self.orphaned
    }

    #[must_use]
    pub(crate) fn unsealed(&self) -> u64 {
        self.unsealed
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum ReapUploadsError {
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait ReapUploadsUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: ReapUploadsCommand,
    ) -> Pin<Box<dyn Future<Output = Result<ReapUploadsResponse, ReapUploadsError>> + Send + 'future>>;
}
