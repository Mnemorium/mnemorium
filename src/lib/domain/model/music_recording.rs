//! The `MusicRecording` model.

use crate::domain::NumericID;

const ISRC_CODE_LENGTH: usize = 12;

#[derive(Debug, Clone, Copy, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum MusicRecordingError {
    #[error("isrc_code must be exactly {ISRC_CODE_LENGTH} characters long")]
    IsrcCodeWrongLength,
    #[error("name must not be empty")]
    NameEmpty,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) enum TrackIndex {
    MediumIndex(u8),
    PlaylistIndex(u32),
    Unplaced,
}

impl TrackIndex {
    #[must_use]
    pub(crate) fn medium_index(self) -> Option<u8> {
        match self {
            Self::MediumIndex(index) => Some(index),
            Self::PlaylistIndex(_) | Self::Unplaced => None,
        }
    }

    #[must_use]
    pub(crate) fn playlist_index(self) -> Option<u32> {
        match self {
            Self::PlaylistIndex(index) => Some(index),
            Self::MediumIndex(_) | Self::Unplaced => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MusicRecording {
    audio_id: NumericID,
    file_id: NumericID,
    id: NumericID,
    index: TrackIndex,
    isrc_code: Option<String>,
    music_group_ids: Option<Vec<NumericID>>,
    name: Option<String>,
}

impl MusicRecording {
    #[must_use]
    pub(crate) fn audio_id(&self) -> NumericID {
        self.audio_id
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
    pub(crate) fn index(&self) -> TrackIndex {
        self.index
    }

    #[must_use]
    pub(crate) fn isrc_code(&self) -> Option<&str> {
        self.isrc_code.as_deref()
    }

    #[must_use]
    pub(crate) fn music_group_ids(&self) -> Option<&[NumericID]> {
        self.music_group_ids.as_deref()
    }

    #[must_use]
    pub(crate) fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    pub(crate) fn set_isrc_code(
        &mut self,
        isrc_code: Option<String>,
    ) -> Result<(), MusicRecordingError> {
        self.isrc_code = Self::validate_isrc_code(isrc_code)?;
        Ok(())
    }

    pub(crate) fn set_name(&mut self, name: Option<String>) -> Result<(), MusicRecordingError> {
        self.name = Self::validate_name(name)?;
        Ok(())
    }

    pub(crate) fn try_new(
        id: NumericID,
        name: Option<String>,
        isrc_code: Option<String>,
        audio_id: NumericID,
        file_id: NumericID,
        music_group_ids: Option<Vec<NumericID>>,
        index: TrackIndex,
    ) -> Result<Self, MusicRecordingError> {
        let validated_name = Self::validate_name(name)?;
        let validated_isrc_code = Self::validate_isrc_code(isrc_code)?;
        let normalized_music_group_ids = match music_group_ids {
            Some(ids) if ids.is_empty() => None,
            ids => ids,
        };
        Ok(Self {
            audio_id,
            file_id,
            id,
            index,
            isrc_code: validated_isrc_code,
            music_group_ids: normalized_music_group_ids,
            name: validated_name,
        })
    }

    fn validate_isrc_code(
        isrc_code: Option<String>,
    ) -> Result<Option<String>, MusicRecordingError> {
        match isrc_code {
            None => Ok(None),
            Some(raw) => {
                if raw.chars().count() == ISRC_CODE_LENGTH {
                    Ok(Some(raw))
                } else {
                    Err(MusicRecordingError::IsrcCodeWrongLength)
                }
            }
        }
    }

    fn validate_name(name: Option<String>) -> Result<Option<String>, MusicRecordingError> {
        match name {
            None => Ok(None),
            Some(raw) => {
                if raw.is_empty() {
                    Err(MusicRecordingError::NameEmpty)
                } else {
                    Ok(Some(raw))
                }
            }
        }
    }
}
