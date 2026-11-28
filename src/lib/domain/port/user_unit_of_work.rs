//! The `UserUnitOfWork` port.

use crate::domain::port::{UnitOfWork, UserRepository};

pub(crate) trait UserUnitOfWork: UnitOfWork {
    fn users(&mut self) -> impl UserRepository + '_;
}
