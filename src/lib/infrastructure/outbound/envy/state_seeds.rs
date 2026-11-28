//! The environment state seeds.

use std::env::vars;
use std::fmt::{Debug, Formatter, Result as FmtResult};
use std::future::{Future, ready};

use crate::application::port::{StateSeedSource, StateSeeds as StateSeedsPort};
use crate::domain::port::StateSeedSourceError;

const ENVIRONMENT_PREFIX: &str = "MNEMORIUM_";

#[derive(Default, Clone, PartialEq, Eq, serde::Deserialize)]
#[serde(default)]
#[non_exhaustive]
pub(crate) struct EnvStateSeeds {
    jwt_secret: Option<String>,
    pepper: Option<String>,
}

impl Debug for EnvStateSeeds {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("EnvStateSeeds")
            .field("jwt_secret", &self.jwt_secret.as_ref().map(|_| "**"))
            .field("pepper", &self.pepper.as_ref().map(|_| "**"))
            .finish_non_exhaustive()
    }
}
impl StateSeedsPort for EnvStateSeeds {
    fn jwt_secret(&self) -> Option<String> {
        self.jwt_secret.clone()
    }

    fn pepper(&self) -> Option<String> {
        self.pepper.clone()
    }
}

#[derive(Debug, Default)]
pub(crate) struct EnvStateSeedSource;

impl EnvStateSeedSource {
    #[must_use]
    pub(crate) fn new() -> Self {
        Self
    }

    pub(crate) fn read_from<I>(variables: I) -> Result<EnvStateSeeds, StateSeedSourceError>
    where
        I: IntoIterator<Item = (String, String)>,
    {
        envy::prefixed(ENVIRONMENT_PREFIX)
            .from_iter(variables)
            .map_err(StateSeedSourceError::Unreadable)
    }
}

impl StateSeedSource for EnvStateSeedSource {
    fn read(
        &self,
    ) -> impl Future<Output = Result<Box<dyn StateSeedsPort>, StateSeedSourceError>> + Send {
        ready(Self::read_from(vars()).map(|seeds| Box::new(seeds) as Box<dyn StateSeedsPort>))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;
    use std::iter::empty;

    fn variable(name: &str, value: &str) -> (String, String) {
        (name.to_owned(), value.to_owned())
    }

    #[test]
    fn state_seeds_present_seed_is_read() -> Result<(), Box<dyn Error>> {
        let pepper = "a".repeat(64);

        // Act
        let seeds = EnvStateSeedSource::read_from([variable("MNEMORIUM_PEPPER", pepper.as_str())])?;

        // Assert
        assert_eq!(
            seeds.pepper(),
            Some(pepper.clone()),
            "a prefixed variable must map onto its field"
        );
        assert_eq!(seeds.jwt_secret(), None, "an absent seed must stay absent");
        Ok(())
    }

    #[test]
    fn state_seeds_absent_seeds_are_none() -> Result<(), Box<dyn Error>> {
        // Act
        let seeds = EnvStateSeedSource::read_from(empty())?;

        // Assert
        assert_eq!(seeds.pepper(), None);
        assert_eq!(seeds.jwt_secret(), None);
        Ok(())
    }

    #[test]
    fn state_seeds_unprefixed_variable_is_ignored() -> Result<(), Box<dyn Error>> {
        // Act
        let seeds = EnvStateSeedSource::read_from([variable("PATH", "/usr/bin")])?;

        // Assert
        assert_eq!(
            seeds.pepper(),
            None,
            "a variable without the server prefix is the host's, not a seed"
        );
        assert_eq!(seeds.jwt_secret(), None);
        Ok(())
    }

    #[test]
    fn state_seeds_configuration_variable_is_discarded() -> Result<(), Box<dyn Error>> {
        let jwt_secret = "b".repeat(64);

        // Act
        let seeds = EnvStateSeedSource::read_from([
            variable("MNEMORIUM_LOGGING_LEVEL", "warn"),
            variable("MNEMORIUM_JWT_SECRET", &jwt_secret),
        ])?;

        // Assert
        assert_eq!(
            seeds.jwt_secret(),
            Some(jwt_secret.clone()),
            "a configuration variable must be discarded, not rejected"
        );
        assert_eq!(seeds.pepper(), None);
        Ok(())
    }
}
