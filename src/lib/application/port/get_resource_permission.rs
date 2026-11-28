//! The `GetResourcePermission` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::application::port::PermissionError;
use crate::domain::NumericID;
use crate::domain::model::{Grant, ResourceRef, Visibility};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetResourcePermissionCommand {
    pub address: ResourceRef,
    pub caller_id: NumericID,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ResourcePermission {
    pub address: ResourceRef,
    pub grants: Vec<Grant>,
    pub owner_id: Option<NumericID>,
    pub visibility: Visibility,
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait GetResourcePermissionUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: GetResourcePermissionCommand,
    ) -> Pin<Box<dyn Future<Output = Result<ResourcePermission, PermissionError>> + Send + 'future>>;
}
