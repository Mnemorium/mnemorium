//! The governor-backed rate limiters.
//!
//! `governor` keeps one entry per key and never reclaims it on its own; an
//! attacker rotating client addresses or identifiers would otherwise grow the
//! map without bound. [`RateLimitCleanup`] holds the prune closures the
//! composition root runs periodically.
//!
//! The process-lifetime limiters are built here, beside the per-use
//! [`KeyedLoginAttemptLimiter`] adapter that delegates to them.

use std::num::NonZeroU32;
use std::sync::Arc;
use std::time::Duration;

use governor::clock::DefaultClock;
use governor::state::keyed::DefaultKeyedStateStore;
use governor::{Quota, RateLimiter};

use crate::domain::NumericID;
use crate::domain::model::RateLimit;
use crate::domain::port::{LoginAttemptKey, LoginAttemptLimiter, SetupAttemptLimiter};

#[derive(Default)]
pub(crate) struct RateLimitCleanup {
    prunes: Vec<Box<dyn Fn() + Send + Sync>>,
}

impl RateLimitCleanup {
    pub(crate) fn from_prune(prune: Box<dyn Fn() + Send + Sync>) -> Self {
        Self {
            prunes: vec![prune],
        }
    }

    pub(crate) fn merge(&mut self, other: Self) {
        self.prunes.extend(other.prunes);
    }

    #[must_use]
    pub(crate) fn new() -> Self {
        Self::default()
    }

    pub(crate) fn prune(&self) {
        for prune in &self.prunes {
            prune();
        }
    }
}

type KeyedLimiter = RateLimiter<AccountKey, DefaultKeyedStateStore<AccountKey>, DefaultClock>;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
enum AccountKey {
    Identifier(String),
    User(NumericID),
}

impl From<LoginAttemptKey> for AccountKey {
    fn from(key: LoginAttemptKey) -> Self {
        match key {
            LoginAttemptKey::User(id) => Self::User(id),
            LoginAttemptKey::Identifier(identifier) => Self::Identifier(identifier),
        }
    }
}

pub(crate) struct LoginAttemptLimit {
    limiter: Option<Arc<KeyedLimiter>>,
    period: Duration,
}

impl LoginAttemptLimit {
    pub(crate) fn check(&self, key: LoginAttemptKey) -> Option<Duration> {
        let limiter = self.limiter.as_ref()?;
        limiter
            .check_key(&AccountKey::from(key))
            .err()
            .map(|_| self.period)
    }

    pub(crate) fn cleanup(&self) -> RateLimitCleanup {
        let Some(limiter) = self.limiter.as_ref().map(Arc::clone) else {
            return RateLimitCleanup::new();
        };
        RateLimitCleanup::from_prune(Box::new(move || limiter.retain_recent()))
    }

    #[cfg(test)]
    pub(crate) fn key_count(&self) -> usize {
        self.limiter.as_ref().map_or(0, |limiter| limiter.len())
    }

    #[must_use]
    pub(crate) fn new(rate_limit: &RateLimit) -> Self {
        let period = Duration::from_secs(rate_limit.period_seconds());
        let quota = Quota::with_period(period).and_then(|period_quota| {
            NonZeroU32::new(rate_limit.burst_size()).map(|burst| period_quota.allow_burst(burst))
        });
        Self {
            limiter: quota.map(|configured_quota| Arc::new(RateLimiter::keyed(configured_quota))),
            period,
        }
    }
}

type SetupLimiter = RateLimiter<SetupKey, DefaultKeyedStateStore<SetupKey>, DefaultClock>;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
enum SetupKey {
    Process,
}

pub(crate) struct SetupAttemptLimit {
    limiter: Option<Arc<SetupLimiter>>,
    period: Duration,
}

impl SetupAttemptLimit {
    pub(crate) fn cleanup(&self) -> RateLimitCleanup {
        let Some(limiter) = self.limiter.as_ref().map(Arc::clone) else {
            return RateLimitCleanup::new();
        };
        RateLimitCleanup::from_prune(Box::new(move || limiter.retain_recent()))
    }

    #[must_use]
    pub(crate) fn new(rate_limit: &RateLimit) -> Self {
        let period = Duration::from_secs(rate_limit.period_seconds());
        let quota = Quota::with_period(period).and_then(|period_quota| {
            NonZeroU32::new(rate_limit.burst_size()).map(|burst| period_quota.allow_burst(burst))
        });
        Self {
            limiter: quota.map(|configured_quota| Arc::new(RateLimiter::keyed(configured_quota))),
            period,
        }
    }
}

impl SetupAttemptLimiter for SetupAttemptLimit {
    fn check(&self) -> Option<Duration> {
        let limiter = self.limiter.as_ref()?;
        limiter
            .check_key(&SetupKey::Process)
            .err()
            .map(|_| self.period)
    }
}

pub(crate) struct KeyedLoginAttemptLimiter {
    limit: Arc<LoginAttemptLimit>,
}

impl KeyedLoginAttemptLimiter {
    #[must_use]
    pub(crate) fn new(limit: Arc<LoginAttemptLimit>) -> Self {
        Self { limit }
    }
}

impl LoginAttemptLimiter for KeyedLoginAttemptLimiter {
    fn check(&self, key: LoginAttemptKey) -> Option<Duration> {
        self.limit.check(key)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::model::{ClientIpHeader, RateLimit};

    use std::error::Error;
    use std::thread::sleep;

    fn rate_limit(burst: u32, period_seconds: u64) -> Result<RateLimit, Box<dyn Error>> {
        Ok(RateLimit::try_new(
            burst,
            ClientIpHeader::XForwardedFor,
            period_seconds,
            Vec::new(),
        )?)
    }

    fn limiter(rate_limit: &RateLimit) -> KeyedLoginAttemptLimiter {
        KeyedLoginAttemptLimiter::new(Arc::new(LoginAttemptLimit::new(rate_limit)))
    }

    #[test]
    fn one_account_is_throttled_while_another_keeps_its_quota() -> Result<(), Box<dyn Error>> {
        // Arrange
        let limiter = limiter(&rate_limit(2, 60)?);

        // Act & Assert: the first account spends its burst and is then refused.
        assert!(limiter.check(LoginAttemptKey::User(7)).is_none());
        assert!(limiter.check(LoginAttemptKey::User(7)).is_none());
        assert!(limiter.check(LoginAttemptKey::User(7)).is_some());

        assert!(limiter.check(LoginAttemptKey::User(8)).is_none());
        Ok(())
    }

    #[test]
    fn an_unknown_identifier_is_throttled_under_its_submitted_key() -> Result<(), Box<dyn Error>> {
        // Arrange
        let limiter = limiter(&rate_limit(1, 60)?);

        // Act & Assert: the submitted identifier is spent like any account key.
        assert!(
            limiter
                .check(LoginAttemptKey::Identifier("ghost".to_owned()))
                .is_none()
        );
        assert!(
            limiter
                .check(LoginAttemptKey::Identifier("ghost".to_owned()))
                .is_some()
        );

        assert!(
            limiter
                .check(LoginAttemptKey::Identifier("other".to_owned()))
                .is_none()
        );
        assert!(limiter.check(LoginAttemptKey::User(0)).is_none());
        Ok(())
    }

    #[test]
    fn the_quota_refills_after_the_period() -> Result<(), Box<dyn Error>> {
        // Arrange
        let limiter = limiter(&rate_limit(1, 1)?);
        assert!(limiter.check(LoginAttemptKey::User(7)).is_none());
        assert!(limiter.check(LoginAttemptKey::User(7)).is_some());

        // Act
        sleep(Duration::from_millis(1_100));

        // Assert
        assert!(limiter.check(LoginAttemptKey::User(7)).is_none());
        Ok(())
    }

    #[test]
    fn pruning_drops_a_fully_replenished_key() -> Result<(), Box<dyn Error>> {
        // Arrange: `retain_recent` keeps a key until its arrival time is two
        let limit = Arc::new(LoginAttemptLimit::new(&rate_limit(1, 1)?));
        let limiter = KeyedLoginAttemptLimiter::new(Arc::clone(&limit));
        assert!(limiter.check(LoginAttemptKey::User(7)).is_none());
        assert_eq!(limit.key_count(), 1);
        sleep(Duration::from_millis(2_100));

        // Act
        limit.cleanup().prune();

        // Assert
        assert_eq!(limit.key_count(), 0);
        Ok(())
    }

    #[test]
    fn setup_attempts_share_one_process_budget() -> Result<(), Box<dyn Error>> {
        // Arrange
        let limit = SetupAttemptLimit::new(&rate_limit(2, 60)?);

        // Act & Assert
        assert!(limit.check().is_none());
        assert!(limit.check().is_none());
        assert!(limit.check().is_some());
        Ok(())
    }
}
