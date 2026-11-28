//! The `CredentialRepository` port.

use std::future::Future;

use crate::domain::NumericID;
use crate::domain::model::Credential;
use crate::domain::port::RepositoryError;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct CredentialFilter {
    pub id: Option<NumericID>,
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait CredentialRepository: Send + Sync {
    fn create(
        &mut self,
        credential: Credential,
    ) -> impl Future<Output = Result<Credential, RepositoryError>> + Send;

    fn delete(
        &mut self,
        filter: &CredentialFilter,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send;

    fn save(
        &mut self,
        credential: Credential,
    ) -> impl Future<Output = Result<Credential, RepositoryError>> + Send;

    fn search(
        &mut self,
        filter: &CredentialFilter,
    ) -> impl Future<Output = Result<Vec<Credential>, RepositoryError>> + Send;
}

#[cfg(test)]
impl<T: CredentialRepository + ?Sized> CredentialRepository for &mut T {
    fn create(
        &mut self,
        credential: Credential,
    ) -> impl Future<Output = Result<Credential, RepositoryError>> + Send {
        (**self).create(credential)
    }

    fn delete(
        &mut self,
        filter: &CredentialFilter,
    ) -> impl Future<Output = Result<bool, RepositoryError>> + Send {
        (**self).delete(filter)
    }

    fn save(
        &mut self,
        credential: Credential,
    ) -> impl Future<Output = Result<Credential, RepositoryError>> + Send {
        (**self).save(credential)
    }

    fn search(
        &mut self,
        filter: &CredentialFilter,
    ) -> impl Future<Output = Result<Vec<Credential>, RepositoryError>> + Send {
        (**self).search(filter)
    }
}
