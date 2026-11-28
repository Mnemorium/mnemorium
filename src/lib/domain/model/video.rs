//! The `Video` model.

use crate::domain::model::AssetScope;
use crate::domain::{NonNegativeF64, NumericID, PositiveI64};

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum VideoError {
    #[error("video duration must be finite and non-negative")]
    DurationMsInvalid,
    #[error("video frame count must be greater than zero")]
    FrameCountNotPositive,
    #[error("video height must be greater than zero")]
    HeightNotPositive,
    #[error("video width must be greater than zero")]
    WidthNotPositive,
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, serde::Deserialize, serde::Serialize, utoipa::ToSchema,
)]
#[schema(description = "Scan type of a video stream.")]
#[serde(rename_all = "UPPERCASE")]
#[non_exhaustive]
pub(crate) enum ScanType {
    Interlaced,
    Mbaff,
    Paff,
    Progressive,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Video {
    codec: String,
    color_id: String,
    duration_ms: f64,
    file_id: NumericID,
    frame_count: i64,
    height: i64,
    id: NumericID,
    scan_type: ScanType,
    scope: Option<AssetScope>,
    width: i64,
}

impl Video {
    #[must_use]
    pub(crate) fn codec(&self) -> &str {
        &self.codec
    }

    #[must_use]
    pub(crate) fn color_id(&self) -> &str {
        &self.color_id
    }

    #[must_use]
    pub(crate) fn duration_ms(&self) -> f64 {
        self.duration_ms
    }

    #[must_use]
    pub(crate) fn file_id(&self) -> NumericID {
        self.file_id
    }

    #[must_use]
    pub(crate) fn frame_count(&self) -> i64 {
        self.frame_count
    }

    #[must_use]
    pub(crate) fn from_probed(
        id: NumericID,
        probed: ProbedVideo,
        file_id: NumericID,
        scope: Option<AssetScope>,
    ) -> Self {
        Self {
            codec: probed.codec,
            color_id: probed.color_id,
            duration_ms: probed.duration_ms.value(),
            file_id,
            frame_count: probed.frame_count.value(),
            height: probed.height.value(),
            id,
            scan_type: probed.scan_type,
            scope,
            width: probed.width.value(),
        }
    }

    #[must_use]
    pub(crate) fn height(&self) -> i64 {
        self.height
    }

    #[must_use]
    pub(crate) fn id(&self) -> NumericID {
        self.id
    }

    #[must_use]
    pub(crate) fn scan_type(&self) -> ScanType {
        self.scan_type
    }

    #[must_use]
    pub(crate) fn scope(&self) -> Option<AssetScope> {
        self.scope
    }

    pub(crate) fn try_new(
        id: NumericID,
        duration_ms: f64,
        codec: String,
        frame_count: i64,
        width: i64,
        height: i64,
        color_id: String,
        scan_type: ScanType,
        file_id: NumericID,
        scope: Option<AssetScope>,
    ) -> Result<Self, VideoError> {
        if !duration_ms.is_finite() || duration_ms < 0.0f64 {
            return Err(VideoError::DurationMsInvalid);
        }
        if frame_count <= 0 {
            return Err(VideoError::FrameCountNotPositive);
        }
        if width <= 0 {
            return Err(VideoError::WidthNotPositive);
        }
        if height <= 0 {
            return Err(VideoError::HeightNotPositive);
        }
        Ok(Self {
            codec,
            color_id,
            duration_ms,
            file_id,
            frame_count,
            height,
            id,
            scan_type,
            scope,
            width,
        })
    }

    #[must_use]
    pub(crate) fn width(&self) -> i64 {
        self.width
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub(crate) struct ProbedVideo {
    pub codec: String,
    pub color_id: String,
    pub duration_ms: NonNegativeF64,
    pub frame_count: PositiveI64,
    pub height: PositiveI64,
    pub scan_type: ScanType,
    pub width: PositiveI64,
}
