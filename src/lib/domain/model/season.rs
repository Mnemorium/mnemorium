//! The `Season` model.

use crate::domain::NumericID;
use crate::domain::model::Episode;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) struct SeasonIndex(u32);

impl SeasonIndex {
    #[must_use]
    pub(crate) fn new(value: u32) -> Self {
        Self(value)
    }

    #[must_use]
    pub(crate) fn value(self) -> u32 {
        self.0
    }
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Season {
    cover_image_id: Option<NumericID>,
    episodes: Vec<Episode>,
    index: SeasonIndex,
    name: Option<String>,
}

impl Season {
    #[must_use]
    pub(crate) fn cover_image_id(&self) -> Option<NumericID> {
        self.cover_image_id
    }

    #[must_use]
    pub(crate) fn episodes(&self) -> &[Episode] {
        &self.episodes
    }

    #[must_use]
    pub(crate) fn index(&self) -> SeasonIndex {
        self.index
    }

    #[must_use]
    pub(crate) fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    #[must_use]
    pub(crate) fn new(
        index: SeasonIndex,
        name: Option<String>,
        cover_image_id: Option<NumericID>,
        episodes: Vec<Episode>,
    ) -> Self {
        Self {
            cover_image_id,
            episodes,
            index,
            name,
        }
    }
}
