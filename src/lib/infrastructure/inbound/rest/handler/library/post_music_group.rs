//! The `post_music_group` handler: create a music group.

use axum::extract::{Query, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::Response;
use serde::Deserialize;
use utoipa::ToSchema;

use crate::application::port::CreateMusicGroupCommand;
use crate::domain::NumericID;
use crate::infrastructure::inbound::rest::handler::library::MusicGroupResponse;
use crate::infrastructure::inbound::rest::handler::{JsonObject, NoParametersQuery};
use crate::infrastructure::inbound::rest::middleware::AuthenticatedUser;
use crate::infrastructure::inbound::rest::{ApiError, AppState, ErrorBody, UriReference, hal_json};

#[derive(Debug, Deserialize, ToSchema)]
#[schema(description = "Payload to create a music group.")]
#[non_exhaustive]
pub(crate) struct PostMusicGroupRequest {
    #[schema(example = 1)]
    pub cover_image_id: Option<NumericID>,
    #[schema(
        min_length = 1,
        max_length = 100,
        pattern = r"^[^\s\u0085](?:[\s\S]*[^\s\u0085])?$"
    )]
    pub name: String,
}

#[utoipa::path(
    post,
    operation_id = "post_music_group",
    path = "/music/group",
    tag = "library",
    request_body = PostMusicGroupRequest,
    responses(
        (
            status = CREATED,
            body = MusicGroupResponse,
            content_type = "application/hal+json",
            headers(
                ("Location" = inline(UriReference), description = "URI of the newly created group"),
            ),
            description = "Group created",
        ),
        (
            status = BAD_REQUEST,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Malformed request body"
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
            status = CONFLICT,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "The name is taken, or the cover is not a viewable library image"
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
            description = "The group name is empty or too long"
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
    description = "Creating a group requires `CreateChild` for a music group on the\n**Catalogue**. The name must not begin or end with whitespace and must be unique; the\noptional cover\nmust be a viewable `LIBRARY` image.",
    summary = "Create a music group"
)]
pub(crate) async fn post_music_group(
    _query: Query<NoParametersQuery>,
    State(state): State<AppState>,
    caller: AuthenticatedUser,
    payload: JsonObject<PostMusicGroupRequest>,
) -> Result<Response, ApiError> {
    let request = payload.into_inner();
    let response = state
        .library_use_case_factory()
        .create_music_group()
        .execute(CreateMusicGroupCommand::new(
            caller.user_id(),
            request.name,
            request.cover_image_id,
        ))
        .await?;
    let group = response.group();
    let body = MusicGroupResponse::new(
        group.id(),
        group.stage_name().to_owned(),
        group.cover_image_id(),
    );
    let location = body.links.self_link.href.clone();
    let mut http_response = hal_json(body);
    *http_response.status_mut() = StatusCode::CREATED;
    http_response.headers_mut().insert(
        header::LOCATION,
        HeaderValue::from_str(&location).map_err(|_| ApiError::InternalServerError)?,
    );
    Ok(http_response)
}
