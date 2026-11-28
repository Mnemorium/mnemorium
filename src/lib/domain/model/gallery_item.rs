//! The `GalleryItem` model.

use chrono::NaiveDateTime;

use crate::domain::NumericID;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum GalleryItemError {
    #[error("gallery item index must not be negative")]
    IndexNegative,
    #[error("a gallery item must reference exactly one medium")]
    MediumCountMismatch,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) enum GalleryItemMedia {
    Image(NumericID),
    Video(NumericID),
}

impl GalleryItemMedia {
    #[must_use]
    pub(crate) fn media_id(&self) -> NumericID {
        match *self {
            Self::Image(media_id) | Self::Video(media_id) => media_id,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct GalleryItem {
    added_at: NaiveDateTime,
    gallery_id: NumericID,
    item_id: NumericID,
    item_index: i64,
    media: GalleryItemMedia,
}

impl GalleryItem {
    #[must_use]
    pub(crate) fn added_at(&self) -> NaiveDateTime {
        self.added_at
    }

    #[must_use]
    pub(crate) fn gallery_id(&self) -> NumericID {
        self.gallery_id
    }

    #[must_use]
    pub(crate) fn item_id(&self) -> NumericID {
        self.item_id
    }

    #[must_use]
    pub(crate) fn item_index(&self) -> i64 {
        self.item_index
    }

    #[must_use]
    pub(crate) fn media(&self) -> GalleryItemMedia {
        self.media
    }

    pub(crate) fn try_new(
        gallery_item_id: NumericID,
        gallery_id: NumericID,
        image_id: Option<NumericID>,
        video_id: Option<NumericID>,
        item_index: i64,
        added_at: NaiveDateTime,
    ) -> Result<Self, GalleryItemError> {
        let media = match (image_id, video_id) {
            (Some(image), None) => GalleryItemMedia::Image(image),
            (None, Some(video)) => GalleryItemMedia::Video(video),
            (Some(_), Some(_)) | (None, None) => return Err(GalleryItemError::MediumCountMismatch),
        };
        if item_index < 0 {
            return Err(GalleryItemError::IndexNegative);
        }
        Ok(Self {
            added_at,
            gallery_id,
            item_id: gallery_item_id,
            item_index,
            media,
        })
    }
}
