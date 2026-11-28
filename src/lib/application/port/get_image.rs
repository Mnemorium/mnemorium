//! The `GetImage` use-case port.

use std::future::Future;
use std::pin::Pin;

use chrono::NaiveDate;

use crate::domain::NumericID;
use crate::domain::model::Orientation;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetImageCommand {
    caller_id: NumericID,
    image_id: NumericID,
}

impl GetImageCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn image_id(&self) -> NumericID {
        self.image_id
    }

    #[must_use]
    pub(crate) fn new(caller_id: NumericID, image_id: NumericID) -> Self {
        Self {
            caller_id,
            image_id,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetImageResponse {
    created_at: NaiveDate,
    file_id: NumericID,
    height_px: i64,
    id: NumericID,
    name: String,
    orientation: Orientation,
    width_px: i64,
}

impl GetImageResponse {
    #[must_use]
    pub(crate) fn created_at(&self) -> NaiveDate {
        self.created_at
    }

    #[must_use]
    pub(crate) fn file_id(&self) -> NumericID {
        self.file_id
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
    pub(crate) fn new(
        id: NumericID,
        name: String,
        width_px: i64,
        height_px: i64,
        orientation: Orientation,
        created_at: NaiveDate,
        file_id: NumericID,
    ) -> Self {
        Self {
            created_at,
            file_id,
            height_px,
            id,
            name,
            orientation,
            width_px,
        }
    }

    #[must_use]
    pub(crate) fn orientation(&self) -> Orientation {
        self.orientation
    }

    #[must_use]
    pub(crate) fn width_px(&self) -> i64 {
        self.width_px
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum GetImageError {
    #[error("the caller does not exist")]
    NoSuchCaller,
    #[error("the image does not exist")]
    NoSuchImage,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait GetImageUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: GetImageCommand,
    ) -> Pin<Box<dyn Future<Output = Result<GetImageResponse, GetImageError>> + Send + 'future>>;
}
