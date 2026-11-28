//! The `Artwork` model.

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct Artwork {
    bytes: Vec<u8>,
    media_type: String,
}

impl Artwork {
    #[must_use]
    pub(crate) fn new(bytes: Vec<u8>, media_type: String) -> Self {
        Self { bytes, media_type }
    }
}
