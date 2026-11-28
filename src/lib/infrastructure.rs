//! The infrastructure layer: inbound and outbound adapters, logging and the composition helpers.

pub(crate) mod inbound;
mod logging;
mod number;
pub(crate) mod outbound;
mod seed;
pub(crate) mod use_case_factory;

pub(crate) use self::logging::setup;
pub(crate) use self::number::{integral_i64, integral_u64};
pub(crate) use self::outbound::{LoginAttemptLimit, SetupAttemptLimit};
#[cfg(feature = "test-seed")]
pub(crate) use self::seed::apply;
