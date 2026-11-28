//! The `MovieRepository` port.

use std::future::Future;

use crate::domain::NumericID;
use crate::domain::model::Movie;
use crate::domain::port::RepositoryError;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct MovieFilter {
    pub id: Option<NumericID>,
    pub name: Option<String>,
    pub video_id: Option<NumericID>,
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait MovieRepository: Send + Sync {
    fn create(
        &mut self,
        movie: Movie,
    ) -> impl Future<Output = Result<Movie, RepositoryError>> + Send;

    fn delete(
        &mut self,
        filter: &MovieFilter,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send;

    fn save(&mut self, movie: Movie)
    -> impl Future<Output = Result<Movie, RepositoryError>> + Send;
    fn search(
        &mut self,
        filter: &MovieFilter,
    ) -> impl Future<Output = Result<Vec<Movie>, RepositoryError>> + Send;
}

#[cfg(test)]
impl<T: MovieRepository + ?Sized> MovieRepository for &mut T {
    fn create(
        &mut self,
        movie: Movie,
    ) -> impl Future<Output = Result<Movie, RepositoryError>> + Send {
        (**self).create(movie)
    }

    fn delete(
        &mut self,
        filter: &MovieFilter,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send {
        (**self).delete(filter)
    }

    fn save(
        &mut self,
        movie: Movie,
    ) -> impl Future<Output = Result<Movie, RepositoryError>> + Send {
        (**self).save(movie)
    }

    fn search(
        &mut self,
        filter: &MovieFilter,
    ) -> impl Future<Output = Result<Vec<Movie>, RepositoryError>> + Send {
        (**self).search(filter)
    }
}
