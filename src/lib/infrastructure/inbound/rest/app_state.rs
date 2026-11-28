//! The shared state the REST handlers receive.

use std::sync::Arc;

use axum::extract::FromRef;

use crate::application::port::{
    AssetUseCaseFactory, IdentityUseCaseFactory, LibraryUseCaseFactory, UserUseCaseFactory,
};
use crate::domain::model::{Configuration, InstanceState};
use crate::infrastructure::outbound::jwt::JwtTokenProvider;

#[derive(Clone)]
pub(crate) struct AppState {
    asset_use_case_factory: Arc<dyn AssetUseCaseFactory>,
    configuration: Arc<Configuration>,
    identity_use_case_factory: Arc<dyn IdentityUseCaseFactory>,
    instance_state: Arc<InstanceState>,
    library_use_case_factory: Arc<dyn LibraryUseCaseFactory>,
    user_use_case_factory: Arc<dyn UserUseCaseFactory>,
}

impl AppState {
    #[must_use]
    pub(crate) fn asset_use_case_factory(&self) -> Arc<dyn AssetUseCaseFactory> {
        Arc::clone(&self.asset_use_case_factory)
    }

    #[must_use]
    pub(crate) fn configuration(&self) -> Arc<Configuration> {
        Arc::clone(&self.configuration)
    }

    #[must_use]
    pub(crate) fn identity_use_case_factory(&self) -> Arc<dyn IdentityUseCaseFactory> {
        Arc::clone(&self.identity_use_case_factory)
    }

    #[must_use]
    pub(crate) fn library_use_case_factory(&self) -> Arc<dyn LibraryUseCaseFactory> {
        Arc::clone(&self.library_use_case_factory)
    }

    #[must_use]
    pub(crate) fn new(
        asset_use_case_factory: Arc<dyn AssetUseCaseFactory>,
        configuration: Arc<Configuration>,
        identity_use_case_factory: Arc<dyn IdentityUseCaseFactory>,
        instance_state: Arc<InstanceState>,
        library_use_case_factory: Arc<dyn LibraryUseCaseFactory>,
        user_use_case_factory: Arc<dyn UserUseCaseFactory>,
    ) -> Self {
        Self {
            asset_use_case_factory,
            configuration,
            identity_use_case_factory,
            instance_state,
            library_use_case_factory,
            user_use_case_factory,
        }
    }

    #[must_use]
    pub(crate) fn user_use_case_factory(&self) -> Arc<dyn UserUseCaseFactory> {
        Arc::clone(&self.user_use_case_factory)
    }
}

impl FromRef<AppState> for Arc<JwtTokenProvider> {
    fn from_ref(input: &AppState) -> Self {
        Arc::new(JwtTokenProvider::new(
            input.instance_state.jwt_secret().to_owned(),
            input.configuration.security().jwt().ttl(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::domain::port::TokenProvider as _;

    use crate::test_helpers::*;
    use std::error::Error;

    #[tokio::test]
    async fn from_ref_builds_the_provider_from_the_identity() -> Result<(), Box<dyn Error>> {
        // Arrange
        let state = app_state()?;
        let provider = Arc::<JwtTokenProvider>::from_ref(&state);
        let fixture = JwtTokenProvider::new(TEST_JWT_SECRET.to_owned(), 3600);

        // Act: a token minted with the identity secret.
        let token = fixture.issue(11).await?.value().to_owned();

        // Assert: the extracted provider is built from the immutable identity,
        assert_eq!(provider.validate(&token).await?, 11);
        Ok(())
    }
}
