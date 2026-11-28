//! The SQLite row models for `Credential`.

use std::fmt::{Debug, Formatter, Result as FmtResult};

use chrono::NaiveDateTime;

use crate::domain::NumericID;

#[derive(Clone, sqlx::FromRow)]
pub(crate) struct Credential {
    pub credential_id: NumericID,
    pub password_hash: String,
    pub updated_at: NaiveDateTime,
}

impl Debug for Credential {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("Credential")
            .field("credential_id", &self.credential_id)
            .field("password_hash", &"**")
            .field("updated_at", &self.updated_at)
            .finish_non_exhaustive()
    }
}
