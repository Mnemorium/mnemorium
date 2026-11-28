//! The `User` use-case factory port.

#![cfg_attr(
    test,
    allow(
        clippy::struct_field_names,
        reason = "mockall names the mock's fields after the trait methods"
    )
)]

use std::sync::Arc;

use crate::application::port::{
    DeleteUserUseCase, GetCurrentUserUseCase, GetUserUseCase, ListUsersUseCase, UpdateUserUseCase,
};

#[cfg_attr(test, mockall::automock)]
pub(crate) trait UserUseCaseFactory: Send + Sync {
    fn delete_user(&self) -> Arc<dyn DeleteUserUseCase>;

    fn get_current_user(&self) -> Arc<dyn GetCurrentUserUseCase>;

    fn get_user(&self) -> Arc<dyn GetUserUseCase>;

    fn list_users(&self) -> Arc<dyn ListUsersUseCase>;

    fn update_user(&self) -> Arc<dyn UpdateUserUseCase>;
}
