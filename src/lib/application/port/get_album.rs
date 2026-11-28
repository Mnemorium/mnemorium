//! The `GetAlbum` use-case port.

use std::future::Future;
use std::pin::Pin;

use chrono::NaiveDate;

use crate::domain::NumericID;
use crate::domain::model::ProductionType;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetAlbumCommand {
    album_id: NumericID,
    caller_id: NumericID,
}

impl GetAlbumCommand {
    #[must_use]
    pub(crate) fn album_id(&self) -> NumericID {
        self.album_id
    }

    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn new(caller_id: NumericID, album_id: NumericID) -> Self {
        Self {
            album_id,
            caller_id,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetAlbumMediumItem {
    medium_index: u8,
    medium_type: String,
    track_count: usize,
}

impl GetAlbumMediumItem {
    #[must_use]
    pub(crate) fn medium_index(&self) -> u8 {
        self.medium_index
    }

    #[must_use]
    pub(crate) fn medium_type(&self) -> &str {
        &self.medium_type
    }

    #[must_use]
    pub(crate) fn new(medium_index: u8, medium_type: String, track_count: usize) -> Self {
        Self {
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

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetAlbumResponse {
    album_id: NumericID,
    cover_image_id: Option<NumericID>,
    genres: Vec<String>,
    mediums: Vec<GetAlbumMediumItem>,
    music_group_id: NumericID,
    name: String,
    production_type: Option<ProductionType>,
    release_date: Option<NaiveDate>,
    track_count: usize,
}

impl GetAlbumResponse {
    #[must_use]
    pub(crate) fn album_id(&self) -> NumericID {
        self.album_id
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
    pub(crate) fn mediums(&self) -> &[GetAlbumMediumItem] {
        &self.mediums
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
        album_id: NumericID,
        music_group_id: NumericID,
        name: String,
        release_date: Option<NaiveDate>,
        production_type: Option<ProductionType>,
        genres: Vec<String>,
        track_count: usize,
        cover_image_id: Option<NumericID>,
        mediums: Vec<GetAlbumMediumItem>,
    ) -> Self {
        Self {
            album_id,
            cover_image_id,
            genres,
            mediums,
            music_group_id,
            name,
            production_type,
            release_date,
            track_count,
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

    #[must_use]
    pub(crate) fn track_count(&self) -> usize {
        self.track_count
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum GetAlbumError {
    #[error("a music album with this identifier does not exist")]
    NoSuchAlbum,
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait GetAlbumUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: GetAlbumCommand,
    ) -> Pin<Box<dyn Future<Output = Result<GetAlbumResponse, GetAlbumError>> + Send + 'future>>;
}
