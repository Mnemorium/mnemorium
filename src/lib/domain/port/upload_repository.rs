//! The `UploadRepository` port.

use std::future::Future;

use chrono::NaiveDateTime;

use crate::domain::NumericID;
use crate::domain::model::Upload;
use crate::domain::port::RepositoryError;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct UploadFilter {
    pub created_at: Option<NaiveDateTime>,
    pub id: Option<NumericID>,
    pub is_finished: Option<bool>,
    pub is_verifying: Option<bool>,
    pub sealed_at: Option<NaiveDateTime>,
    pub user_id: Option<NumericID>,
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait UploadRepository: Send + Sync {
    fn create(
        &mut self,
        upload: Upload,
    ) -> impl Future<Output = Result<Upload, RepositoryError>> + Send;

    fn delete(
        &mut self,
        filter: &UploadFilter,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send;

    fn finish(
        &mut self,
        id: NumericID,
    ) -> impl Future<Output = Result<Option<Upload>, RepositoryError>> + Send;

    fn save(
        &mut self,
        upload: Upload,
    ) -> impl Future<Output = Result<Upload, RepositoryError>> + Send;

    fn search(
        &mut self,
        filter: &UploadFilter,
    ) -> impl Future<Output = Result<Vec<Upload>, RepositoryError>> + Send;
}

#[cfg(test)]
impl<T: UploadRepository + ?Sized> UploadRepository for &mut T {
    fn create(
        &mut self,
        upload: Upload,
    ) -> impl Future<Output = Result<Upload, RepositoryError>> + Send {
        (**self).create(upload)
    }

    fn delete(
        &mut self,
        filter: &UploadFilter,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send {
        (**self).delete(filter)
    }

    fn finish(
        &mut self,
        id: NumericID,
    ) -> impl Future<Output = Result<Option<Upload>, RepositoryError>> + Send {
        (**self).finish(id)
    }

    fn save(
        &mut self,
        upload: Upload,
    ) -> impl Future<Output = Result<Upload, RepositoryError>> + Send {
        (**self).save(upload)
    }

    fn search(
        &mut self,
        filter: &UploadFilter,
    ) -> impl Future<Output = Result<Vec<Upload>, RepositoryError>> + Send {
        (**self).search(filter)
    }
}
