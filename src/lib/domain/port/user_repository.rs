//! The `UserRepository` port.

use std::future::Future;

use crate::domain::NumericID;
use crate::domain::model::{Role, User};
use crate::domain::port::RepositoryError;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct UserFilter {
    pub email: Option<String>,
    pub id: Option<NumericID>,
    pub role: Option<Role>,
    pub username: Option<String>,
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait UserRepository: Send + Sync {
    fn create(&mut self, user: User) -> impl Future<Output = Result<User, RepositoryError>> + Send;

    fn delete(
        &mut self,
        filter: &UserFilter,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send;

    fn save(&mut self, user: User) -> impl Future<Output = Result<User, RepositoryError>> + Send;

    fn search(
        &mut self,
        filter: &UserFilter,
    ) -> impl Future<Output = Result<Vec<User>, RepositoryError>> + Send;
}

#[cfg(test)]
impl<T: UserRepository + ?Sized> UserRepository for &mut T {
    fn create(&mut self, user: User) -> impl Future<Output = Result<User, RepositoryError>> + Send {
        (**self).create(user)
    }

    fn delete(
        &mut self,
        filter: &UserFilter,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send {
        (**self).delete(filter)
    }

    fn save(&mut self, user: User) -> impl Future<Output = Result<User, RepositoryError>> + Send {
        (**self).save(user)
    }

    fn search(
        &mut self,
        filter: &UserFilter,
    ) -> impl Future<Output = Result<Vec<User>, RepositoryError>> + Send {
        (**self).search(filter)
    }
}
