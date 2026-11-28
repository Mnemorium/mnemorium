//! The `Episode` model.

use chrono::NaiveDate;

use crate::domain::NumericID;
use crate::domain::model::Video;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct EpisodeIndex(u32);

impl EpisodeIndex {
    #[must_use]
    pub(crate) fn new(value: u32) -> Self {
        Self(value)
    }

    #[must_use]
    pub(crate) fn value(self) -> u32 {
        self.0
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum EpisodeError {
    #[error("name must not be empty")]
    InvalidName,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Episode {
    air_date: Option<NaiveDate>,
    index: EpisodeIndex,
    name: String,
    plot: String,
    video: Video,
}

impl Episode {
    #[must_use]
    pub(crate) fn air_date(&self) -> Option<NaiveDate> {
        self.air_date
    }

    #[must_use]
    pub(crate) fn index(&self) -> EpisodeIndex {
        self.index
    }

    #[must_use]
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub(crate) fn plot(&self) -> &str {
        &self.plot
    }

    pub(crate) fn try_new(
        index: EpisodeIndex,
        name: String,
        plot: String,
        air_date: Option<NaiveDate>,
        video: Video,
    ) -> Result<Self, EpisodeError> {
        if name.is_empty() {
            return Err(EpisodeError::InvalidName);
        }
        Ok(Self {
            air_date,
            index,
            name,
            plot,
            video,
        })
    }

    #[must_use]
    pub(crate) fn video(&self) -> &Video {
        &self.video
    }

    #[must_use]
    pub(crate) fn video_id(&self) -> NumericID {
        self.video.id()
    }
}
