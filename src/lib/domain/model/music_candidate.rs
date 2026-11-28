//! The `MusicCandidate` model.

use crate::domain::model::{ExternalRef, MediumSummary, MusicKind, ReleaseStatus};

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) enum MusicCandidate {
    Album {
        group: Option<String>,
        reference: ExternalRef,
        title: String,
        year: Option<u32>,
    },
    Recording {
        group: Option<String>,
        reference: ExternalRef,
        title: String,
        year: Option<u32>,
    },
    Release {
        album: Option<ExternalRef>,
        group: Option<String>,
        mediums: Vec<MediumSummary>,
        reference: ExternalRef,
        status: Option<ReleaseStatus>,
        title: String,
        year: Option<u32>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) enum MusicTarget {
    Album(ExternalRef),
    Recording(ExternalRef),
    Release(ExternalRef),
}

impl MusicTarget {
    #[must_use]
    pub(crate) fn kind(&self) -> MusicKind {
        match *self {
            Self::Album(_) => MusicKind::Album,
            Self::Recording(_) => MusicKind::Recording,
            Self::Release(_) => MusicKind::Release,
        }
    }

    #[must_use]
    pub(crate) fn reference(&self) -> &ExternalRef {
        match self {
            Self::Album(reference) | Self::Recording(reference) | Self::Release(reference) => {
                reference
            }
        }
    }
}
