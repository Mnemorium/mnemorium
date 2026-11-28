//! The `IdentifyVideo` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;
use crate::domain::model::{Candidate, VideoKind};

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct IdentifyVideoCommand {
    caller_id: NumericID,
    kind: VideoKind,
    name: String,
}

impl IdentifyVideoCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn kind(&self) -> VideoKind {
        self.kind
    }

    #[must_use]
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub(crate) fn new(caller_id: NumericID, kind: VideoKind, name: String) -> Self {
        Self {
            caller_id,
            kind,
            name,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct IdentifyVideoResponse {
    candidates: Vec<Candidate>,
}

impl IdentifyVideoResponse {
    #[must_use]
    pub(crate) fn candidates(&self) -> &[Candidate] {
        &self.candidates
    }

    #[must_use]
    pub(crate) fn new(candidates: Vec<Candidate>) -> Self {
        Self { candidates }
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum IdentifyVideoError {
    #[error("the caller does not exist")]
    NoSuchCaller,
    #[error("video identification is not available")]
    NotPermitted,
    #[error("no video metadata provider is configured")]
    Unavailable,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait IdentifyVideoUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: IdentifyVideoCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<IdentifyVideoResponse, IdentifyVideoError>> + Send + 'future,
        >,
    >;
}
