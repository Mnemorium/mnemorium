//! The `GetVideo` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;
use crate::domain::model::ScanType;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetVideoCommand {
    caller_id: NumericID,
    video_id: NumericID,
}

impl GetVideoCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn new(caller_id: NumericID, video_id: NumericID) -> Self {
        Self {
            caller_id,
            video_id,
        }
    }

    #[must_use]
    pub(crate) fn video_id(&self) -> NumericID {
        self.video_id
    }
}

#[non_exhaustive]
pub(crate) struct GetVideoResponse {
    codec: String,
    color_id: String,
    duration_ms: f64,
    file_id: NumericID,
    frame_count: i64,
    height: i64,
    id: NumericID,
    scan_type: ScanType,
    width: i64,
}

impl GetVideoResponse {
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
    pub(crate) fn height(&self) -> i64 {
        self.height
    }

    #[must_use]
    pub(crate) fn id(&self) -> NumericID {
        self.id
    }

    #[must_use]
    pub(crate) fn new(
        id: NumericID,
        codec: String,
        color_id: String,
        duration_ms: f64,
        frame_count: i64,
        height: i64,
        width: i64,
        scan_type: ScanType,
        file_id: NumericID,
    ) -> Self {
        Self {
            codec,
            color_id,
            duration_ms,
            file_id,
            frame_count,
            height,
            id,
            scan_type,
            width,
        }
    }

    #[must_use]
    pub(crate) fn scan_type(&self) -> ScanType {
        self.scan_type
    }

    #[must_use]
    pub(crate) fn width(&self) -> i64 {
        self.width
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum GetVideoError {
    #[error("the caller does not exist")]
    NoSuchCaller,
    #[error("the video does not exist")]
    NoSuchVideo,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait GetVideoUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: GetVideoCommand,
    ) -> Pin<Box<dyn Future<Output = Result<GetVideoResponse, GetVideoError>> + Send + 'future>>;
}
