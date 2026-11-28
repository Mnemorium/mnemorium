//! The `ReorderPlaylistTracks` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;
use crate::domain::model::MusicPlaylist;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ReorderPlaylistTracksCommand {
    caller_id: NumericID,
    order: Vec<u32>,
    playlist_id: NumericID,
}

impl ReorderPlaylistTracksCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn new(caller_id: NumericID, playlist_id: NumericID, order: Vec<u32>) -> Self {
        Self {
            caller_id,
            order,
            playlist_id,
        }
    }

    #[must_use]
    pub(crate) fn order(&self) -> &[u32] {
        &self.order
    }

    #[must_use]
    pub(crate) fn playlist_id(&self) -> NumericID {
        self.playlist_id
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ReorderPlaylistTracksResponse {
    playlist: MusicPlaylist,
}

impl ReorderPlaylistTracksResponse {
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
pub(crate) enum ReorderPlaylistTracksError {
    #[error("the caller may not modify this playlist")]
    Forbidden,
    #[error("the requested order is not a valid permutation of the playlist tracks")]
    InvalidOrder,
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("a music playlist with this identifier does not exist")]
    NoSuchPlaylist,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait ReorderPlaylistTracksUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: ReorderPlaylistTracksCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<ReorderPlaylistTracksResponse, ReorderPlaylistTracksError>>
                + Send
                + 'future,
        >,
    >;
}
