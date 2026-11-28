//! The `GetPlaylistTrack` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;
use crate::domain::model::MusicRecording;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetPlaylistTrackCommand {
    caller_id: NumericID,
    playlist_id: NumericID,
    track_index: u32,
}

impl GetPlaylistTrackCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn new(caller_id: NumericID, playlist_id: NumericID, track_index: u32) -> Self {
        Self {
            caller_id,
            playlist_id,
            track_index,
        }
    }

    #[must_use]
    pub(crate) fn playlist_id(&self) -> NumericID {
        self.playlist_id
    }

    #[must_use]
    pub(crate) fn track_index(&self) -> u32 {
        self.track_index
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetPlaylistTrackResponse {
    playlist_id: NumericID,
    track: MusicRecording,
}

impl GetPlaylistTrackResponse {
    #[must_use]
    pub(crate) fn new(playlist_id: NumericID, track: MusicRecording) -> Self {
        Self { playlist_id, track }
    }

    #[must_use]
    pub(crate) fn playlist_id(&self) -> NumericID {
        self.playlist_id
    }

    #[must_use]
    pub(crate) fn track(&self) -> &MusicRecording {
        &self.track
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum GetPlaylistTrackError {
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("a music playlist with this identifier does not exist")]
    NoSuchPlaylist,
    #[error("a playlist track with this index does not exist")]
    NoSuchTrack,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait GetPlaylistTrackUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: GetPlaylistTrackCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<GetPlaylistTrackResponse, GetPlaylistTrackError>>
                + Send
                + 'future,
        >,
    >;
}
