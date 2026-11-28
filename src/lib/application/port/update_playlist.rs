//! The `UpdatePlaylist` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::application::FieldUpdate;
use crate::domain::NumericID;
use crate::domain::model::MusicPlaylist;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct UpdatePlaylistCommand {
    add_track: Option<NumericID>,
    caller_id: NumericID,
    cover_image_id: FieldUpdate<NumericID>,
    is_public: Option<bool>,
    name: Option<String>,
    playlist_id: NumericID,
}

impl UpdatePlaylistCommand {
    #[must_use]
    pub(crate) fn add_track(&self) -> Option<NumericID> {
        self.add_track
    }

    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn cover_image_id(&self) -> FieldUpdate<NumericID> {
        self.cover_image_id
    }

    #[must_use]
    pub(crate) fn is_public(&self) -> Option<bool> {
        self.is_public
    }

    #[must_use]
    pub(crate) fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    #[must_use]
    pub(crate) fn new(
        caller_id: NumericID,
        playlist_id: NumericID,
        name: Option<String>,
        is_public: Option<bool>,
        add_track: Option<NumericID>,
        cover_image_id: FieldUpdate<NumericID>,
    ) -> Self {
        Self {
            add_track,
            caller_id,
            cover_image_id,
            is_public,
            name,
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
pub(crate) struct UpdatePlaylistResponse {
    playlist: MusicPlaylist,
}

impl UpdatePlaylistResponse {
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
pub(crate) enum UpdatePlaylistError {
    #[error("the caller may not change this playlist")]
    Forbidden,
    #[error("the cover image is not usable by a playlist")]
    InvalidCover,
    #[error("playlist name must not be empty")]
    InvalidName,
    #[error("the caller already owns a playlist with this name")]
    NameAlreadyExists,
    #[error("playlist name must be at most 100 characters long")]
    NameTooLong,
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("a music playlist with this identifier does not exist")]
    NoSuchPlaylist,
    #[error("a music recording with this identifier does not exist")]
    NoSuchRecording,
    #[error("the recording is already present in the playlist")]
    RecordingAlreadyPresent,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait UpdatePlaylistUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: UpdatePlaylistCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<UpdatePlaylistResponse, UpdatePlaylistError>>
                + Send
                + 'future,
        >,
    >;
}
