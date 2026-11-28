//! The `DeletePlaylist` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct DeletePlaylistCommand {
    caller_id: NumericID,
    playlist_id: NumericID,
}

impl DeletePlaylistCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn new(caller_id: NumericID, playlist_id: NumericID) -> Self {
        Self {
            caller_id,
            playlist_id,
        }
    }

    #[must_use]
    pub(crate) fn playlist_id(&self) -> NumericID {
        self.playlist_id
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum DeletePlaylistError {
    #[error("only the owner may delete a playlist")]
    Forbidden,
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("a music playlist with this identifier does not exist")]
    NoSuchPlaylist,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait DeletePlaylistUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: DeletePlaylistCommand,
    ) -> Pin<Box<dyn Future<Output = Result<(), DeletePlaylistError>> + Send + 'future>>;
}
