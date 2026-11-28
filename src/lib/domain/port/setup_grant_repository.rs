//! The `SetupGrantRepository` port.

use std::future::Future;

use chrono::NaiveDateTime;

use crate::domain::model::SetupGrant;
use crate::domain::port::RepositoryError;

#[cfg_attr(test, mockall::automock)]
pub(crate) trait SetupGrantRepository: Send + Sync {
    fn consume(
        &mut self,
        now: NaiveDateTime,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send;

    fn create(
        &mut self,
        grant: SetupGrant,
    ) -> impl Future<Output = Result<SetupGrant, RepositoryError>> + Send;

    fn find(&mut self) -> impl Future<Output = Result<Option<SetupGrant>, RepositoryError>> + Send;

    fn save(
        &mut self,
        grant: SetupGrant,
    ) -> impl Future<Output = Result<SetupGrant, RepositoryError>> + Send;
}

#[cfg(test)]
impl<T: SetupGrantRepository + ?Sized> SetupGrantRepository for &mut T {
    fn consume(
        &mut self,
        now: NaiveDateTime,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send {
        (**self).consume(now)
    }

    fn create(
        &mut self,
        grant: SetupGrant,
    ) -> impl Future<Output = Result<SetupGrant, RepositoryError>> + Send {
        (**self).create(grant)
    }

    fn find(&mut self) -> impl Future<Output = Result<Option<SetupGrant>, RepositoryError>> + Send {
        (**self).find()
    }

    fn save(
        &mut self,
        grant: SetupGrant,
    ) -> impl Future<Output = Result<SetupGrant, RepositoryError>> + Send {
        (**self).save(grant)
    }
}
