//! The `resolve_music_metadata` handler: resolve a music provider reference into its metadata.

use axum::extract::{Path, Query, State};
use axum::response::Response;
use serde::Serialize;
use tracing::warn;
use utoipa::ToSchema;

use crate::application::port::{ResolveMusicMetadataCommand, ResolveMusicMetadataError};
use crate::domain::model::{
    Edition, ExternalRef, MusicKind, MusicMetadata, MusicTarget, ProductionType, ProviderId,
};
use crate::infrastructure::inbound::rest::handler::NoParametersQuery;
use crate::infrastructure::inbound::rest::handler::library::{
    ArtistCreditResponse, MusicKindRequest, MusicMediumResponse, MusicProviderRequest,
    MusicReferenceResponse, encode_path_segment, format_date,
};
use crate::infrastructure::inbound::rest::middleware::AuthenticatedUser;
use crate::infrastructure::inbound::rest::{ApiError, AppState, ErrorBody, SelfLinks, hal_json};

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "One edition of an album, as identification reports it.")]
#[non_exhaustive]
struct MusicEditionResponse {
    pub country: Option<String>,
    pub mediums: Vec<MusicMediumResponse>,
    pub reference: MusicReferenceResponse,
    #[schema(format = "date")]
    pub release_date: Option<String>,
    pub status: Option<String>,
    pub title: String,
}

impl MusicEditionResponse {
    #[must_use]
    pub(crate) fn new(edition: &Edition) -> Self {
        Self {
            country: edition.country().map(str::to_owned),
            mediums: edition
                .mediums()
                .iter()
                .map(MusicMediumResponse::new)
                .collect(),
            reference: MusicReferenceResponse::new(edition.reference()),
            release_date: edition.release_date().map(format_date),
            status: edition.status().map(|status| status.as_wire().to_owned()),
            title: edition.title().to_owned(),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "The provider-independent metadata document of an identified work.")]
#[serde(tag = "kind", rename_all = "lowercase")]
#[non_exhaustive]
enum MusicMetadataResponse {
    Album {
        artist_credits: Vec<ArtistCreditResponse>,
        editions: Vec<MusicEditionResponse>,
        #[schema(format = "date")]
        first_release_date: Option<String>,
        genres: Vec<String>,
        production_type: Option<String>,
        title: String,
    },
    Recording {
        artist_credits: Vec<ArtistCreditResponse>,
        genres: Vec<String>,
        isrcs: Vec<String>,
        title: String,
    },
    Release {
        album: Option<MusicReferenceResponse>,
        artist_credits: Vec<ArtistCreditResponse>,
        edition: MusicEditionResponse,
        genres: Vec<String>,
    },
}

impl From<&MusicMetadata> for MusicMetadataResponse {
    fn from(metadata: &MusicMetadata) -> Self {
        match metadata {
            MusicMetadata::Album {
                artist_credits,
                editions,
                first_release_date,
                genres,
                production_type,
                title,
                ..
            } => Self::Album {
                artist_credits: artist_credits
                    .iter()
                    .map(ArtistCreditResponse::new)
                    .collect(),
                editions: editions.iter().map(MusicEditionResponse::new).collect(),
                first_release_date: first_release_date.map(format_date),
                genres: genres.clone(),
                production_type: production_type
                    .map(ProductionType::as_wire)
                    .map(str::to_owned),
                title: title.clone(),
            },
            MusicMetadata::Recording {
                artist_credits,
                genres,
                isrcs,
                title,
            } => Self::Recording {
                artist_credits: artist_credits
                    .iter()
                    .map(ArtistCreditResponse::new)
                    .collect(),
                genres: genres.clone(),
                isrcs: isrcs.clone(),
                title: title.clone(),
            },
            MusicMetadata::Release {
                album,
                artist_credits,
                edition,
                genres,
                ..
            } => Self::Release {
                album: album.as_ref().map(MusicReferenceResponse::new),
                artist_credits: artist_credits
                    .iter()
                    .map(ArtistCreditResponse::new)
                    .collect(),
                edition: MusicEditionResponse::new(edition),
                genres: genres.clone(),
            },
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(
    description = "The metadata document of one identified work, when one is available.\n\n`available` tells a configured provider apart from no provider at all, so a\nclient does not read an unconfigured server as a provider that could not\nresolve the reference. The `self` link addresses the resolve view the\nrepresentation reports. Artwork is absent: this surface publishes candidate\nmetadata, and collecting group artwork is a separate capability."
)]
#[non_exhaustive]
struct MusicMetadataDocumentResponse {
    pub available: bool,
    #[serde(rename = "_links")]
    pub links: SelfLinks,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub metadata: Option<MusicMetadataResponse>,
}

impl MusicMetadataDocumentResponse {
    #[must_use]
    pub(crate) fn new(href: &str, metadata: &MusicMetadata) -> Self {
        Self {
            links: SelfLinks::new(href),
            available: true,
            metadata: Some(MusicMetadataResponse::from(metadata)),
        }
    }

    #[must_use]
    pub(crate) fn unavailable(href: &str) -> Self {
        Self {
            links: SelfLinks::new(href),
            available: false,
            metadata: None,
        }
    }
}

#[utoipa::path(
    get,
    operation_id = "resolve_music_metadata",
    path = "/music/identify/{provider}/{kind}/{reference}",
    tag = "library",
    params(
        ("provider" = inline(MusicProviderRequest), Path, description = "Provider that issued the reference"),
        ("kind" = inline(MusicKindRequest), Path, description = "Kind of work: album, release or recording"),
        ("reference" = String, Path, description = "Identifier the provider issued"),
    ),
    responses(
        (
            status = OK,
            body = MusicMetadataDocumentResponse,
            content_type = "application/hal+json",
            description = "The provider-independent metadata document"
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
            description = "The provider is not configured, the caller may not read the library, or the provider does not know the reference"
        ),
        (
            status = UNPROCESSABLE_ENTITY,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "The kind is not one of album, release or recording"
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
    description = "The reference names the provider that issued it and the kind of work it\ndenotes; a provider the server does not serve answers `404 Not Found`. The\nroute is a read of the provider, not of the catalogue, and is guarded by\n`ViewMetadata` on the catalogue. With no provider configured it answers an\n`available: false` document.",
    summary = "Resolve a music provider reference into its metadata"
)]
pub(crate) async fn get_music_identify_metadata(
    _query: Query<NoParametersQuery>,
    Path((provider_value, kind_value, reference_value)): Path<(String, String, String)>,
    caller: AuthenticatedUser,
    State(state): State<AppState>,
) -> Result<Response, ApiError> {
    let provider = ProviderId::parse(&provider_value)
        .filter(|provider| provider.serves_music())
        .ok_or_else(|| {
            warn!(
                target: "security",
                event = "input_validation_failed",
                field = "provider",
                reason = "unknown_provider",
                "rejected an unknown music metadata provider"
            );
            ApiError::NotFound("the music metadata provider is not configured".to_owned())
        })?;
    let kind = MusicKind::parse(&kind_value).ok_or_else(|| ApiError::reject_enum("kind"))?;
    let href = format!(
        "/api/v1/library/music/identify/{}/{}/{}",
        provider.as_str(),
        kind.as_wire(),
        encode_path_segment(&reference_value)
    );
    let reference = ExternalRef::new(provider, reference_value);
    let target = match kind {
        MusicKind::Album => MusicTarget::Album(reference),
        MusicKind::Recording => MusicTarget::Recording(reference),
        MusicKind::Release => MusicTarget::Release(reference),
    };

    let result = state
        .library_use_case_factory()
        .resolve_music_metadata()
        .execute(ResolveMusicMetadataCommand::new(caller.user_id(), target))
        .await;
    match result {
        Ok(Some(response)) => Ok(hal_json(MusicMetadataDocumentResponse::new(
            &href,
            response.metadata(),
        ))),
        Ok(None) => Err(ApiError::NotFound(
            "the music metadata provider does not know the reference".to_owned(),
        )),
        Err(ResolveMusicMetadataError::Unavailable) => {
            Ok(hal_json(MusicMetadataDocumentResponse::unavailable(&href)))
        }
        Err(error) => Err(ApiError::from(error)),
    }
}
