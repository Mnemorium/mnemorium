//! Error types raised by the outbound port adapters.

use std::io;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum RepositoryError {
    #[error("the entity already exists and cannot be created again")]
    AlreadyExist,
    #[error("the operation failed due to a concurrent modification of the same entity")]
    ConcurrencyConflict,
    #[error(
        "the operation cannot be completed because the current state of the data conflicts with the requested action"
    )]
    Conflict,
    #[error("the operation would violate a data integrity rule or constraint")]
    DataIntegrityViolation,
    #[error("the repository could not complete the requested operation for a non-specific reason")]
    OperationFailed,
    #[error("the operation exceeded the allowed execution time")]
    Timeout,
    #[error("the repository or underlying datastore is currently unavailable")]
    Unavailable,
    #[error("an unexpected or unmapped error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum ExternalServiceError {
    #[error(
        "a network, protocol, or transport-level error occurred while communicating with the service"
    )]
    CommunicationFailure,
    #[error("the service failed due to a problem with one of its own dependencies")]
    DependencyFailure,
    #[error("the service response could not be parsed or converted into the expected format")]
    DeserializationFailure,
    #[error(
        "the caller is authenticated but does not have permission to perform the requested operation"
    )]
    Forbidden,
    #[error("the request was rejected because it contains invalid or missing information")]
    InvalidRequest,
    #[error("the external service rejected the request because a usage limit was exceeded")]
    RateLimited,
    #[error("the external service did not respond within the expected time")]
    Timeout,
    #[error("authentication is required or the provided credentials are invalid")]
    Unauthorized,
    #[error("the external service is temporarily unavailable or unreachable")]
    Unavailable,
    #[error("an unexpected or unmapped error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

impl ExternalServiceError {
    #[must_use]
    pub(crate) fn classification(&self) -> &'static str {
        match *self {
            Self::CommunicationFailure => "communication_failure",
            Self::DependencyFailure => "dependency_failure",
            Self::DeserializationFailure => "deserialization_failure",
            Self::Forbidden => "forbidden",
            Self::InvalidRequest => "invalid_request",
            Self::RateLimited => "rate_limited",
            Self::Timeout => "timeout",
            Self::Unauthorized => "unauthorized",
            Self::Unavailable => "unavailable",
            Self::Unknown(_) => "unknown",
        }
    }
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum ContentHasherError {
    #[error("an unexpected or unmapped error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum SecretGeneratorError {}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum PasswordHasherError {
    #[error("the password hashing operation could not complete for a non-specific reason")]
    OperationFailed,
    #[error("an unexpected or unmapped error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum PasswordGeneratorError {
    #[error("the password generation operation could not complete for a non-specific reason")]
    OperationFailed,
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum TokenProviderError {
    #[error("the given claims are invalid and cannot be embedded into a token")]
    InvalidClaims,
    #[error("the token is invalid")]
    InvalidToken,
    #[error(
        "the token provider could not complete the requested operation for a non-specific reason"
    )]
    OperationFailed,
    #[error("the token has expired")]
    TokenExpired,
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum UnitOfWorkError {
    #[error("the unit of work could not complete for a non-specific reason")]
    OperationFailed,
    #[error("the datastore is currently unavailable")]
    Unavailable,
    #[error("an unexpected or unmapped error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum ConfigurationSourceError {
    #[error("the configuration file could not be written: {0}")]
    FileWriteFailed(#[source] anyhow::Error),
    #[error("the configuration is invalid: {0}")]
    InvalidConfiguration(#[source] anyhow::Error),
    #[error("an unexpected or unmapped error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum InstanceStateStoreError {
    #[error("another process created the instance identity first")]
    Conflict,
    #[error("the persisted instance identity is corrupt: {0}")]
    Corrupt(#[source] anyhow::Error),
    #[error(
        "the persisted instance identity in state.yaml is not private to the server account; run chmod 600 state.yaml or chown it to the account that owns the working directory"
    )]
    Insecure,
    #[error("the instance identity store failed: {0}")]
    OperationFailed(#[source] anyhow::Error),
    #[error("the persisted instance identity declares unsupported format version {0}")]
    UnsupportedVersion(u32),
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum StateSeedSourceError {
    #[error("the instance state seeds could not be read from the environment: {0}")]
    Unreadable(#[source] envy::Error),
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum DatastorePresenceError {
    #[error("the datastore path could not be inspected: {0}")]
    Unreadable(#[source] io::Error),
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum MediaProbeError {
    #[error("the media probe could not complete for a non-specific reason")]
    OperationFailed,
    #[error("the probe exceeded the allowed execution time")]
    Timeout,
    #[error("an unexpected or unmapped error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
    #[error("the media file format is not supported")]
    UnsupportedMedia,
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum ContentTypeSnifferError {
    #[error("an unexpected or unmapped error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum MediaSourceError {
    #[error("an unexpected or unmapped error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum StorageError {
    #[error(
        "the file storage could not complete the requested operation for a non-specific reason"
    )]
    OperationFailed,
    #[error("the file storage is temporarily unavailable or unreachable")]
    Unavailable,
    #[error("an unexpected or unmapped error occurred: {0}")]
    Unknown(#[source] anyhow::Error),
}
