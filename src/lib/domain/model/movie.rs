//! The `Movie` model.

use chrono::NaiveDate;

use crate::domain::NumericID;
use crate::domain::model::Video;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum MovieError {
    #[error("a genre identifier must not be empty")]
    EmptyGenre,
    #[error("name must not be empty")]
    NameEmpty,
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Movie {
    country_of_origin: Option<String>,
    cover_image_id: Option<NumericID>,
    genre_ids: Vec<String>,
    id: NumericID,
    name: String,
    plot: String,
    release_date: Option<NaiveDate>,
    video: Video,
}

impl Movie {
    #[must_use]
    pub(crate) fn country_of_origin(&self) -> Option<&str> {
        self.country_of_origin.as_deref()
    }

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
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub(crate) fn plot(&self) -> &str {
        &self.plot
    }

    #[must_use]
    pub(crate) fn release_date(&self) -> Option<NaiveDate> {
        self.release_date
    }

    pub(crate) fn try_new(
        id: NumericID,
        name: String,
        plot: String,
        country_of_origin: Option<String>,
        release_date: Option<NaiveDate>,
        genre_ids: Vec<String>,
        cover_image_id: Option<NumericID>,
        video: Video,
    ) -> Result<Self, MovieError> {
        if name.is_empty() {
            return Err(MovieError::NameEmpty);
        }
        if genre_ids.iter().any(String::is_empty) {
            return Err(MovieError::EmptyGenre);
        }
        Ok(Self {
            country_of_origin,
            cover_image_id,
            genre_ids,
            id,
            name,
            plot,
            release_date,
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
