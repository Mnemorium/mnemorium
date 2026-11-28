//! The SQLite row models for `SetupGrant`.

use std::fmt::{Debug, Formatter, Result as FmtResult};

use chrono::NaiveDateTime;

use crate::domain::NumericID;

#[derive(Clone, sqlx::FromRow)]
pub(crate) struct SetupGrant {
    pub consumed_at: Option<NaiveDateTime>,
    pub expires_at: NaiveDateTime,
    pub nonce: String,
    pub root_admin_setup_id: NumericID,
}

impl Debug for SetupGrant {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        f.debug_struct("SetupGrant")
            .field("consumed_at", &self.consumed_at)
            .field("expires_at", &self.expires_at)
            .field("nonce", &"**")
            .field("root_admin_setup_id", &self.root_admin_setup_id)
            .finish_non_exhaustive()
    }
}
