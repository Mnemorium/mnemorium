//! The `AssetScope` model.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) enum AssetScope {
    Library,
    User,
}
