//! The `GetGalleryItem` use-case port.

use std::future::Future;
use std::pin::Pin;

use chrono::NaiveDateTime;

use crate::domain::NumericID;
use crate::domain::model::GalleryItemMedia;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetGalleryItemCommand {
    caller_id: NumericID,
    gallery_id: NumericID,
    gallery_item_id: NumericID,
}

impl GetGalleryItemCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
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
    pub(crate) fn new(
        caller_id: NumericID,
        gallery_id: NumericID,
        gallery_item_id: NumericID,
    ) -> Self {
        Self {
            caller_id,
            gallery_id,
            gallery_item_id,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetGalleryItemResponse {
    added_at: NaiveDateTime,
    file_id: NumericID,
    gallery_id: NumericID,
    gallery_item_id: NumericID,
    item_index: i64,
    media: GalleryItemMedia,
    name: String,
}

impl GetGalleryItemResponse {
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

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum GetGalleryItemError {
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("a gallery with this identifier does not exist")]
    NoSuchGallery,
    #[error("an item with this identifier does not exist in this gallery")]
    NoSuchItem,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait GetGalleryItemUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: GetGalleryItemCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<GetGalleryItemResponse, GetGalleryItemError>>
                + Send
                + 'future,
        >,
    >;
}
