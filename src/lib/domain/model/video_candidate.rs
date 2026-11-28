//! The `VideoCandidate` model.

use crate::domain::model::{ExternalRef, VideoKind};

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct Candidate {
    kind: VideoKind,
    reference: ExternalRef,
    title: String,
    year: Option<u32>,
}

impl Candidate {
    #[must_use]
    pub(crate) fn kind(&self) -> VideoKind {
        self.kind
    }

    #[must_use]
    pub(crate) fn new(
        reference: ExternalRef,
        kind: VideoKind,
        title: String,
        year: Option<u32>,
    ) -> Self {
        Self {
            kind,
            reference,
            title,
            year,
        }
    }

    #[must_use]
    pub(crate) fn reference(&self) -> &ExternalRef {
        &self.reference
    }

    #[must_use]
    pub(crate) fn title(&self) -> &str {
        &self.title
    }

    #[must_use]
    pub(crate) fn year(&self) -> Option<u32> {
        self.year
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) enum Target {
    Episode {
        episode: u32,
        reference: ExternalRef,
        season: u32,
    },
    Movie(ExternalRef),
    Series(ExternalRef),
}

impl Target {
    #[must_use]
    pub(crate) fn reference(&self) -> &ExternalRef {
        match self {
            Self::Episode { reference, .. } | Self::Movie(reference) | Self::Series(reference) => {
                reference
            }
        }
    }
}
