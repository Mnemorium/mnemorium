//! The `EnsureStorageDirectories` use-case port.

use std::future::Future;
use std::pin::Pin;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub(crate) struct EnsureStorageDirectoriesCommand {
    required: bool,
    wait_seconds: u64,
}

impl EnsureStorageDirectoriesCommand {
    #[must_use]
    pub(crate) fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub(crate) fn required(&self) -> bool {
        self.required
    }

    #[must_use]
    pub(crate) fn wait_seconds(&self) -> u64 {
        self.wait_seconds
    }

    #[must_use]
    pub(crate) fn waiting(mut self, wait_seconds: u64, required: bool) -> Self {
        self.required = required;
        self.wait_seconds = wait_seconds;
        self
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct EnsureStorageDirectoriesResponse {
    media_root_present: bool,
}

impl EnsureStorageDirectoriesResponse {
    #[must_use]
    pub(crate) fn media_root_present(self) -> bool {
        self.media_root_present
    }

    #[must_use]
    pub(crate) fn new(media_root_present: bool) -> Self {
        Self { media_root_present }
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum EnsureStorageDirectoriesError {
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait EnsureStorageDirectoriesUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: EnsureStorageDirectoriesCommand,
    ) -> Pin<
        Box<
            dyn Future<
                    Output = Result<
                        EnsureStorageDirectoriesResponse,
                        EnsureStorageDirectoriesError,
                    >,
                > + Send
                + 'future,
        >,
    >;
}
