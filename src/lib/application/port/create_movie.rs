//! The `CreateMovie` use-case port.

use std::future::Future;
use std::pin::Pin;

use chrono::NaiveDate;

use crate::domain::NumericID;
use crate::domain::model::Movie;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct CreateMovieCommand {
    caller_id: NumericID,
    country_of_origin: Option<String>,
    cover_image_id: Option<NumericID>,
    genres: Vec<String>,
    name: String,
    plot: Option<String>,
    release_date: Option<NaiveDate>,
    video_id: NumericID,
}

impl CreateMovieCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn country_of_origin(&self) -> Option<&str> {
        self.country_of_origin.as_deref()
    }

    #[must_use]
    pub(crate) fn cover_image_id(&self) -> Option<NumericID> {
        self.cover_image_id
    }

    #[must_use]
    pub(crate) fn genres(&self) -> &[String] {
        &self.genres
    }

    #[must_use]
    pub(crate) fn name(&self) -> &str {
        &self.name
    }

    #[must_use]
    pub(crate) fn new(
        caller_id: NumericID,
        video_id: NumericID,
        name: String,
        plot: Option<String>,
        country_of_origin: Option<String>,
        release_date: Option<NaiveDate>,
        genres: Vec<String>,
        cover_image_id: Option<NumericID>,
    ) -> Self {
        Self {
            caller_id,
            country_of_origin,
            cover_image_id,
            genres,
            name,
            plot,
            release_date,
            video_id,
        }
    }

    #[must_use]
    pub(crate) fn plot(&self) -> Option<&str> {
        self.plot.as_deref()
    }

    #[must_use]
    pub(crate) fn release_date(&self) -> Option<NaiveDate> {
        self.release_date
    }

    #[must_use]
    pub(crate) fn video_id(&self) -> NumericID {
        self.video_id
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub(crate) struct CreateMovieResponse {
    created: bool,
    movie: Movie,
}

impl CreateMovieResponse {
    #[must_use]
    pub(crate) fn created(&self) -> bool {
        self.created
    }

    #[must_use]
    pub(crate) fn movie(&self) -> &Movie {
        &self.movie
    }

    #[must_use]
    pub(crate) fn new(movie: Movie, created: bool) -> Self {
        Self { created, movie }
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum CreateMovieError {
    #[error("the film cannot be created")]
    Conflict,
    #[error("the caller may not manage the library")]
    Forbidden,
    #[error("the country of origin must be an ISO 3166-1 alpha-2 code")]
    InvalidCountry,
    #[error("a genre identifier must not be empty")]
    InvalidGenre,
    #[error("the name must not be empty")]
    InvalidName,
    #[error("the name is too long")]
    NameTooLong,
    #[error("the authenticated user does not exist")]
    NoSuchCaller,
    #[error("a video with this identifier does not exist")]
    NoSuchVideo,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait CreateMovieUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: CreateMovieCommand,
    ) -> Pin<Box<dyn Future<Output = Result<CreateMovieResponse, CreateMovieError>> + Send + 'future>>;
}
