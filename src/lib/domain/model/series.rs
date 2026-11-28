//! The `Series` model.

use chrono::NaiveDate;

use crate::domain::NumericID;
use crate::domain::model::Season;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum SeriesError {
    #[error("a genre identifier must not be empty")]
    EmptyGenre,
    #[error("name must not be empty")]
    NameEmpty,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Series {
    country_of_origin: Option<String>,
    cover_image_id: Option<NumericID>,
    first_air_date: Option<NaiveDate>,
    genre_ids: Vec<String>,
    id: NumericID,
    name: String,
    plot: String,
    seasons: Vec<Season>,
}

impl Series {
    #[must_use]
    pub(crate) fn country_of_origin(&self) -> Option<&str> {
        self.country_of_origin.as_deref()
    }

    #[must_use]
    pub(crate) fn cover_image_id(&self) -> Option<NumericID> {
        self.cover_image_id
    }

    #[must_use]
    pub(crate) fn first_air_date(&self) -> Option<NaiveDate> {
        self.first_air_date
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
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub(crate) fn plot(&self) -> &str {
        &self.plot
    }

    #[must_use]
    pub(crate) fn seasons(&self) -> &[Season] {
        &self.seasons
    }

    pub(crate) fn try_new(
        id: NumericID,
        name: String,
        plot: String,
        country_of_origin: Option<String>,
        first_air_date: Option<NaiveDate>,
        genre_ids: Vec<String>,
        cover_image_id: Option<NumericID>,
        seasons: Vec<Season>,
    ) -> Result<Self, SeriesError> {
        if name.is_empty() {
            return Err(SeriesError::NameEmpty);
        }
        if genre_ids.iter().any(String::is_empty) {
            return Err(SeriesError::EmptyGenre);
        }
        Ok(Self {
            country_of_origin,
            cover_image_id,
            first_air_date,
            genre_ids,
            id,
            name,
            plot,
            seasons,
        })
    }
}
