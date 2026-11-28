//! The `MusicMetadata` model.

use chrono::NaiveDate;

use crate::domain::model::{Artwork, ExternalRef, ProductionType};

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ArtistCredit {
    join_phrase: Option<String>,
    name: String,
}

impl ArtistCredit {
    #[must_use]
    pub(crate) fn join_phrase(&self) -> Option<&str> {
        self.join_phrase.as_deref()
    }

    #[must_use]
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub(crate) fn new(name: String, join_phrase: Option<String>) -> Self {
        Self { join_phrase, name }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) enum MediumFormat {
    Cd,
    Other(String),
}

impl MediumFormat {
    #[must_use]
    pub(crate) fn is_compact_disc(&self) -> bool {
        matches!(self, Self::Cd)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct MediumSummary {
    format: MediumFormat,
    index: u32,
    track_count: u32,
}

impl MediumSummary {
    #[must_use]
    pub(crate) fn format(&self) -> &MediumFormat {
        &self.format
    }

    #[must_use]
    pub(crate) fn index(&self) -> u32 {
        self.index
    }

    #[must_use]
    pub(crate) fn new(format: MediumFormat, index: u32, track_count: u32) -> Self {
        Self {
            format,
            index,
            track_count,
        }
    }

    #[must_use]
    pub(crate) fn track_count(&self) -> u32 {
        self.track_count
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) enum ReleaseStatus {
    Bootleg,
    Cancelled,
    Official,
    Promotion,
    PseudoRelease,
    Withdrawn,
}

impl ReleaseStatus {
    #[must_use]
    pub(crate) fn as_wire(self) -> &'static str {
        match self {
            Self::Bootleg => "BOOTLEG",
            Self::Cancelled => "CANCELLED",
            Self::Official => "OFFICIAL",
            Self::Promotion => "PROMOTION",
            Self::PseudoRelease => "PSEUDO_RELEASE",
            Self::Withdrawn => "WITHDRAWN",
        }
    }

    #[must_use]
    pub(crate) fn from_name(name: &str) -> Option<Self> {
        let normalized = name
            .trim()
            .to_ascii_lowercase()
            .replace(['-', '_'], " ")
            .split_whitespace()
            .collect::<Vec<&str>>()
            .join(" ");
        match normalized.as_str() {
            "bootleg" => Some(Self::Bootleg),
            "cancelled" | "canceled" => Some(Self::Cancelled),
            "official" => Some(Self::Official),
            "promotion" => Some(Self::Promotion),
            "pseudo release" => Some(Self::PseudoRelease),
            "withdrawn" => Some(Self::Withdrawn),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct Edition {
    country: Option<String>,
    mediums: Vec<MediumSummary>,
    reference: ExternalRef,
    release_date: Option<NaiveDate>,
    status: Option<ReleaseStatus>,
    title: String,
}

impl Edition {
    #[must_use]
    pub(crate) fn country(&self) -> Option<&str> {
        self.country.as_deref()
    }

    #[must_use]
    pub(crate) fn mediums(&self) -> &[MediumSummary] {
        &self.mediums
    }

    #[must_use]
    pub(crate) fn new(
        reference: ExternalRef,
        title: String,
        release_date: Option<NaiveDate>,
        country: Option<String>,
        status: Option<ReleaseStatus>,
        mediums: Vec<MediumSummary>,
    ) -> Self {
        Self {
            country,
            mediums,
            reference,
            release_date,
            status,
            title,
        }
    }

    #[must_use]
    pub(crate) fn reference(&self) -> &ExternalRef {
        &self.reference
    }

    #[must_use]
    pub(crate) fn release_date(&self) -> Option<NaiveDate> {
        self.release_date
    }

    #[must_use]
    pub(crate) fn status(&self) -> Option<ReleaseStatus> {
        self.status
    }

    #[must_use]
    pub(crate) fn title(&self) -> &str {
        &self.title
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) enum MusicMetadata {
    Album {
        artwork: Option<Artwork>,
        artist_credits: Vec<ArtistCredit>,
        editions: Vec<Edition>,
        first_release_date: Option<NaiveDate>,
        genres: Vec<String>,
        production_type: Option<ProductionType>,
        title: String,
    },
    Recording {
        artist_credits: Vec<ArtistCredit>,
        genres: Vec<String>,
        isrcs: Vec<String>,
        title: String,
    },
    Release {
        album: Option<ExternalRef>,
        artwork: Option<Artwork>,
        artist_credits: Vec<ArtistCredit>,
        edition: Edition,
        genres: Vec<String>,
    },
}
