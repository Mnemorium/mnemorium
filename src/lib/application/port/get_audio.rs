//! The `GetAudio` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetAudioCommand {
    audio_id: NumericID,
    caller_id: NumericID,
}

impl GetAudioCommand {
    #[must_use]
    pub(crate) fn audio_id(&self) -> NumericID {
        self.audio_id
    }

    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn new(caller_id: NumericID, audio_id: NumericID) -> Self {
        Self {
            audio_id,
            caller_id,
        }
    }
}

#[non_exhaustive]
pub(crate) struct GetAudioResponse {
    bit_depth: Option<i64>,
    block_size: Option<i64>,
    codec: String,
    duration_ms: Option<f64>,
    file_id: NumericID,
    id: NumericID,
    name: String,
    sample_rate_hz: Option<f64>,
}

impl GetAudioResponse {
    #[must_use]
    pub(crate) fn bit_depth(&self) -> Option<i64> {
        self.bit_depth
    }

    #[must_use]
    pub(crate) fn block_size(&self) -> Option<i64> {
        self.block_size
    }

    #[must_use]
    pub(crate) fn codec(&self) -> &str {
        &self.codec
    }

    #[must_use]
    pub(crate) fn duration_ms(&self) -> Option<f64> {
        self.duration_ms
    }

    #[must_use]
    pub(crate) fn file_id(&self) -> NumericID {
        self.file_id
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
        duration_ms: Option<f64>,
        codec: String,
        sample_rate_hz: Option<f64>,
        bit_depth: Option<i64>,
        block_size: Option<i64>,
        file_id: NumericID,
    ) -> Self {
        Self {
            bit_depth,
            block_size,
            codec,
            duration_ms,
            file_id,
            id,
            name,
            sample_rate_hz,
        }
    }

    #[must_use]
    pub(crate) fn sample_rate_hz(&self) -> Option<f64> {
        self.sample_rate_hz
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum GetAudioError {
    #[error("the audio does not exist")]
    NoSuchAudio,
    #[error("the caller does not exist")]
    NoSuchCaller,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait GetAudioUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: GetAudioCommand,
    ) -> Pin<Box<dyn Future<Output = Result<GetAudioResponse, GetAudioError>> + Send + 'future>>;
}
