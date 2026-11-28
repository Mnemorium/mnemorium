//! The `ApplyMusicAlbum` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;
use crate::domain::model::{ExternalRef, MusicAlbum};

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ApplyMusicAlbumCommand {
    album_id: NumericID,
    caller_id: NumericID,
    placements: Vec<AlbumPlacement>,
    reference: ExternalRef,
}

impl ApplyMusicAlbumCommand {
    #[must_use]
    pub(crate) fn album_id(&self) -> NumericID {
        self.album_id
    }

    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn new(
        caller_id: NumericID,
        album_id: NumericID,
        reference: ExternalRef,
        placements: Vec<AlbumPlacement>,
    ) -> Self {
        Self {
            album_id,
            caller_id,
            placements,
            reference,
        }
    }

    #[must_use]
    pub(crate) fn placements(&self) -> &[AlbumPlacement] {
        &self.placements
    }

    #[must_use]
    pub(crate) fn reference(&self) -> &ExternalRef {
        &self.reference
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ApplyMusicAlbumResponse {
    album: MusicAlbum,
}

impl ApplyMusicAlbumResponse {
    #[must_use]
    pub(crate) fn album(&self) -> &MusicAlbum {
        &self.album
    }

    #[must_use]
    pub(crate) fn new(album: MusicAlbum) -> Self {
        Self { album }
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum ApplyMusicAlbumError {
    #[error("the applied metadata conflicts with the stored catalogue")]
    Conflict,
    #[error("the default music album cannot be written")]
    DefaultAlbum,
    #[error("the caller may not manage the library")]
    Forbidden,
    #[error("the request names an invalid placement")]
    InvalidPlacement,
    #[error("the provider reports a work that cannot be applied to an album")]
    InvalidReference,
    #[error("a music album with this identifier does not exist")]
    NoSuchAlbum,
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("the music metadata provider failed")]
    ProviderFailure,
    #[error("no music metadata provider is configured")]
    ProviderUnavailable,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
    #[error("the music metadata provider is not configured")]
    UnknownProvider,
    #[error("the music metadata provider does not know the reference")]
    UnknownReference,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct AlbumPlacement {
    medium_index: u8,
    recording_id: NumericID,
    track_index: u8,
}

impl AlbumPlacement {
    #[must_use]
    pub(crate) fn medium_index(&self) -> u8 {
        self.medium_index
    }

    #[must_use]
    pub(crate) fn new(medium_index: u8, track_index: u8, recording_id: NumericID) -> Self {
        Self {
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

#[cfg_attr(test, mockall::automock)]
pub(crate) trait ApplyMusicAlbumUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: ApplyMusicAlbumCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<ApplyMusicAlbumResponse, ApplyMusicAlbumError>>
                + Send
                + 'future,
        >,
    >;
}
