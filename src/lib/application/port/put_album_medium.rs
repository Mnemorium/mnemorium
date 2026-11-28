//! The `PutAlbumMedium` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;
use crate::domain::model::MusicAlbum;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct PutAlbumMediumCommand {
    album_id: NumericID,
    caller_id: NumericID,
    medium_index: u8,
    medium_type: String,
}

impl PutAlbumMediumCommand {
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
    pub(crate) fn medium_type(&self) -> &str {
        &self.medium_type
    }

    #[must_use]
    pub(crate) fn new(
        caller_id: NumericID,
        album_id: NumericID,
        medium_index: u8,
        medium_type: String,
    ) -> Self {
        Self {
            album_id,
            caller_id,
            medium_index,
            medium_type,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct PutAlbumMediumResponse {
    album: MusicAlbum,
    created: bool,
    medium_index: u8,
}

impl PutAlbumMediumResponse {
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
    pub(crate) fn new(album: MusicAlbum, medium_index: u8, created: bool) -> Self {
        Self {
            album,
            created,
            medium_index,
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum PutAlbumMediumError {
    #[error("the music medium cannot be written")]
    Conflict,
    #[error("the default music album cannot be written")]
    DefaultAlbum,
    #[error("the caller may not manage the library")]
    Forbidden,
    #[error("the medium type must be CD or DIGITAL")]
    InvalidMediumType,
    #[error("a music album with this identifier does not exist")]
    NoSuchAlbum,
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait PutAlbumMediumUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: PutAlbumMediumCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<PutAlbumMediumResponse, PutAlbumMediumError>>
                + Send
                + 'future,
        >,
    >;
}
