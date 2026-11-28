//! The `PutAlbumTrack` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;
use crate::domain::model::MusicAlbum;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct PutAlbumTrackCommand {
    album_id: NumericID,
    caller_id: NumericID,
    medium_index: u8,
    recording_id: NumericID,
    track_index: u8,
}

impl PutAlbumTrackCommand {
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
    pub(crate) fn new(
        caller_id: NumericID,
        album_id: NumericID,
        medium_index: u8,
        track_index: u8,
        recording_id: NumericID,
    ) -> Self {
        Self {
            album_id,
            caller_id,
            medium_index,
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
pub(crate) struct PutAlbumTrackResponse {
    album: MusicAlbum,
    created: bool,
    medium_index: u8,
    track_index: u8,
}

impl PutAlbumTrackResponse {
    #[must_use]
    pub(crate) fn album(&self) -> &MusicAlbum {
        &self.album
    }

    #[must_use]
    pub(crate) fn created(&self) -> bool {
        self.created
    }

    #[must_use]
    pub(crate) fn medium_index(&self) -> u8 {
        self.medium_index
    }

    #[must_use]
    pub(crate) fn new(album: MusicAlbum, medium_index: u8, track_index: u8, created: bool) -> Self {
        Self {
            album,
            created,
            medium_index,
            track_index,
        }
    }

    #[must_use]
    pub(crate) fn track_index(&self) -> u8 {
        self.track_index
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum PutAlbumTrackError {
    #[error("the destination track already holds another recording")]
    Conflict,
    #[error("the default music album cannot be written")]
    DefaultAlbum,
    #[error("the caller may not manage the library")]
    Forbidden,
    #[error("a music album with this identifier does not exist")]
    NoSuchAlbum,
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("a music medium with this index does not exist")]
    NoSuchMedium,
    #[error("a music recording with this identifier does not exist")]
    NoSuchRecording,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait PutAlbumTrackUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: PutAlbumTrackCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<PutAlbumTrackResponse, PutAlbumTrackError>> + Send + 'future,
        >,
    >;
}
