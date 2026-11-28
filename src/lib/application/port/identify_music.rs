//! The `IdentifyMusic` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;
use crate::domain::model::{MusicCandidate, MusicQuery};

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct IdentifyMusicCommand {
    caller_id: NumericID,
    query: MusicQuery,
}

impl IdentifyMusicCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn new(caller_id: NumericID, query: MusicQuery) -> Self {
        Self { caller_id, query }
    }

    #[must_use]
    pub(crate) fn query(&self) -> &MusicQuery {
        &self.query
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct IdentifyMusicResponse {
    candidates: Vec<MusicCandidate>,
}

impl IdentifyMusicResponse {
    #[must_use]
    pub(crate) fn candidates(&self) -> &[MusicCandidate] {
        &self.candidates
    }

    #[must_use]
    pub(crate) fn new(candidates: Vec<MusicCandidate>) -> Self {
        Self { candidates }
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum IdentifyMusicError {
    #[error("the caller does not exist")]
    NoSuchCaller,
    #[error("music identification is not available")]
    NotPermitted,
    #[error("no music metadata provider is configured")]
    Unavailable,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait IdentifyMusicUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: IdentifyMusicCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<IdentifyMusicResponse, IdentifyMusicError>> + Send + 'future,
        >,
    >;
}
