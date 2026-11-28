//! The `GetAlbumMedium` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetAlbumMediumCommand {
    album_id: NumericID,
    caller_id: NumericID,
    medium_index: u8,
}

impl GetAlbumMediumCommand {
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
pub(crate) struct GetAlbumMediumResponse {
    album_id: NumericID,
    medium_index: u8,
    medium_type: String,
    track_count: usize,
}

impl GetAlbumMediumResponse {
    #[must_use]
    pub(crate) fn album_id(&self) -> NumericID {
        self.album_id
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
        album_id: NumericID,
        medium_index: u8,
        medium_type: String,
        track_count: usize,
    ) -> Self {
        Self {
            album_id,
            medium_index,
            medium_type,
            track_count,
        }
    }

    #[must_use]
    pub(crate) fn track_count(&self) -> usize {
        self.track_count
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum GetAlbumMediumError {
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
pub(crate) trait GetAlbumMediumUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: GetAlbumMediumCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<GetAlbumMediumResponse, GetAlbumMediumError>>
                + Send
                + 'future,
        >,
    >;
}
