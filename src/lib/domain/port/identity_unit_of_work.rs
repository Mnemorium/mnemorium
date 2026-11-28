//! The `IdentityUnitOfWork` port.

use crate::domain::port::{
    CredentialRepository, GrantRepository, ResourceRepository, SetupGrantRepository, UnitOfWork,
};

pub(crate) trait IdentityUnitOfWork: UnitOfWork {
    fn credentials(&mut self) -> impl CredentialRepository + '_;

    fn grants(&mut self) -> impl GrantRepository + '_;

    fn resources(&mut self) -> impl ResourceRepository + '_;

    fn setup_grants(&mut self) -> impl SetupGrantRepository + '_;
}
