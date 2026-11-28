//! The `MediaMetadata` model.

use chrono::NaiveDate;

use crate::domain::model::{Artwork, Genre};

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) enum MediaMetadata {
    Episode {
        air_date: Option<NaiveDate>,
        artwork: Option<Artwork>,
        episode: u32,
        plot: String,
        season: u32,
        title: String,
    },
    Movie {
        artwork: Option<Artwork>,
        country_of_origin: Option<String>,
        genres: Vec<Genre>,
        plot: String,
        release_date: Option<NaiveDate>,
        title: String,
    },
    Series {
        artwork: Option<Artwork>,
        country_of_origin: Option<String>,
        first_air_date: Option<NaiveDate>,
        genres: Vec<Genre>,
        plot: String,
        title: String,
    },
}
