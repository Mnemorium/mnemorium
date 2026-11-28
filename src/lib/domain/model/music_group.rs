//! The `MusicGroup` model.

use crate::domain::NumericID;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum MusicGroupError {
    #[error("stage_name must not be empty")]
    InvalidStageName,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MusicGroup {
    cover_image_id: Option<NumericID>,
    id: NumericID,
    stage_name: String,
}

impl MusicGroup {
    #[must_use]
    pub(crate) fn cover_image_id(&self) -> Option<NumericID> {
        self.cover_image_id
    }

    #[must_use]
    pub(crate) fn id(&self) -> NumericID {
        self.id
    }

    #[must_use]
    pub(crate) fn stage_name(&self) -> &str {
        &self.stage_name
    }

    pub(crate) fn try_new(
        id: NumericID,
        stage_name: String,
        cover_image_id: Option<NumericID>,
    ) -> Result<Self, MusicGroupError> {
        if stage_name.is_empty() {
            return Err(MusicGroupError::InvalidStageName);
        }
        Ok(Self {
            cover_image_id,
            id,
            stage_name,
        })
    }
}
