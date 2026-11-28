//! The SQLite row models for `AssetScope`.

use crate::domain::model::AssetScope;

#[must_use]
pub(crate) fn parse_asset_scope(value: &str) -> Option<AssetScope> {
    match value {
        "LIBRARY" => Some(AssetScope::Library),
        "USER" => Some(AssetScope::User),
        _ => None,
    }
}

#[must_use]
pub(crate) const fn asset_scope_token(scope: AssetScope) -> &'static str {
    match scope {
        AssetScope::Library => "LIBRARY",
        AssetScope::User => "USER",
    }
}
