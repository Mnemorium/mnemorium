//! The `InstanceStateStore` port.

use std::future::Future;

use crate::domain::model::InstanceState;
use crate::domain::port::InstanceStateStoreError;

#[cfg_attr(test, mockall::automock)]
pub(crate) trait InstanceStateStore: Send + Sync {
    fn load(
        &self,
    ) -> impl Future<Output = Result<Option<InstanceState>, InstanceStateStoreError>> + Send;

    fn save(
        &self,
        state: &InstanceState,
    ) -> impl Future<Output = Result<(), InstanceStateStoreError>> + Send;
}
