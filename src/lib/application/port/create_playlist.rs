//! The `CreatePlaylist` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;
use crate::domain::model::MusicPlaylist;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct CreatePlaylistCommand {
    caller_id: NumericID,
    cover_image_id: Option<NumericID>,
    is_public: bool,
    name: String,
}

impl CreatePlaylistCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn cover_image_id(&self) -> Option<NumericID> {
        self.cover_image_id
    }

    #[must_use]
    pub(crate) fn is_public(&self) -> bool {
        self.is_public
    }

    #[must_use]
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub(crate) fn new(
        caller_id: NumericID,
        name: String,
        is_public: bool,
        cover_image_id: Option<NumericID>,
    ) -> Self {
        Self {
            caller_id,
            cover_image_id,
            is_public,
            name,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct CreatePlaylistResponse {
    playlist: MusicPlaylist,
}

impl CreatePlaylistResponse {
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
pub(crate) enum CreatePlaylistError {
    #[error("the caller may not create a playlist")]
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
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait CreatePlaylistUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: CreatePlaylistCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<CreatePlaylistResponse, CreatePlaylistError>>
                + Send
                + 'future,
        >,
    >;
}
