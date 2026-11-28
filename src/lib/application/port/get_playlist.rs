//! The `GetPlaylist` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;
use crate::domain::model::MusicPlaylist;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetPlaylistCommand {
    caller_id: NumericID,
    playlist_id: NumericID,
}

impl GetPlaylistCommand {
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

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetPlaylistResponse {
    playlist: MusicPlaylist,
}

impl GetPlaylistResponse {
    #[must_use]
    pub(crate) fn new(playlist: MusicPlaylist) -> Self {
        Self { playlist }
    }

    #[must_use]
    pub(crate) fn playlist(&self) -> &MusicPlaylist {
        &self.playlist
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum GetPlaylistError {
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("a music playlist with this identifier does not exist")]
    NoSuchPlaylist,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait GetPlaylistUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: GetPlaylistCommand,
    ) -> Pin<Box<dyn Future<Output = Result<GetPlaylistResponse, GetPlaylistError>> + Send + 'future>>;
}
