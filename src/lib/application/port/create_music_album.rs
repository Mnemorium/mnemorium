//! The `CreateMusicAlbum` use-case port.

use std::future::Future;
use std::pin::Pin;

use chrono::NaiveDate;

use crate::domain::NumericID;
use crate::domain::model::{MusicAlbum, ProductionType};

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct CreateMusicAlbumCommand {
    caller_id: NumericID,
    cover_image_id: Option<NumericID>,
    genres: Vec<String>,
    music_group_id: NumericID,
    name: String,
    production_type: Option<ProductionType>,
    release_date: Option<NaiveDate>,
}

impl CreateMusicAlbumCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn cover_image_id(&self) -> Option<NumericID> {
        self.cover_image_id
    }

    #[must_use]
    pub(crate) fn genres(&self) -> &[String] {
        &self.genres
    }

    #[must_use]
    pub(crate) fn music_group_id(&self) -> NumericID {
        self.music_group_id
    }

    #[must_use]
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub(crate) fn new(
        caller_id: NumericID,
        name: String,
        music_group_id: NumericID,
        release_date: Option<NaiveDate>,
        production_type: Option<ProductionType>,
        genres: Vec<String>,
        cover_image_id: Option<NumericID>,
    ) -> Self {
        Self {
            caller_id,
            cover_image_id,
            genres,
            music_group_id,
            name,
            production_type,
            release_date,
        }
    }

    #[must_use]
    pub(crate) fn production_type(&self) -> Option<ProductionType> {
        self.production_type
    }

    #[must_use]
    pub(crate) fn release_date(&self) -> Option<NaiveDate> {
        self.release_date
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct CreateMusicAlbumResponse {
    album: MusicAlbum,
    created: bool,
}

impl CreateMusicAlbumResponse {
    #[must_use]
    pub(crate) fn album(&self) -> &MusicAlbum {
        &self.album
    }

    #[must_use]
    pub(crate) fn created(&self) -> bool {
        self.created
    }

    #[must_use]
    pub(crate) fn new(album: MusicAlbum, created: bool) -> Self {
        Self { album, created }
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum CreateMusicAlbumError {
    #[error("the music album cannot be created")]
    Conflict,
    #[error("the caller may not manage the library")]
    Forbidden,
    #[error("a genre identifier must not be empty")]
    InvalidGenre,
    #[error("the name must not be empty")]
    InvalidName,
    #[error("the name is too long")]
    NameTooLong,
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("a music group with this identifier does not exist")]
    NoSuchGroup,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait CreateMusicAlbumUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: CreateMusicAlbumCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<CreateMusicAlbumResponse, CreateMusicAlbumError>>
                + Send
                + 'future,
        >,
    >;
}
