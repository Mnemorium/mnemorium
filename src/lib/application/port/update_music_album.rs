//! The `UpdateMusicAlbum` use-case port.

use std::future::Future;
use std::pin::Pin;

use chrono::NaiveDate;

use crate::application::FieldUpdate;
use crate::domain::NumericID;
use crate::domain::model::{MusicAlbum, ProductionType};

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct UpdateMusicAlbumCommand {
    album_id: NumericID,
    caller_id: NumericID,
    cover_image_id: FieldUpdate<NumericID>,
    genres: Option<Vec<String>>,
    music_group_id: Option<NumericID>,
    name: Option<String>,
    production_type: FieldUpdate<ProductionType>,
    release_date: FieldUpdate<NaiveDate>,
}

impl UpdateMusicAlbumCommand {
    #[must_use]
    pub(crate) fn album_id(&self) -> NumericID {
        self.album_id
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
    pub(crate) fn genres(&self) -> Option<&[String]> {
        self.genres.as_deref()
    }

    #[must_use]
    pub(crate) fn music_group_id(&self) -> Option<NumericID> {
        self.music_group_id
    }

    #[must_use]
    pub(crate) fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    #[must_use]
    pub(crate) fn new(
        caller_id: NumericID,
        album_id: NumericID,
        name: Option<String>,
        music_group_id: Option<NumericID>,
        release_date: FieldUpdate<NaiveDate>,
        production_type: FieldUpdate<ProductionType>,
        genres: Option<Vec<String>>,
        cover_image_id: FieldUpdate<NumericID>,
    ) -> Self {
        Self {
            album_id,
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
    pub(crate) fn production_type(&self) -> FieldUpdate<ProductionType> {
        self.production_type
    }

    #[must_use]
    pub(crate) fn release_date(&self) -> FieldUpdate<NaiveDate> {
        self.release_date
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct UpdateMusicAlbumResponse {
    album: MusicAlbum,
}

impl UpdateMusicAlbumResponse {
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
pub(crate) enum UpdateMusicAlbumError {
    #[error("a music album with this name and group already exists")]
    Conflict,
    #[error("the caller may not manage the library")]
    Forbidden,
    #[error("a genre identifier must not be empty")]
    InvalidGenre,
    #[error("the name must not be empty")]
    InvalidName,
    #[error("the name is too long")]
    NameTooLong,
    #[error("a music album with this identifier does not exist")]
    NoSuchAlbum,
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("a music group with this identifier does not exist")]
    NoSuchGroup,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait UpdateMusicAlbumUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: UpdateMusicAlbumCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<UpdateMusicAlbumResponse, UpdateMusicAlbumError>>
                + Send
                + 'future,
        >,
    >;
}
