//! The `apply_series_metadata` handler: apply external metadata to a show.

use axum::extract::{Path, Query, State};
use axum::response::Response;

use crate::application::port::ApplySeriesCommand;
use crate::domain::NumericID;
use crate::domain::model::{ExternalRef, ProviderId};
use crate::infrastructure::inbound::rest::handler::library::{
    SeriesResponse, VideoApplyRequest, parse_series_id,
};
use crate::infrastructure::inbound::rest::handler::{JsonObject, NoParametersQuery};
use crate::infrastructure::inbound::rest::middleware::AuthenticatedUser;
use crate::infrastructure::inbound::rest::{ApiError, AppState, ErrorBody, hal_json};

#[utoipa::path(
    post,
    operation_id = "apply_series_metadata",
    path = "/series/{series_id}/apply",
    tag = "library",
    params(
        ("series_id" = NumericID, Path, description = "Identifier of the show"),
    ),
    request_body = VideoApplyRequest,
    responses(
        (
            status = OK,
            body = SeriesResponse,
            content_type = "application/hal+json",
            description = "Metadata applied"
        ),
        (
            status = BAD_REQUEST,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Invalid show identifier or malformed body"
        ),
        (
            status = UNAUTHORIZED,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Missing or invalid credentials"
        ),
        (
            status = FORBIDDEN,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "The caller may not manage the library"
        ),
        (
            status = NOT_FOUND,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Unknown or invisible show, or the provider does not know the reference"
        ),
        (
            status = CONFLICT,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "The applied metadata conflicts with the stored catalogue"
        ),
        (
            status = PAYLOAD_TOO_LARGE,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "The request body exceeds the maximum allowed size"
        ),
        (
            status = UNSUPPORTED_MEDIA_TYPE,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "The request body is not application/json"
        ),
        (
            status = UNPROCESSABLE_ENTITY,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "The provider is not a video provider, or the reference resolves to another kind"
        ),
        (
            status = INTERNAL_SERVER_ERROR,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Unexpected error, the provider failed, or no video metadata provider is configured"
        ),
    ),
    security(
        ("bearer_auth" = [])
    ),
    description = "Only a caller whose `library.manage` scope covers the show may write it. The\nprovider reference is resolved once and its name, plot, first-air date,\ncountry of origin and genres replace the stored values; a value the provider\ndoes not report is cleared. The cover, seasons and episodes are untouched,\nand the apply never creates a season or an episode.",
    summary = "Apply external metadata to a show"
)]
pub(crate) async fn post_series_apply(
    _query: Query<NoParametersQuery>,
    Path(series_id_value): Path<String>,
    State(state): State<AppState>,
    caller: AuthenticatedUser,
    payload: JsonObject<VideoApplyRequest>,
) -> Result<Response, ApiError> {
    let series_id = parse_series_id(&series_id_value)?;
    let request = payload.into_inner();
    let provider = ProviderId::parse(&request.reference.provider)
        .filter(|provider| provider.serves_video())
        .ok_or_else(|| ApiError::reject_enum("provider"))?;
    let reference = ExternalRef::new(provider, request.reference.id);
    let response = state
        .library_use_case_factory()
        .apply_series()
        .execute(ApplySeriesCommand::new(
            caller.user_id(),
            series_id,
            reference,
        ))
        .await?;
    Ok(hal_json(SeriesResponse::from(response.series())))
}
