//! The `MusicGroupRepository` port.

use std::future::Future;

use crate::domain::NumericID;
use crate::domain::model::MusicGroup;
use crate::domain::port::RepositoryError;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct MusicGroupFilter {
    pub id: Option<NumericID>,
    pub stage_name: Option<String>,
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait MusicGroupRepository: Send + Sync {
    fn create(
        &mut self,
        group: MusicGroup,
    ) -> impl Future<Output = Result<MusicGroup, RepositoryError>> + Send;

    fn save(
        &mut self,
        group: MusicGroup,
    ) -> impl Future<Output = Result<MusicGroup, RepositoryError>> + Send;
    fn search(
        &mut self,
        filter: &MusicGroupFilter,
    ) -> impl Future<Output = Result<Vec<MusicGroup>, RepositoryError>> + Send;
}

#[cfg(test)]
impl<T: MusicGroupRepository + ?Sized> MusicGroupRepository for &mut T {
    fn create(
        &mut self,
        group: MusicGroup,
    ) -> impl Future<Output = Result<MusicGroup, RepositoryError>> + Send {
        (**self).create(group)
    }
    fn save(
        &mut self,
        group: MusicGroup,
    ) -> impl Future<Output = Result<MusicGroup, RepositoryError>> + Send {
        (**self).save(group)
    }

    fn search(
        &mut self,
        filter: &MusicGroupFilter,
    ) -> impl Future<Output = Result<Vec<MusicGroup>, RepositoryError>> + Send {
        (**self).search(filter)
    }
}
