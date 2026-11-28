//! The `GrantRepository` port.

use std::future::Future;

use crate::domain::NumericID;
use crate::domain::model::{Grant, Principal};
use crate::domain::port::RepositoryError;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GrantFilter {
    pub principal: Option<Principal>,
    pub resource_id: Option<NumericID>,
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait GrantRepository: Send + Sync {
    fn delete(
        &mut self,
        grant_id: NumericID,
        resource_id: NumericID,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send;

    fn save_grant(
        &mut self,
        grant: Grant,
    ) -> impl Future<Output = Result<Grant, RepositoryError>> + Send;

    fn search(
        &mut self,
        filter: &GrantFilter,
    ) -> impl Future<Output = Result<Vec<Grant>, RepositoryError>> + Send;
}

#[cfg(test)]
impl<T: GrantRepository + ?Sized> GrantRepository for &mut T {
    fn delete(
        &mut self,
        grant_id: NumericID,
        resource_id: NumericID,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send {
        (**self).delete(grant_id, resource_id)
    }

    fn save_grant(
        &mut self,
        grant: Grant,
    ) -> impl Future<Output = Result<Grant, RepositoryError>> + Send {
        (**self).save_grant(grant)
    }

    fn search(
        &mut self,
        filter: &GrantFilter,
    ) -> impl Future<Output = Result<Vec<Grant>, RepositoryError>> + Send {
        (**self).search(filter)
    }
}
