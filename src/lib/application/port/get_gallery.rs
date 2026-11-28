//! The `GetGallery` use-case port.

use std::future::Future;
use std::pin::Pin;

use chrono::NaiveDateTime;

use crate::domain::NumericID;
use crate::domain::model::GalleryItemMedia;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetGalleryCommand {
    caller_id: NumericID,
    gallery_id: NumericID,
}

impl GetGalleryCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn gallery_id(&self) -> NumericID {
        self.gallery_id
    }

    #[must_use]
    pub(crate) fn new(caller_id: NumericID, gallery_id: NumericID) -> Self {
        Self {
            caller_id,
            gallery_id,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GalleryItemSummary {
    added_at: NaiveDateTime,
    file_id: NumericID,
    gallery_id: NumericID,
    gallery_item_id: NumericID,
    item_index: i64,
    media: GalleryItemMedia,
    name: String,
}

impl GalleryItemSummary {
    #[must_use]
    pub(crate) fn added_at(&self) -> NaiveDateTime {
        self.added_at
    }

    #[must_use]
    pub(crate) fn file_id(&self) -> NumericID {
        self.file_id
    }

    #[must_use]
    pub(crate) fn gallery_id(&self) -> NumericID {
        self.gallery_id
    }

    #[must_use]
    pub(crate) fn gallery_item_id(&self) -> NumericID {
        self.gallery_item_id
    }

    #[must_use]
    pub(crate) fn media(&self) -> GalleryItemMedia {
        self.media
    }

    #[must_use]
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub(crate) fn new(
        gallery_item_id: NumericID,
        gallery_id: NumericID,
        media: GalleryItemMedia,
        file_id: NumericID,
        name: String,
        item_index: i64,
        added_at: NaiveDateTime,
    ) -> Self {
        Self {
            added_at,
            file_id,
            gallery_id,
            gallery_item_id,
            item_index,
            media,
            name,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetGalleryResponse {
    created_at: NaiveDateTime,
    gallery_id: NumericID,
    is_public: bool,
    item_count: usize,
    items: Vec<GalleryItemSummary>,
    last_modified_at: NaiveDateTime,
    name: String,
    user_id: Option<NumericID>,
}

impl GetGalleryResponse {
    #[must_use]
    pub(crate) fn created_at(&self) -> NaiveDateTime {
        self.created_at
    }

    #[must_use]
    pub(crate) fn gallery_id(&self) -> NumericID {
        self.gallery_id
    }

    #[must_use]
    pub(crate) fn is_public(&self) -> bool {
        self.is_public
    }

    #[must_use]
    pub(crate) fn item_count(&self) -> usize {
        self.item_count
    }

    #[must_use]
    pub(crate) fn items(&self) -> &[GalleryItemSummary] {
        &self.items
    }

    #[must_use]
    pub(crate) fn last_modified_at(&self) -> NaiveDateTime {
        self.last_modified_at
    }

    #[must_use]
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub(crate) fn new(
        gallery_id: NumericID,
        user_id: Option<NumericID>,
        name: String,
        is_public: bool,
        created_at: NaiveDateTime,
        last_modified_at: NaiveDateTime,
        items: Vec<GalleryItemSummary>,
    ) -> Self {
        Self {
            created_at,
            gallery_id,
            is_public,
            item_count: items.len(),
            items,
            last_modified_at,
            name,
            user_id,
        }
    }

    #[must_use]
    pub(crate) fn user_id(&self) -> Option<NumericID> {
        self.user_id
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum GetGalleryError {
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("a gallery with this identifier does not exist")]
    NoSuchGallery,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait GetGalleryUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: GetGalleryCommand,
    ) -> Pin<Box<dyn Future<Output = Result<GetGalleryResponse, GetGalleryError>> + Send + 'future>>;
}
