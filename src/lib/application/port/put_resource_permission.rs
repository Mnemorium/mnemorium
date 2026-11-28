//! The `PutResourcePermission` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::application::port::{PermissionError, ResourcePermission};
use crate::domain::NumericID;
use crate::domain::model::{
    ChildKind, GrantEffect, Principal, ResourceRef, ResourceRole, Visibility,
};

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct PutResourcePermissionCommand {
    pub address: ResourceRef,
    pub caller_id: NumericID,
    pub grants: Vec<GrantRequest>,
    pub visibility: Visibility,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GrantRequest {
    pub child_kind: ChildKind,
    pub effect: GrantEffect,
    pub principal: Principal,
    pub role: ResourceRole,
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait PutResourcePermissionUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: PutResourcePermissionCommand,
    ) -> Pin<Box<dyn Future<Output = Result<ResourcePermission, PermissionError>> + Send + 'future>>;
}
