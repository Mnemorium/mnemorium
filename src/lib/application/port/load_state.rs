//! The `LoadState` use-case port.

use std::future::Future;
use std::pin::Pin;

use crate::domain::model::InstanceState;
use crate::domain::port::StateSeedSourceError;

pub(crate) const DATABASE_PATH: &str = "mnemorium.db";

pub(crate) const PEPPER_VARIABLE: &str = "MNEMORIUM_PEPPER";

pub(crate) const JWT_SECRET_VARIABLE: &str = "MNEMORIUM_JWT_SECRET";

pub(crate) const SECRET_LENGTH: u32 = 32;

pub(crate) const STATE_PATH: &str = "state.yaml";

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct LoadStateResponse {
    created: bool,
    jwt_secret_generated: bool,
    pepper_generated: bool,
    state: InstanceState,
}

impl LoadStateResponse {
    #[must_use]
    pub(crate) fn created(&self) -> bool {
        self.created
    }

    #[must_use]
    pub(crate) fn jwt_secret_generated(&self) -> bool {
        self.jwt_secret_generated
    }

    #[must_use]
    pub(crate) fn new(
        state: InstanceState,
        created: bool,
        pepper_generated: bool,
        jwt_secret_generated: bool,
    ) -> Self {
        Self {
            created,
            jwt_secret_generated,
            pepper_generated,
            state,
        }
    }

    #[must_use]
    pub(crate) fn pepper_generated(&self) -> bool {
        self.pepper_generated
    }

    #[must_use]
    pub(crate) fn state(&self) -> &InstanceState {
        &self.state
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum LoadStateError {
    #[error(
        "whether the datastore already exists could not be determined; check that mnemorium.db is readable and restart the server: {0}"
    )]
    DatastoreUnreadable(#[source] anyhow::Error),
    #[error("the environment variable {variable} must hold 64 hexadecimal characters")]
    InvalidSeed { variable: &'static str },
    #[error(
        "the environment variable {variable} differs from the persisted instance state; remove it or restore the matching state.yaml"
    )]
    SeedMismatch { variable: &'static str },
    #[error(
        "the instance state seeds could not be read from the environment; check the MNEMORIUM_* variables and restart the server: {0}"
    )]
    SeedsUnreadable(#[source] anyhow::Error),
    #[error(
        "the instance state in state.yaml is corrupt; restore state.yaml from a backup — deleting it does not regenerate credentials: {0}"
    )]
    StateCorrupt(#[source] anyhow::Error),
    #[error(
        "the instance state in state.yaml is readable or writable by another account; run chmod 600 state.yaml or chown it to the account that owns the working directory, then restart the server"
    )]
    StateInsecure,
    #[error(
        "the instance state file state.yaml is missing while mnemorium.db exists; restore state.yaml from a backup — deleting the datastore does not regenerate credentials"
    )]
    StateMissing,
    #[error("the instance state store failed: {0}")]
    StoreFailed(#[source] anyhow::Error),
    #[error("an unknown error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
    #[error("the instance state in state.yaml declares unsupported format version {0}")]
    UnsupportedVersion(u32),
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait StateSeeds: Send + Sync {
    fn jwt_secret(&self) -> Option<String>;

    fn pepper(&self) -> Option<String>;
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait StateSeedSource: Send + Sync {
    fn read(
        &self,
    ) -> impl Future<Output = Result<Box<dyn StateSeeds>, StateSeedSourceError>> + Send;
}

#[cfg_attr(test, mockall::automock)]
pub(crate) trait LoadStateUseCase: Send + Sync {
    fn execute<'future>(
        &'future self,
    ) -> Pin<Box<dyn Future<Output = Result<LoadStateResponse, LoadStateError>> + Send + 'future>>;
}
