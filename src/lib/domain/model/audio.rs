//! The `Audio` model.

use crate::domain::{NonNegativeF64, NumericID};

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum AudioError {
    #[error("bit_depth must be positive")]
    BitDepthNotPositive,
    #[error("block_size must be positive")]
    BlockSizeNotPositive,
    #[error("duration_ms must not be negative")]
    DurationMsNegative,
    #[error("duration_ms must be finite")]
    DurationMsNotFinite,
    #[error("name must not be empty")]
    EmptyString,
    #[error("sample_rate_hz must not be negative")]
    SampleRateHzNegative,
    #[error("sample_rate_hz must be finite")]
    SampleRateHzNotFinite,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Audio {
    bit_depth: Option<i64>,
    block_size: Option<i64>,
    codec: String,
    duration_ms: Option<f64>,
    file_id: NumericID,
    id: NumericID,
    name: String,
    sample_rate_hz: Option<f64>,
}

impl Audio {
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
    pub(crate) fn from_probed(
        id: NumericID,
        name: String,
        probed: ProbedAudio,
        file_id: NumericID,
    ) -> Self {
        Self {
            bit_depth: probed.bit_depth,
            block_size: probed.block_size,
            codec: probed.codec,
            duration_ms: probed.duration_ms.map(NonNegativeF64::value),
            file_id,
            id,
            name,
            sample_rate_hz: probed.sample_rate_hz.map(NonNegativeF64::value),
        }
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
    pub(crate) fn sample_rate_hz(&self) -> Option<f64> {
        self.sample_rate_hz
    }

    pub(crate) fn try_new(
        id: NumericID,
        name: String,
        duration_ms: Option<f64>,
        codec: String,
        sample_rate_hz: Option<f64>,
        bit_depth: Option<i64>,
        block_size: Option<i64>,
        file_id: NumericID,
    ) -> Result<Self, AudioError> {
        let validated_name = Self::validate_non_empty(name)?;
        let validated_codec = Self::validate_non_empty(codec)?;
        if duration_ms.is_some_and(|value| !value.is_finite()) {
            return Err(AudioError::DurationMsNotFinite);
        }
        if duration_ms.is_some_and(|value| value < 0.0f64) {
            return Err(AudioError::DurationMsNegative);
        }
        if sample_rate_hz.is_some_and(|value| !value.is_finite()) {
            return Err(AudioError::SampleRateHzNotFinite);
        }
        if sample_rate_hz.is_some_and(|value| value < 0.0f64) {
            return Err(AudioError::SampleRateHzNegative);
        }
        if let Some(value) = bit_depth {
            Self::validate_positive(value, AudioError::BitDepthNotPositive)?;
        }
        if let Some(value) = block_size {
            Self::validate_positive(value, AudioError::BlockSizeNotPositive)?;
        }
        Ok(Self {
            bit_depth,
            block_size,
            codec: validated_codec,
            duration_ms,
            file_id,
            id,
            name: validated_name,
            sample_rate_hz,
        })
    }

    fn validate_non_empty(value: String) -> Result<String, AudioError> {
        if value.is_empty() {
            Err(AudioError::EmptyString)
        } else {
            Ok(value)
        }
    }

    fn validate_positive(value: i64, err: AudioError) -> Result<(), AudioError> {
        if value > 0 { Ok(()) } else { Err(err) }
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub(crate) struct ProbedAudio {
    pub bit_depth: Option<i64>,
    pub block_size: Option<i64>,
    pub codec: String,
    pub duration_ms: Option<NonNegativeF64>,
    pub sample_rate_hz: Option<NonNegativeF64>,
}
