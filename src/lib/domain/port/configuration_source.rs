//! The `ConfigurationSource` port.

use std::future::Future;

use crate::domain::model::PartialConfiguration;
use crate::domain::port::ConfigurationSourceError;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct LoadedFileConfiguration {
    file_created: bool,
    partial: PartialConfiguration,
}

impl LoadedFileConfiguration {
    #[must_use]
    pub(crate) fn into_parts(self) -> (PartialConfiguration, bool) {
        (self.partial, self.file_created)
    }

    #[must_use]
    pub(crate) fn new(partial: PartialConfiguration, file_created: bool) -> Self {
        Self {
            file_created,
            partial,
        }
    }
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait ConfigurationSource: Send + Sync {
    fn load(
        &self,
    ) -> impl Future<Output = Result<LoadedFileConfiguration, ConfigurationSourceError>> + Send;
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait EnvironmentConfiguration: Send + Sync {
    fn load(
        &self,
    ) -> impl Future<Output = Result<PartialConfiguration, ConfigurationSourceError>> + Send;
}
