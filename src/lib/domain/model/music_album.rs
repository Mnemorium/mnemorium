//! The `MusicAlbum` model.

use chrono::NaiveDate;

use crate::domain::NumericID;
use crate::domain::model::MusicMedium;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) enum ProductionType {
    Compilation,
    Demo,
    DjMix,
    Live,
    Mixtape,
    Remix,
    Soundtrack,
    Studio,
}

impl ProductionType {
    #[must_use]
    pub(crate) fn as_wire(self) -> &'static str {
        match self {
            Self::Compilation => "COMPILATION",
            Self::Demo => "DEMO",
            Self::DjMix => "DJMIX",
            Self::Live => "LIVE",
            Self::Mixtape => "MIXTAPE",
            Self::Remix => "REMIX",
            Self::Soundtrack => "SOUNDTRACK",
            Self::Studio => "STUDIO",
        }
    }

    #[must_use]
    pub(crate) fn from_wire(value: &str) -> Option<Self> {
        match value {
            "COMPILATION" => Some(Self::Compilation),
            "DEMO" => Some(Self::Demo),
            "DJMIX" => Some(Self::DjMix),
            "LIVE" => Some(Self::Live),
            "MIXTAPE" => Some(Self::Mixtape),
            "REMIX" => Some(Self::Remix),
            "SOUNDTRACK" => Some(Self::Soundtrack),
            "STUDIO" => Some(Self::Studio),
            _ => None,
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum MusicAlbumError {
    #[error("a genre identifier must not be empty")]
    EmptyGenre,
    #[error("name must not be empty")]
    NameEmpty,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MusicAlbum {
    cover_image_id: Option<NumericID>,
    genre_ids: Vec<String>,
    id: NumericID,
    mediums: Vec<MusicMedium>,
    music_group_id: NumericID,
    music_group_ids: Option<Vec<NumericID>>,
    name: String,
    production_type: Option<ProductionType>,
    release_date: Option<NaiveDate>,
}

impl MusicAlbum {
    #[must_use]
    pub(crate) fn cover_image_id(&self) -> Option<NumericID> {
        self.cover_image_id
    }

    #[must_use]
    pub(crate) fn genre_ids(&self) -> &[String] {
        &self.genre_ids
    }

    #[must_use]
    pub(crate) fn id(&self) -> NumericID {
        self.id
    }

    #[must_use]
    pub(crate) fn mediums(&self) -> &[MusicMedium] {
        &self.mediums
    }

    #[must_use]
    pub(crate) fn music_group_id(&self) -> NumericID {
        self.music_group_id
    }

    #[must_use]
    pub(crate) fn music_group_ids(&self) -> Option<&[NumericID]> {
        self.music_group_ids.as_deref()
    }

    #[must_use]
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub(crate) fn production_type(&self) -> Option<ProductionType> {
        self.production_type
    }

    #[must_use]
    pub(crate) fn release_date(&self) -> Option<NaiveDate> {
        self.release_date
    }

    pub(crate) fn try_new(
        id: NumericID,
        name: String,
        release_date: Option<NaiveDate>,
        production_type: Option<ProductionType>,
        genre_ids: Vec<String>,
        music_group_id: NumericID,
        music_group_ids: Option<Vec<NumericID>>,
        cover_image_id: Option<NumericID>,
        mediums: Vec<MusicMedium>,
    ) -> Result<Self, MusicAlbumError> {
        if name.is_empty() {
            return Err(MusicAlbumError::NameEmpty);
        }
        if genre_ids.iter().any(String::is_empty) {
            return Err(MusicAlbumError::EmptyGenre);
        }
        let normalized_music_group_ids = match music_group_ids {
            Some(ids) if ids.is_empty() => None,
            ids => ids,
        };
        Ok(Self {
            cover_image_id,
            genre_ids,
            id,
            mediums,
            music_group_id,
            music_group_ids: normalized_music_group_ids,
            name,
            production_type,
            release_date,
        })
    }
}
