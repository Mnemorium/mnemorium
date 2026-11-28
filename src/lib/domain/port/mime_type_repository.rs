//! The `MimeTypeRepository` port.

use std::future::Future;

use crate::domain::model::MimeType;
use crate::domain::port::RepositoryError;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct MimeTypeFilter {
    pub mime_type_id: Option<String>,
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait MimeTypeRepository: Send + Sync {
    fn search(
        &mut self,
        filter: &MimeTypeFilter,
    ) -> impl Future<Output = Result<Vec<MimeType>, RepositoryError>> + Send;
}

#[cfg(test)]
impl<T: MimeTypeRepository + ?Sized> MimeTypeRepository for &mut T {
    fn search(
        &mut self,
        filter: &MimeTypeFilter,
    ) -> impl Future<Output = Result<Vec<MimeType>, RepositoryError>> + Send {
        (**self).search(filter)
    }
}
