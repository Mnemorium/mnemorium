//! The SQLite row models for `User`.

use crate::domain::NumericID;

#[derive(Debug, Clone, Copy, PartialEq, Eq, sqlx::Type)]
#[sqlx(rename_all = "UPPERCASE")]
#[non_exhaustive]
pub(crate) enum Role {
    Admin,
    Standard,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct User {
    pub credential_id: NumericID,
    pub email: Option<String>,
    pub role: Role,
    #[sqlx(primary_key)]
    pub user_id: NumericID,
    pub username: String,
}
