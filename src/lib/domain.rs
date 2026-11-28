//! The domain layer: models, outbound ports and services.

mod alias;
pub(crate) mod model;
pub(crate) mod port;
pub(crate) mod service;

pub(crate) use self::alias::{NonNegativeF64, NumericID, PositiveI64, ScalarError};
