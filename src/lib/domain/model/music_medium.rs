//! The `MusicMedium` model.

use crate::domain::model::MusicRecording;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) enum MediumIndex {
    Cd(u8),
    Digital(u8),
}

impl MediumIndex {
    #[must_use]
    pub(crate) fn as_wire(self) -> &'static str {
        match self {
            Self::Cd(_) => "CD",
            Self::Digital(_) => "DIGITAL",
        }
    }

    #[must_use]
    pub(crate) fn from_wire(medium_type: &str, index: u8) -> Option<Self> {
        match medium_type {
            "CD" => Some(Self::Cd(index)),
            "DIGITAL" => Some(Self::Digital(index)),
            _ => None,
        }
    }

    #[must_use]
    pub(crate) fn index(self) -> u8 {
        match self {
            Self::Cd(index) | Self::Digital(index) => index,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MusicMedium {
    index: MediumIndex,
    tracks: Vec<MusicRecording>,
}

impl MusicMedium {
    #[must_use]
    pub(crate) fn index(&self) -> MediumIndex {
        self.index
    }

    #[must_use]
    pub(crate) fn new(index: MediumIndex, tracks: Vec<MusicRecording>) -> Self {
        Self { index, tracks }
    }

    #[must_use]
    pub(crate) fn tracks(&self) -> &[MusicRecording] {
        &self.tracks
    }
}
