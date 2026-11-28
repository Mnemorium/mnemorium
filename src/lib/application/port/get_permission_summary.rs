//! The `GetPermissionSummary` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::NumericID;
use crate::domain::model::{Action, Grant, ResourceRef, Role};
use crate::domain::service::Explanation;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GetPermissionSummaryCommand {
    pub caller_id: NumericID,
    pub decision: Option<PermissionDecisionQuery>,
    pub user_id: NumericID,
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum PermissionError {
    #[error("the caller may not perform the operation")]
    Forbidden,
    #[error("the requested grant is invalid: {0}")]
    Invalid(&'static str),
    #[error("the addressed permission does not exist")]
    NotFound,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct PermissionDecisionQuery {
    pub action: Action,
    pub resource: ResourceRef,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct GrantedResource {
    pub grant: Grant,
    pub resource: ResourceRef,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct PermissionSummary {
    pub detailed: bool,
    pub explanation: Option<Explanation>,
    pub grants: Vec<GrantedResource>,
    pub role: Role,
    pub user_id: NumericID,
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait GetPermissionSummaryUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: GetPermissionSummaryCommand,
    ) -> Pin<Box<dyn Future<Output = Result<PermissionSummary, PermissionError>> + Send + 'future>>;
}
