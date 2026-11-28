//! The `RevokeShare` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::application::port::PermissionError;
use crate::domain::NumericID;
use crate::domain::model::ResourceRef;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct RevokeShareCommand {
    pub address: ResourceRef,
    pub caller_id: NumericID,
    pub grant_id: NumericID,
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait RevokeShareUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: RevokeShareCommand,
    ) -> Pin<Box<dyn Future<Output = Result<(), PermissionError>> + Send + 'future>>;
}
