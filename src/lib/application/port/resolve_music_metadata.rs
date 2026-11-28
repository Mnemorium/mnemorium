//! The `ResolveMusicMetadata` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;
use crate::domain::model::{MusicMetadata, MusicTarget};

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ResolveMusicMetadataCommand {
    caller_id: NumericID,
    target: MusicTarget,
}

impl ResolveMusicMetadataCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn new(caller_id: NumericID, target: MusicTarget) -> Self {
        Self { caller_id, target }
    }

    #[must_use]
    pub(crate) fn target(&self) -> &MusicTarget {
        &self.target
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ResolveMusicMetadataResponse {
    metadata: MusicMetadata,
}

impl ResolveMusicMetadataResponse {
    #[must_use]
    pub(crate) fn metadata(&self) -> &MusicMetadata {
        &self.metadata
    }

    #[must_use]
    pub(crate) fn new(metadata: MusicMetadata) -> Self {
        Self { metadata }
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum ResolveMusicMetadataError {
    #[error("the caller does not exist")]
    NoSuchCaller,
    #[error("music identification is not available")]
    NotPermitted,
    #[error("no music metadata provider is configured")]
    Unavailable,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
    #[error("the music metadata provider is not configured")]
    UnknownProvider,
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait ResolveMusicMetadataUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: ResolveMusicMetadataCommand,
    ) -> Pin<
        Box<
            dyn Future<
                    Output = Result<
                        Option<ResolveMusicMetadataResponse>,
                        ResolveMusicMetadataError,
                    >,
                > + Send
                + 'future,
        >,
    >;
}
