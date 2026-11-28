//! The `PatchAlbumTrack` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::application::FieldUpdate;
use crate::domain::NumericID;
use crate::domain::model::MusicAlbum;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct PatchAlbumTrackCommand {
    album_id: NumericID,
    caller_id: NumericID,
    isrc_code: FieldUpdate<String>,
    medium_index: u8,
    name: FieldUpdate<String>,
    track_index: u8,
}

impl PatchAlbumTrackCommand {
    #[must_use]
    pub(crate) fn album_id(&self) -> NumericID {
        self.album_id
    }

    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn isrc_code(&self) -> &FieldUpdate<String> {
        &self.isrc_code
    }

    #[must_use]
    pub(crate) fn medium_index(&self) -> u8 {
        self.medium_index
    }

    #[must_use]
    pub(crate) fn name(&self) -> &FieldUpdate<String> {
        &self.name
    }

    #[must_use]
    pub(crate) fn new(
        caller_id: NumericID,
        album_id: NumericID,
        medium_index: u8,
        track_index: u8,
        name: FieldUpdate<String>,
        isrc_code: FieldUpdate<String>,
    ) -> Self {
        Self {
            album_id,
            caller_id,
            isrc_code,
            medium_index,
            name,
            track_index,
        }
    }

    #[must_use]
    pub(crate) fn track_index(&self) -> u8 {
        self.track_index
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct PatchAlbumTrackResponse {
    album: MusicAlbum,
    medium_index: u8,
    track_index: u8,
}

impl PatchAlbumTrackResponse {
    #[must_use]
    pub(crate) fn album(&self) -> &MusicAlbum {
        &self.album
    }

    #[must_use]
    pub(crate) fn medium_index(&self) -> u8 {
        self.medium_index
    }

    #[must_use]
    pub(crate) fn new(album: MusicAlbum, medium_index: u8, track_index: u8) -> Self {
        Self {
            album,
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
pub(crate) enum PatchAlbumTrackError {
    #[error("the music recording cannot be written")]
    Conflict,
    #[error("the default music album cannot be written")]
    DefaultAlbum,
    #[error("the caller may not manage the library")]
    Forbidden,
    #[error("the ISRC code must be exactly twelve characters long")]
    InvalidIsrc,
    #[error("the name must not be empty")]
    InvalidName,
    #[error("a music recording with this ISRC code already exists")]
    IsrcAlreadyExists,
    #[error("a music album with this identifier does not exist")]
    NoSuchAlbum,
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("a music medium with this index does not exist")]
    NoSuchMedium,
    #[error("a music track with this index does not exist")]
    NoSuchTrack,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait PatchAlbumTrackUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: PatchAlbumTrackCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<PatchAlbumTrackResponse, PatchAlbumTrackError>>
                + Send
                + 'future,
        >,
    >;
}
