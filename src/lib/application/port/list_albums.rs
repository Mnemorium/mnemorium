//! The `ListAlbums` use-case port.

use std::future::Future;
use std::pin::Pin;

use chrono::NaiveDate;

use crate::domain::NumericID;
use crate::domain::model::ProductionType;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ListAlbumsCommand {
    caller_id: NumericID,
    limit: Option<usize>,
    name: Option<String>,
    offset: Option<usize>,
}

impl ListAlbumsCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn limit(&self) -> Option<usize> {
        self.limit
    }

    #[must_use]
    pub(crate) fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    #[must_use]
    pub(crate) fn new(
        caller_id: NumericID,
        name: Option<String>,
        limit: Option<usize>,
        offset: Option<usize>,
    ) -> Self {
        Self {
            caller_id,
            limit,
            name,
            offset,
        }
    }

    #[must_use]
    pub(crate) fn offset(&self) -> Option<usize> {
        self.offset
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ListAlbumsMediumItem {
    medium_index: u8,
    medium_type: String,
    track_count: usize,
}

impl ListAlbumsMediumItem {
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
pub(crate) struct ListAlbumsItem {
    album_id: NumericID,
    cover_image_id: Option<NumericID>,
    genres: Vec<String>,
    mediums: Vec<ListAlbumsMediumItem>,
    music_group_id: NumericID,
    name: String,
    production_type: Option<ProductionType>,
    release_date: Option<NaiveDate>,
    track_count: usize,
}

impl ListAlbumsItem {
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
    pub(crate) fn mediums(&self) -> &[ListAlbumsMediumItem] {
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
        mediums: Vec<ListAlbumsMediumItem>,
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

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ListAlbumsResponse {
    albums: Vec<ListAlbumsItem>,
    total: usize,
}

impl ListAlbumsResponse {
    #[must_use]
    pub(crate) fn albums(&self) -> &[ListAlbumsItem] {
        &self.albums
    }

    #[must_use]
    pub(crate) fn new(albums: Vec<ListAlbumsItem>, total: usize) -> Self {
        Self { albums, total }
    }

    #[must_use]
    pub(crate) fn total(&self) -> usize {
        self.total
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum ListAlbumsError {
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait ListAlbumsUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: ListAlbumsCommand,
    ) -> Pin<Box<dyn Future<Output = Result<ListAlbumsResponse, ListAlbumsError>> + Send + 'future>>;
}
