//! The `FileRepository` port.

use std::future::Future;

use crate::domain::NumericID;
use crate::domain::model::File;
use crate::domain::port::RepositoryError;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct FileFilter {
    pub id: Option<NumericID>,
    pub integrity_hash: Option<String>,
    pub path: Option<String>,
    pub user_id: Option<NumericID>,
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait FileRepository: Send + Sync {
    fn clear_integrity_hash(
        &mut self,
        id: NumericID,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send;

    fn create(&mut self, file: File) -> impl Future<Output = Result<File, RepositoryError>> + Send;

    fn delete(
        &mut self,
        filter: &FileFilter,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send;

    fn reassign_owner(
        &mut self,
        id: NumericID,
        new_owner: NumericID,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send;

    fn save(&mut self, file: File) -> impl Future<Output = Result<File, RepositoryError>> + Send;

    fn search(
        &mut self,
        filter: &FileFilter,
    ) -> impl Future<Output = Result<Vec<File>, RepositoryError>> + Send;
}

#[cfg(test)]
impl<T: FileRepository + ?Sized> FileRepository for &mut T {
    fn clear_integrity_hash(
        &mut self,
        id: NumericID,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send {
        (**self).clear_integrity_hash(id)
    }

    fn create(&mut self, file: File) -> impl Future<Output = Result<File, RepositoryError>> + Send {
        (**self).create(file)
    }

    fn delete(
        &mut self,
        filter: &FileFilter,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send {
        (**self).delete(filter)
    }

    fn reassign_owner(
        &mut self,
        id: NumericID,
        new_owner: NumericID,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send {
        (**self).reassign_owner(id, new_owner)
    }

    fn save(&mut self, file: File) -> impl Future<Output = Result<File, RepositoryError>> + Send {
        (**self).save(file)
    }

    fn search(
        &mut self,
        filter: &FileFilter,
    ) -> impl Future<Output = Result<Vec<File>, RepositoryError>> + Send {
        (**self).search(filter)
    }
}
