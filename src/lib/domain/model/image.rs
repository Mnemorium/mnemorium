//! The `Image` model.

use chrono::NaiveDate;

use crate::domain::model::AssetScope;
use crate::domain::{NumericID, PositiveI64};

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum ImageError {
    #[error("image height must be greater than zero")]
    HeightPxNotPositive,
    #[error("image name must not be empty")]
    NameEmpty,
    #[error("image width must be greater than zero")]
    WidthPxNotPositive,
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize, serde::Serialize, utoipa::ToSchema,
)]
#[schema(description = "Orientation of an image.")]
#[serde(rename_all = "UPPERCASE")]
#[non_exhaustive]
pub(crate) enum Orientation {
    Landscape,
    Portrait,
    Square,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Image {
    created_at: NaiveDate,
    file_id: NumericID,
    height_px: i64,
    id: NumericID,
    name: String,
    orientation: Orientation,
    scope: Option<AssetScope>,
    width_px: i64,
}

impl Image {
    #[must_use]
    pub(crate) fn created_at(&self) -> NaiveDate {
        self.created_at
    }

    #[must_use]
    pub(crate) fn file_id(&self) -> NumericID {
        self.file_id
    }

    #[must_use]
    pub(crate) fn from_probed(
        image_id: NumericID,
        name: String,
        probed: ProbedImage,
        created_at: NaiveDate,
        file_id: NumericID,
        scope: Option<AssetScope>,
    ) -> Self {
        Self {
            created_at,
            file_id,
            height_px: probed.height_px.value(),
            id: image_id,
            name,
            orientation: probed.orientation,
            scope,
            width_px: probed.width_px.value(),
        }
    }

    #[must_use]
    pub(crate) fn height_px(&self) -> i64 {
        self.height_px
    }

    #[must_use]
    pub(crate) fn id(&self) -> NumericID {
        self.id
    }

    #[must_use]
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub(crate) fn orientation(&self) -> Orientation {
        self.orientation
    }

    #[must_use]
    pub(crate) fn scope(&self) -> Option<AssetScope> {
        self.scope
    }

    pub(crate) fn try_new(
        image_id: NumericID,
        name: String,
        width_px: i64,
        height_px: i64,
        orientation: Orientation,
        created_at: NaiveDate,
        file_id: NumericID,
        scope: Option<AssetScope>,
    ) -> Result<Self, ImageError> {
        if name.is_empty() {
            return Err(ImageError::NameEmpty);
        }
        if width_px <= 0 {
            return Err(ImageError::WidthPxNotPositive);
        }
        if height_px <= 0 {
            return Err(ImageError::HeightPxNotPositive);
        }
        Ok(Self {
            created_at,
            file_id,
            height_px,
            id: image_id,
            name,
            orientation,
            scope,
            width_px,
        })
    }

    #[must_use]
    pub(crate) fn width_px(&self) -> i64 {
        self.width_px
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ProbedImage {
    pub height_px: PositiveI64,
    pub orientation: Orientation,
    pub width_px: PositiveI64,
}
