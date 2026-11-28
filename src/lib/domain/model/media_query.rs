//! The `MediaQuery` model.

#[derive(Debug, PartialEq, Eq, thiserror::Error)]
#[non_exhaustive]
pub(crate) enum MediaQueryError {
    #[error("a media query title must not be empty")]
    InvalidTitle,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) enum VideoKind {
    Movie,
    Series,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct EpisodePosition {
    episode: u32,
    season: u32,
}

impl EpisodePosition {
    #[must_use]
    pub(crate) fn new(season: u32, episode: u32) -> Self {
        Self { episode, season }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) struct MediaQuery {
    episode: Option<EpisodePosition>,
    kind: VideoKind,
    title: String,
    year: Option<u32>,
}

impl MediaQuery {
    #[must_use]
    pub(crate) fn kind(&self) -> VideoKind {
        self.kind
    }

    #[must_use]
    pub(crate) fn title(&self) -> &str {
        &self.title
    }

    pub(crate) fn try_new(
        kind: VideoKind,
        title: String,
        year: Option<u32>,
        episode: Option<EpisodePosition>,
    ) -> Result<Self, MediaQueryError> {
        if title.is_empty() {
            return Err(MediaQueryError::InvalidTitle);
        }
        Ok(Self {
            episode,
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
