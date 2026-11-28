//! The outbound adapter modules.

pub(crate) mod argon2;
pub(crate) mod envy;
pub(crate) mod file_system;
mod governor;
pub(crate) mod infer;
pub(crate) mod jwt;
mod media_probe;
pub(crate) mod metadata;
pub(crate) mod notify;
pub(crate) mod qr;
pub(crate) mod random;
pub(crate) mod reqwest;
pub(crate) mod sha2;
pub(crate) mod sqlx;

pub(crate) use self::governor::{
    KeyedLoginAttemptLimiter, LoginAttemptLimit, RateLimitCleanup, SetupAttemptLimit,
};
pub(crate) use self::media_probe::LocalMediaProbe;
