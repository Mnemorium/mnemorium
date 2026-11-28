//! The `ImageRepository` port.

use std::future::Future;

use crate::domain::NumericID;
use crate::domain::model::{Image, Orientation};
use crate::domain::port::RepositoryError;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ImageFilter {
    pub file_id: Option<NumericID>,
    pub id: Option<NumericID>,
    pub name: Option<String>,
    pub orientation: Option<Orientation>,
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait ImageRepository: Send + Sync {
    fn create(
        &mut self,
        image: Image,
    ) -> impl Future<Output = Result<Image, RepositoryError>> + Send;

    fn delete(
        &mut self,
        filter: &ImageFilter,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send;

    fn search(
        &mut self,
        filter: &ImageFilter,
    ) -> impl Future<Output = Result<Vec<Image>, RepositoryError>> + Send;
}

#[cfg(test)]
impl<T: ImageRepository + ?Sized> ImageRepository for &mut T {
    fn create(
        &mut self,
        image: Image,
    ) -> impl Future<Output = Result<Image, RepositoryError>> + Send {
        (**self).create(image)
    }

    fn delete(
        &mut self,
        filter: &ImageFilter,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send {
        (**self).delete(filter)
    }

    fn search(
        &mut self,
        filter: &ImageFilter,
    ) -> impl Future<Output = Result<Vec<Image>, RepositoryError>> + Send {
        (**self).search(filter)
    }
}
