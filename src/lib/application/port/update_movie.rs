//! The `UpdateMovie` use-case port.

use std::future::Future;
use std::pin::Pin;

use chrono::NaiveDate;

use crate::application::FieldUpdate;
use crate::domain::NumericID;
use crate::domain::model::Movie;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct UpdateMovieCommand {
    caller_id: NumericID,
    country_of_origin: FieldUpdate<String>,
    cover_image_id: FieldUpdate<NumericID>,
    genres: Option<Vec<String>>,
    movie_id: NumericID,
    name: Option<String>,
    plot: Option<String>,
    release_date: FieldUpdate<NaiveDate>,
}

impl UpdateMovieCommand {
    #[must_use]
    pub(crate) fn caller_id(&self) -> NumericID {
        self.caller_id
    }

    #[must_use]
    pub(crate) fn country_of_origin(&self) -> &FieldUpdate<String> {
        &self.country_of_origin
    }

    #[must_use]
    pub(crate) fn cover_image_id(&self) -> FieldUpdate<NumericID> {
        self.cover_image_id
    }

    #[must_use]
    pub(crate) fn genres(&self) -> Option<&[String]> {
        self.genres.as_deref()
    }

    #[must_use]
    pub(crate) fn movie_id(&self) -> NumericID {
        self.movie_id
    }

    #[must_use]
    pub(crate) fn name(&self) -> Option<&str> {
        self.name.as_deref()
    }

    #[must_use]
    pub(crate) fn new(
        caller_id: NumericID,
        movie_id: NumericID,
        name: Option<String>,
        plot: Option<String>,
        country_of_origin: FieldUpdate<String>,
        release_date: FieldUpdate<NaiveDate>,
        genres: Option<Vec<String>>,
        cover_image_id: FieldUpdate<NumericID>,
    ) -> Self {
        Self {
            caller_id,
            country_of_origin,
            cover_image_id,
            genres,
            movie_id,
            name,
            plot,
            release_date,
        }
    }

    #[must_use]
    pub(crate) fn plot(&self) -> Option<&str> {
        self.plot.as_deref()
    }

    #[must_use]
    pub(crate) fn release_date(&self) -> FieldUpdate<NaiveDate> {
        self.release_date
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub(crate) struct UpdateMovieResponse {
    movie: Movie,
}

impl UpdateMovieResponse {
    #[must_use]
    pub(crate) fn movie(&self) -> &Movie {
        &self.movie
    }

    #[must_use]
    pub(crate) fn new(movie: Movie) -> Self {
        Self { movie }
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum UpdateMovieError {
    #[error("the film cannot be updated")]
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
    #[error("a film with this identifier does not exist")]
    NoSuchMovie,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait UpdateMovieUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: UpdateMovieCommand,
    ) -> Pin<Box<dyn Future<Output = Result<UpdateMovieResponse, UpdateMovieError>> + Send + 'future>>;
}
