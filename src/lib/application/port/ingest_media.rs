//! The `IngestMedia` use-case port.

use std::future::Future;
use std::pin::Pin;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct IngestMediaCommand {
    request: IngestRequest,
}

impl IngestMediaCommand {
    #[must_use]
    pub(crate) fn new(request: IngestRequest) -> Self {
        Self { request }
    }

    #[must_use]
    pub(crate) fn request(&self) -> &IngestRequest {
        &self.request
    }
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct IngestMediaResponse {
    changed: u64,
    completed: u64,
    missing: u64,
    registered: u64,
    removed: u64,
    skipped: u64,
    untouched: u64,
}

impl IngestMediaResponse {
    #[must_use]
    pub(crate) fn changed(&self) -> u64 {
        self.changed
    }

    #[must_use]
    pub(crate) fn completed(&self) -> u64 {
        self.completed
    }

    #[must_use]
    pub(crate) fn missing(&self) -> u64 {
        self.missing
    }

    #[must_use]
    pub(crate) fn new(
        registered: u64,
        completed: u64,
        untouched: u64,
        changed: u64,
        missing: u64,
        removed: u64,
        skipped: u64,
    ) -> Self {
        Self {
            changed,
            completed,
            missing,
            registered,
            removed,
            skipped,
            untouched,
        }
    }

    #[must_use]
    pub(crate) fn registered(&self) -> u64 {
        self.registered
    }

    #[must_use]
    pub(crate) fn removed(&self) -> u64 {
        self.removed
    }

    #[must_use]
    pub(crate) fn skipped(&self) -> u64 {
        self.skipped
    }

    #[must_use]
    pub(crate) fn untouched(&self) -> u64 {
        self.untouched
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) enum IngestRequest {
    Path(String),
    Remove(String),
    Rename { from: String, to: String },
    Scan,
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum IngestMediaError {
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait IngestMediaUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: IngestMediaCommand,
    ) -> Pin<Box<dyn Future<Output = Result<IngestMediaResponse, IngestMediaError>> + Send + 'future>>;
}
