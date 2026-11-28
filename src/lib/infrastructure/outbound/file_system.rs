//! The filesystem adapters.

mod configuration_source;
mod datastore_presence;
mod file_storage;
mod instance_state_store;
mod media_source;

pub(crate) use self::configuration_source::FileConfigurationSource;
pub(crate) use self::datastore_presence::FileDatastorePresence;
pub(crate) use self::file_storage::FileSystemStorage;
pub(crate) use self::instance_state_store::FileInstanceStateStore;
pub(crate) use self::media_source::LocalMediaSource;
