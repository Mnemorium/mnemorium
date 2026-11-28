//! The `LoadConfiguration` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::model::Configuration;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct LoadConfigurationResponse {
    applied: Vec<&'static str>,
    configuration: Configuration,
    file_created: bool,
}

impl LoadConfigurationResponse {
    #[must_use]
    pub(crate) fn applied(&self) -> &[&'static str] {
        &self.applied
    }

    #[must_use]
    pub(crate) fn configuration(&self) -> &Configuration {
        &self.configuration
    }

    #[must_use]
    pub(crate) fn file_created(&self) -> bool {
        self.file_created
    }

    #[must_use]
    pub(crate) fn new(
        configuration: Configuration,
        file_created: bool,
        applied: Vec<&'static str>,
    ) -> Self {
        Self {
            applied,
            configuration,
            file_created,
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum LoadConfigurationError {
    #[error("the merged configuration is invalid: {0}")]
    InvalidConfiguration(#[source] anyhow::Error),
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait LoadConfigurationUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
    ) -> Pin<
        Box<
            dyn Future<Output = Result<LoadConfigurationResponse, LoadConfigurationError>>
                + Send
                + 'future,
        >,
    >;
}
