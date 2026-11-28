//! The `Genre` model.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub(crate) enum Genre {
    Action,
    Adventure,
    Animation,
    Biography,
    Comedy,
    Crime,
    Documentary,
    Drama,
    Family,
    Fantasy,
    FilmNoir,
    GameShow,
    History,
    Horror,
    Music,
    Musical,
    Mystery,
    News,
    RealityTv,
    Romance,
    ScienceFiction,
    Short,
    Sport,
    TalkShow,
    Thriller,
    TvMovie,
    War,
    Western,
}

impl Genre {
    #[must_use]
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Self::Action => "ACTION",
            Self::Adventure => "ADVENTURE",
            Self::Animation => "ANIMATION",
            Self::Biography => "BIOGRAPHY",
            Self::Comedy => "COMEDY",
            Self::Crime => "CRIME",
            Self::Documentary => "DOCUMENTARY",
            Self::Drama => "DRAMA",
            Self::Family => "FAMILY",
            Self::Fantasy => "FANTASY",
            Self::FilmNoir => "FILM NOIR",
            Self::GameShow => "GAME SHOW",
            Self::History => "HISTORY",
            Self::Horror => "HORROR",
            Self::Music => "MUSIC",
            Self::Musical => "MUSICAL",
            Self::Mystery => "MYSTERY",
            Self::News => "NEWS",
            Self::RealityTv => "REALITY TV",
            Self::Romance => "ROMANCE",
            Self::ScienceFiction => "SCIENCE FICTION",
            Self::Short => "SHORT",
            Self::Sport => "SPORT",
            Self::TalkShow => "TALK SHOW",
            Self::Thriller => "THRILLER",
            Self::TvMovie => "TV MOVIE",
            Self::War => "WAR",
            Self::Western => "WESTERN",
        }
    }

    #[must_use]
    pub(crate) fn from_name(name: &str) -> Option<Self> {
        let folded = name.to_lowercase();
        let mut normalized = String::with_capacity(folded.len());
        let mut pending_space = false;
        for character in folded.chars() {
            if character.is_alphanumeric() {
                if pending_space && !normalized.is_empty() {
                    normalized.push(' ');
                }
                normalized.push(character);
                pending_space = false;
            } else {
                pending_space = true;
            }
        }
        match normalized.as_str() {
            "action" => Some(Self::Action),
            "adventure" => Some(Self::Adventure),
            "animation" => Some(Self::Animation),
            "biography" | "biopic" => Some(Self::Biography),
            "comedy" => Some(Self::Comedy),
            "crime" => Some(Self::Crime),
            "documentary" => Some(Self::Documentary),
            "drama" => Some(Self::Drama),
            "family" => Some(Self::Family),
            "fantasy" => Some(Self::Fantasy),
            "film noir" => Some(Self::FilmNoir),
            "game show" => Some(Self::GameShow),
            "history" => Some(Self::History),
            "horror" => Some(Self::Horror),
            "music" => Some(Self::Music),
            "musical" => Some(Self::Musical),
            "mystery" => Some(Self::Mystery),
            "news" => Some(Self::News),
            "reality tv" | "reality television" => Some(Self::RealityTv),
            "romance" => Some(Self::Romance),
            "science fiction" | "sci fi" | "scifi" => Some(Self::ScienceFiction),
            "short" => Some(Self::Short),
            "sport" => Some(Self::Sport),
            "talk show" => Some(Self::TalkShow),
            "thriller" => Some(Self::Thriller),
            "tv movie" | "tv film" | "television movie" => Some(Self::TvMovie),
            "war" => Some(Self::War),
            "western" => Some(Self::Western),
            _ => None,
        }
    }
}
