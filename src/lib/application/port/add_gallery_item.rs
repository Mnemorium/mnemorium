//! The `AddGalleryItem` use-case port.

use std::future::Future;
use std::pin::Pin;

use chrono::NaiveDateTime;

use crate::domain::NumericID;
use crate::domain::model::GalleryItemMedia;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct AddGalleryItemCommand {
    caller_id: NumericID,
    gallery_id: NumericID,
    media: GalleryItemMedia,
}

impl AddGalleryItemCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn gallery_id(&self) -> NumericID {
        self.gallery_id
    }

    #[must_use]
    pub(crate) fn media(&self) -> GalleryItemMedia {
        self.media
    }

    #[must_use]
    pub(crate) fn new(
        caller_id: NumericID,
        gallery_id: NumericID,
        media: GalleryItemMedia,
    ) -> Self {
        Self {
            caller_id,
            gallery_id,
            media,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct AddGalleryItemResponse {
    added_at: NaiveDateTime,
    file_id: NumericID,
    gallery_id: NumericID,
    gallery_item_id: NumericID,
    item_index: i64,
    media: GalleryItemMedia,
    name: String,
}

impl AddGalleryItemResponse {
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
pub(crate) enum AddGalleryItemError {
    #[error("the medium already belongs to a gallery")]
    AlreadyAssigned,
    #[error("the caller is not allowed to add an item to this gallery")]
    Forbidden,
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("a gallery with this identifier does not exist")]
    NoSuchGallery,
    #[error("a medium with this identifier does not exist")]
    NoSuchMedia,
    #[error("the caller does not own this medium")]
    NotOwnedMedia,
    #[error("the medium is not available to a gallery")]
    ScopeConflict,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait AddGalleryItemUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: AddGalleryItemCommand,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<AddGalleryItemResponse, AddGalleryItemError>>
                + Send
                + 'future,
        >,
    >;
}
