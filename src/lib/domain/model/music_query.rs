//! The `MusicQuery` model.

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum MusicQueryError {
    #[error("a music query title must not be empty")]
    InvalidTitle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) enum MusicKind {
    Album,
    Recording,
    Release,
}

impl MusicKind {
    #[must_use]
    pub(crate) fn as_wire(self) -> &'static str {
        match self {
            Self::Album => "album",
            Self::Recording => "recording",
            Self::Release => "release",
        }
    }

    #[must_use]
    pub(crate) fn parse(value: &str) -> Option<Self> {
        match value {
            "album" => Some(Self::Album),
            "recording" => Some(Self::Recording),
            "release" => Some(Self::Release),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct MusicQuery {
    group: Option<String>,
    kind: MusicKind,
    title: String,
    year: Option<u32>,
}

impl MusicQuery {
    #[must_use]
    pub(crate) fn group(&self) -> Option<&str> {
        self.group.as_deref()
    }

    #[must_use]
    pub(crate) fn kind(&self) -> MusicKind {
        self.kind
    }

    #[must_use]
    pub(crate) fn title(&self) -> &str {
        &self.title
    }

    pub(crate) fn try_new(
        kind: MusicKind,
        title: String,
        group: Option<String>,
        year: Option<u32>,
    ) -> Result<Self, MusicQueryError> {
        if title.is_empty() {
            return Err(MusicQueryError::InvalidTitle);
        }
        Ok(Self {
            group,
            kind,
            title,
            year,
        })
    }

    #[must_use]
    pub(crate) fn year(&self) -> Option<u32> {
        self.year
    }
}
