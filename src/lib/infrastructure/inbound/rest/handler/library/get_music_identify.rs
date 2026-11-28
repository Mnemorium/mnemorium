//! The `identify_music` handler: search the configured music metadata provider.

use axum::extract::rejection::QueryRejection;
use axum::extract::{Query, State};
use axum::response::Response;
use serde::{Deserialize, Serialize};
use tracing::warn;
use utoipa::{IntoParams, ToSchema};

use crate::application::port::{IdentifyMusicCommand, IdentifyMusicError};
use crate::domain::model::{MusicCandidate, MusicKind, MusicQuery};
use crate::infrastructure::inbound::rest::handler::library::MusicKindRequest;
use crate::infrastructure::inbound::rest::handler::library::{
    MusicMediumResponse, MusicReferenceResponse,
};
use crate::infrastructure::inbound::rest::middleware::AuthenticatedUser;
use crate::infrastructure::inbound::rest::{ApiError, AppState, ErrorBody, SelfLinks, hal_json};

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
#[non_exhaustive]
pub(crate) struct IdentifyMusicQuery {
    pub group: Option<String>,
    #[param(inline)]
    pub kind: MusicKindRequest,
    #[param(min_length = 1)]
    pub title: String,
    #[param(maximum = 4_294_967_295u64)]
    pub year: Option<u64>,
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(
    description = "One candidate the provider reported, shaped by the kind of work it denotes."
)]
#[serde(tag = "kind", rename_all = "lowercase")]
#[non_exhaustive]
enum MusicCandidateResponse {
    Album {
        group: Option<String>,
        reference: MusicReferenceResponse,
        title: String,
        year: Option<u32>,
    },
    Recording {
        group: Option<String>,
        reference: MusicReferenceResponse,
        title: String,
        year: Option<u32>,
    },
    Release {
        album: Option<MusicReferenceResponse>,
        group: Option<String>,
        mediums: Vec<MusicMediumResponse>,
        reference: MusicReferenceResponse,
        status: Option<String>,
        title: String,
        year: Option<u32>,
    },
}

impl From<&MusicCandidate> for MusicCandidateResponse {
    fn from(candidate: &MusicCandidate) -> Self {
        match candidate {
            MusicCandidate::Album {
                group,
                reference,
                title,
                year,
            } => Self::Album {
                group: group.clone(),
                reference: MusicReferenceResponse::new(reference),
                title: title.clone(),
                year: *year,
            },
            MusicCandidate::Recording {
                group,
                reference,
                title,
                year,
            } => Self::Recording {
                group: group.clone(),
                reference: MusicReferenceResponse::new(reference),
                title: title.clone(),
                year: *year,
            },
            MusicCandidate::Release {
                album,
                group,
                mediums,
                reference,
                status,
                title,
                year,
            } => Self::Release {
                album: album.as_ref().map(MusicReferenceResponse::new),
                group: group.clone(),
                mediums: mediums.iter().map(MusicMediumResponse::new).collect(),
                reference: MusicReferenceResponse::new(reference),
                status: status.map(|value| value.as_wire().to_owned()),
                title: title.clone(),
                year: *year,
            },
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(
    description = "Candidates the configured provider reported, in its order.\n\n`available` tells a configured provider apart from no provider at all: an\nempty `items` list is a search that ran and found nothing, while\n`available: false` is a surface the server cannot offer. The `self` link\naddresses the search view the representation reports."
)]
#[non_exhaustive]
struct MusicCandidateListResponse {
    pub available: bool,
    pub items: Vec<MusicCandidateResponse>,
    #[serde(rename = "_links")]
    pub links: SelfLinks,
}

impl MusicCandidateListResponse {
    #[must_use]
    pub(crate) fn new(href: &str, candidates: &[MusicCandidate]) -> Self {
        Self {
            links: SelfLinks::new(href),
            available: true,
            items: candidates
                .iter()
                .map(MusicCandidateResponse::from)
                .collect(),
        }
    }

    #[must_use]
    pub(crate) fn unavailable(href: &str) -> Self {
        Self {
            links: SelfLinks::new(href),
            available: false,
            items: Vec::new(),
        }
    }
}

#[utoipa::path(
    get,
    operation_id = "identify_music",
    path = "/music/identify",
    tag = "library",
    params(IdentifyMusicQuery),
    responses(
        (
            status = OK,
            body = MusicCandidateListResponse,
            content_type = "application/hal+json",
            description = "Candidates the configured provider reported, in its order"
        ),
        (
            status = BAD_REQUEST,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Malformed query string"
        ),
        (
            status = UNAUTHORIZED,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Missing or invalid credentials"
        ),
        (
            status = NOT_FOUND,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "The caller may not read the library"
        ),
        (
            status = UNPROCESSABLE_ENTITY,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "The kind is not one of album, release or recording, or the title is empty"
        ),
        (
            status = INTERNAL_SERVER_ERROR,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Unexpected error"
        ),
    ),
    security(
        ("bearer_auth" = [])
    ),
    description = "The route is a read of the provider, not of the catalogue: it is guarded by\n`ViewMetadata` on the catalogue, returns the provider's candidates in its order and never\nranks them. With no provider configured it answers an `available: false`\ndocument, which a client tells apart from a search that found nothing.",
    summary = "Search the configured music metadata provider"
)]
pub(crate) async fn get_music_identify(
    raw_query: Result<Query<IdentifyMusicQuery>, QueryRejection>,
    caller: AuthenticatedUser,
    State(state): State<AppState>,
) -> Result<Response, ApiError> {
    let Query(query) = raw_query.map_err(ApiError::from)?;
    let kind = MusicKind::from(query.kind);
    let year = query
        .year
        .map(|value| {
            u32::try_from(value).map_err(|_| {
                warn!(
                    target: "security",
                    event = "input_validation_failed",
                    field = "year",
                    reason = "index_out_of_range",
                    "rejected an out-of-range music query year"
                );
                ApiError::UnprocessableEntity("the year is out of range".to_owned())
            })
        })
        .transpose()?;
    let music_query = MusicQuery::try_new(kind, query.title, query.group, year).map_err(|_| {
        warn!(
            target: "security",
            event = "input_validation_failed",
            field = "title",
            reason = "empty",
            "rejected an empty music query title"
        );
        ApiError::UnprocessableEntity("the title must not be empty".to_owned())
    })?;
    let href = "/api/v1/library/music/identify";

    let result = state
        .library_use_case_factory()
        .identify_music()
        .execute(IdentifyMusicCommand::new(caller.user_id(), music_query))
        .await;
    match result {
        Ok(response) => Ok(hal_json(MusicCandidateListResponse::new(
            href,
            response.candidates(),
        ))),
        Err(IdentifyMusicError::Unavailable) => {
            Ok(hal_json(MusicCandidateListResponse::unavailable(href)))
        }
        Err(error) => Err(ApiError::from(error)),
    }
}
