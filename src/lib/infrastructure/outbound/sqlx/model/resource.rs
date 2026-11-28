//! The SQLite row models for `Resource`.

use crate::domain::NumericID;

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct ResourceRow {
    pub auth_parent_id: Option<NumericID>,
    pub entity_id: NumericID,
    pub kind: String,
    pub owner_id: Option<NumericID>,
    pub resource_id: NumericID,
    pub visibility: String,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct GrantRow {
    pub child_kind: String,
    pub effect: String,
    pub grant_id: NumericID,
    pub principal_id: Option<NumericID>,
    pub principal_kind: String,
    pub principal_role: Option<String>,
    pub resource_id: NumericID,
    pub role: String,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct RelationRow {
    pub from_resource_id: NumericID,
    pub kind: String,
}

#[derive(Debug, Clone, sqlx::FromRow)]
pub(crate) struct RelationEdgeRow {
    pub from_resource_id: NumericID,
    pub kind: String,
    pub to_resource_id: NumericID,
}
