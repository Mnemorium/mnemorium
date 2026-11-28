//! The `InitializeRootAdmin` use-case port.

use std::future::Future;
use std::pin::Pin;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct InitializeRootAdminCommand {
    reveal: bool,
    ttl_seconds: u64,
}

impl InitializeRootAdminCommand {
    #[must_use]
    pub(crate) fn new(reveal: bool, ttl_seconds: u64) -> Self {
        Self {
            reveal,
            ttl_seconds,
        }
    }

    #[must_use]
    pub(crate) fn reveal(self) -> bool {
        self.reveal
    }

    #[must_use]
    pub(crate) fn ttl_seconds(self) -> u64 {
        self.ttl_seconds
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct InitializeRootAdminResponse {
    setup_token: String,
}

impl InitializeRootAdminResponse {
    #[must_use]
    pub(crate) fn new(setup_token: String) -> Self {
        Self { setup_token }
    }

    #[must_use]
    pub(crate) fn setup_token(&self) -> &str {
        &self.setup_token
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum InitializeRootAdminError {
    #[error(
        "cannot create or resume the Root Admin because security.root_admin_setup.reveal is false; enable it to reveal the setup token"
    )]
    RevealDisabled,
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait InitializeRootAdminUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
        command: InitializeRootAdminCommand,
    ) -> Pin<
        Box<
            dyn Future<
                    Output = Result<Option<InitializeRootAdminResponse>, InitializeRootAdminError>,
                > + Send
                + 'future,
        >,
    >;
}
