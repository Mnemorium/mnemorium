//! The `VideoRepository` port.

use std::future::Future;

use crate::domain::NumericID;
use crate::domain::model::{ScanType, Video};
use crate::domain::port::RepositoryError;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct VideoFilter {
    pub codec: Option<String>,
    pub color_id: Option<String>,
    pub file_id: Option<NumericID>,
    pub id: Option<NumericID>,
    pub scan_type: Option<ScanType>,
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait VideoRepository: Send + Sync {
    fn create(
        &mut self,
        video: Video,
    ) -> impl Future<Output = Result<Video, RepositoryError>> + Send;

    fn delete(
        &mut self,
        filter: &VideoFilter,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send;

    fn search(
        &mut self,
        filter: &VideoFilter,
    ) -> impl Future<Output = Result<Vec<Video>, RepositoryError>> + Send;
}

#[cfg(test)]
impl<T: VideoRepository + ?Sized> VideoRepository for &mut T {
    fn create(
        &mut self,
        video: Video,
    ) -> impl Future<Output = Result<Video, RepositoryError>> + Send {
        (**self).create(video)
    }

    fn delete(
        &mut self,
        filter: &VideoFilter,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send {
        (**self).delete(filter)
    }

    fn search(
        &mut self,
        filter: &VideoFilter,
    ) -> impl Future<Output = Result<Vec<Video>, RepositoryError>> + Send {
        (**self).search(filter)
    }
}
