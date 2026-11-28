//! The tri-state field update a PATCH request applies.

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[non_exhaustive]
pub(crate) enum FieldUpdate<T> {
    #[default]
    Absent,
    Clear,
    Set(T),
}

impl<T> FieldUpdate<T> {
    #[must_use]
    pub(crate) fn resolve(self, stored: Option<T>) -> Option<T> {
        match self {
            Self::Absent => stored,
            Self::Clear => None,
            Self::Set(value) => Some(value),
        }
    }

    pub(crate) fn try_map<U, E, F>(self, map: F) -> Result<FieldUpdate<U>, E>
    where
        F: FnOnce(T) -> Result<U, E>,
    {
        match self {
            Self::Absent => Ok(FieldUpdate::Absent),
            Self::Clear => Ok(FieldUpdate::Clear),
            Self::Set(value) => map(value).map(FieldUpdate::Set),
        }
    }
}
