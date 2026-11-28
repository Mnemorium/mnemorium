//! The `ExternalRef` model.

use crate::domain::model::ProviderId;

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct ExternalRef {
    id: String,
    provider: ProviderId,
}

impl ExternalRef {
    #[must_use]
    pub(crate) fn id(&self) -> &str {
        &self.id
    }

    #[must_use]
    pub(crate) fn new(provider: ProviderId, id: String) -> Self {
        Self { id, provider }
    }

    #[must_use]
    pub(crate) fn provider(&self) -> ProviderId {
        self.provider
    }
}
