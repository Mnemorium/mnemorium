//! The `UnitOfWork` port.

use std::future::Future;

use crate::domain::port::UnitOfWorkError;

pub(crate) trait UnitOfWork: Send + Sync {
    fn commit(self) -> impl Future<Output = Result<(), UnitOfWorkError>> + Send;

    fn rollback(self) -> impl Future<Output = Result<(), UnitOfWorkError>> + Send;
}

pub(crate) trait UnitOfWorkFactory: Send + Sync {
    type Uow: UnitOfWork;

    fn begin(&self) -> impl Future<Output = Result<Self::Uow, UnitOfWorkError>> + Send;

    fn begin_write(&self) -> impl Future<Output = Result<Self::Uow, UnitOfWorkError>> + Send;
}
