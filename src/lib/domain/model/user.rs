//! The `User` model.

use std::fmt::{Debug, Formatter, Result as FmtResult};

use email_address::{EmailAddress, Options};

use crate::domain::NumericID;

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum UserError {
    #[error("email has an invalid format")]
    InvalidEmail(#[from] email_address::Error),
}

#[derive(
    Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Deserialize, serde::Serialize, utoipa::ToSchema,
)]
#[schema(description = "Role of a `User`.")]
#[serde(rename_all = "UPPERCASE")]
#[non_exhaustive]
pub(crate) enum Role {
    Admin,
    Standard,
}

impl Role {
    #[must_use]
    pub(crate) fn as_wire(self) -> &'static str {
        match self {
            Self::Admin => "ADMIN",
            Self::Standard => "STANDARD",
        }
    }

    #[must_use]
    pub(crate) fn from_wire(value: &str) -> Option<Self> {
        match value {
            "ADMIN" => Some(Self::Admin),
            "STANDARD" => Some(Self::Standard),
            _ => None,
        }
    }
}

#[derive(Clone, PartialEq, Eq)]
pub(crate) struct User {
    credential_id: NumericID,
    email: Option<String>,
    id: NumericID,
    role: Role,
    username: String,
}

impl User {
    #[must_use]
    pub(crate) fn credential_id(&self) -> NumericID {
        self.credential_id
    }

    #[must_use]
    pub(crate) fn email(&self) -> Option<&str> {
        self.email.as_deref()
    }

    #[must_use]
    pub(crate) fn id(&self) -> NumericID {
        self.id
    }

    #[must_use]
    pub(crate) fn is_root_admin(&self) -> bool {
        self.role == Role::Admin && self.id == 0
    }

    #[must_use]
    pub(crate) fn role(&self) -> Role {
        self.role
    }

    pub(crate) fn set_email(&mut self, email: Option<String>) -> Result<(), UserError> {
        self.email = Self::validate_email(email)?;
        Ok(())
    }

    pub(crate) fn set_role(&mut self, role: Role) {
        self.role = role;
    }

    pub(crate) fn set_username(&mut self, username: String) {
        self.username = username;
    }

    pub(crate) fn try_new(
        id: NumericID,
        username: String,
        email: Option<String>,
        credential_id: NumericID,
        role: Role,
    ) -> Result<Self, UserError> {
        let validated_email = Self::validate_email(email)?;
        Ok(Self {
            credential_id,
            email: validated_email,
            id,
            role,
            username,
        })
    }

    #[must_use]
    pub(crate) fn username(&self) -> &str {
        &self.username
    }

    pub(crate) fn validate_email(email: Option<String>) -> Result<Option<String>, UserError> {
        match email {
            None => Ok(None),
            Some(raw) => {
                EmailAddress::parse_with_options(&raw, Options::default().without_display_text())?;
                Ok(Some(raw))
            }
        }
    }
}

impl Debug for User {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("User")
            .field("credential_id", &self.credential_id)
            .field("email", &"**")
            .field("id", &self.id)
            .field("role", &self.role)
            .field("username", &"**")
            .finish_non_exhaustive()
    }
}
