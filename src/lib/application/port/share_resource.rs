//! The `ShareResource` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::application::port::PermissionError;
use crate::domain::NumericID;
use crate::domain::model::{Grant, Principal, ResourceRef, ResourceRole};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ShareResourceCommand {
    pub address: ResourceRef,
    pub caller_id: NumericID,
    pub principal: Principal,
    pub role: ResourceRole,
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait ShareResourceUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: ShareResourceCommand,
    ) -> Pin<Box<dyn Future<Output = Result<Grant, PermissionError>> + Send + 'future>>;
}
