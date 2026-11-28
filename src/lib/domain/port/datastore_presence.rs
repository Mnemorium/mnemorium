//! The `DatastorePresence` port.

use crate::domain::port::DatastorePresenceError;

#[cfg_attr(test, mockall::automock)]
pub(crate) trait DatastorePresence: Send + Sync {
    fn exists(&self) -> Result<bool, DatastorePresenceError>;
}
