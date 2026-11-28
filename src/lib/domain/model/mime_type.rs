//! The `MimeType` model.

#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum MimeTypeError {
    #[error("the mime type identifier must not be empty")]
    EmptyId,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct MimeType {
    mime_type_id: String,
}

impl MimeType {
    #[must_use]
    pub(crate) fn mime_type_id(&self) -> &str {
        &self.mime_type_id
    }

    pub(crate) fn try_new(mime_type_id: String) -> Result<Self, MimeTypeError> {
        if mime_type_id.is_empty() {
            return Err(MimeTypeError::EmptyId);
        }
        Ok(Self { mime_type_id })
    }
}
