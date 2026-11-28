//! The `ListAlbumTracks` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ListAlbumTracksCommand {
    album_id: NumericID,
    caller_id: NumericID,
    medium_index: u8,
}

impl ListAlbumTracksCommand {
    #[must_use]
    pub(crate) fn album_id(&self) -> NumericID {
        self.album_id
    }

    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn medium_index(&self) -> u8 {
        self.medium_index
    }

    #[must_use]
    pub(crate) fn new(caller_id: NumericID, album_id: NumericID, medium_index: u8) -> Self {
        Self {
            album_id,
            caller_id,
            medium_index,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ListAlbumTracksItem {
    album_id: NumericID,
    file_id: NumericID,
    isrc_code: Option<String>,
    medium_index: u8,
    name: Option<String>,
    recording_id: NumericID,
    track_index: u8,
}

impl ListAlbumTracksItem {
    #[must_use]
    pub(crate) fn album_id(&self) -> NumericID {
        self.album_id
    }

    #[must_use]
    pub(crate) fn file_id(&self) -> NumericID {
        self.file_id
    }

    #[must_use]
    pub(crate) fn isrc_code(&self) -> Option<&str> {
        self.isrc_code.as_deref()
    }

    #[must_use]
    pub(crate) fn medium_index(&self) -> u8 {
        self.medium_index
    }

    #[must_use]
    pub(crate) fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    #[must_use]
    pub(crate) fn new(
        album_id: NumericID,
        medium_index: u8,
        track_index: u8,
        recording_id: NumericID,
        file_id: NumericID,
        name: Option<String>,
        isrc_code: Option<String>,
    ) -> Self {
        Self {
            album_id,
            file_id,
            isrc_code,
            medium_index,
            name,
            recording_id,
            track_index,
        }
    }

    #[must_use]
    pub(crate) fn recording_id(&self) -> NumericID {
        self.recording_id
    }

    #[must_use]
    pub(crate) fn track_index(&self) -> u8 {
        self.track_index
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ListAlbumTracksResponse {
    tracks: Vec<ListAlbumTracksItem>,
}

impl ListAlbumTracksResponse {
    #[must_use]
    pub(crate) fn new(tracks: Vec<ListAlbumTracksItem>) -> Self {
        Self { tracks }
    }

    #[must_use]
    pub(crate) fn tracks(&self) -> &[ListAlbumTracksItem] {
        &self.tracks
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum ListAlbumTracksError {
    #[error("a music album with this identifier does not exist")]
    NoSuchAlbum,
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("a music medium with this index does not exist in this album")]
    NoSuchMedium,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait ListAlbumTracksUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: ListAlbumTracksCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<ListAlbumTracksResponse, ListAlbumTracksError>>
                + Send
                + 'future,
        >,
    >;
}
