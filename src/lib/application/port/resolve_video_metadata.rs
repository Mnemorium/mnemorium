//! The `ResolveVideoMetadata` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;
use crate::domain::model::{MediaMetadata, Target};

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ResolveVideoMetadataCommand {
    caller_id: NumericID,
    target: Target,
}

impl ResolveVideoMetadataCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn new(caller_id: NumericID, target: Target) -> Self {
        Self { caller_id, target }
    }

    #[must_use]
    pub(crate) fn target(&self) -> &Target {
        &self.target
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ResolveVideoMetadataResponse {
    metadata: MediaMetadata,
}

impl ResolveVideoMetadataResponse {
    #[must_use]
    pub(crate) fn metadata(&self) -> &MediaMetadata {
        &self.metadata
    }

    #[must_use]
    pub(crate) fn new(metadata: MediaMetadata) -> Self {
        Self { metadata }
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum ResolveVideoMetadataError {
    #[error("the reference does not resolve to the requested kind")]
    KindMismatch,
    #[error("the caller does not exist")]
    NoSuchCaller,
    #[error("video identification is not available")]
    NotPermitted,
    #[error("the reference does not resolve to the requested episode position")]
    PositionMismatch,
    #[error("no video metadata provider is configured")]
    Unavailable,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait ResolveVideoMetadataUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: ResolveVideoMetadataCommand,
    ) -> Pin<
        Box<
            dyn Future<
                    Output = Result<
                        Option<ResolveVideoMetadataResponse>,
                        ResolveVideoMetadataError,
                    >,
                > + Send
                + 'future,
        >,
    >;
}
