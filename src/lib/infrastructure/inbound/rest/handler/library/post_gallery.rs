//! The `post_gallery` handler: create a gallery.

use axum::extract::{Query, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::Response;
use serde::Deserialize;
use utoipa::ToSchema;

use crate::application::port::{CreateGalleryCommand, CreateGalleryError};
use crate::infrastructure::inbound::rest::handler::library::GalleryResponse;
use crate::infrastructure::inbound::rest::handler::{JsonObject, NoParametersQuery};
use crate::infrastructure::inbound::rest::middleware::AuthenticatedUser;
use crate::infrastructure::inbound::rest::{ApiError, AppState, ErrorBody, UriReference, hal_json};

#[derive(Debug, Deserialize, ToSchema)]
#[schema(description = "Payload to create a gallery owned by the caller.")]
#[non_exhaustive]
pub(crate) struct PostGalleryRequest {
    #[serde(default)]
    pub is_public: bool,
    #[schema(
        min_length = 1,
        max_length = 100,
        pattern = r"^[^\s\u0085](?:[\s\S]*[^\s\u0085])?$"
    )]
    pub name: String,
}

impl From<CreateGalleryError> for ApiError {
    fn from(err: CreateGalleryError) -> Self {
        match err {
            CreateGalleryError::InvalidName | CreateGalleryError::NameTooLong => {
                Self::UnprocessableEntity(err.to_string())
            }
            CreateGalleryError::NameAlreadyExists => Self::Conflict(err.to_string()),
            CreateGalleryError::Forbidden => Self::Forbidden(err.to_string()),
            CreateGalleryError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            CreateGalleryError::Unknown(_) => Self::InternalServerError,
        }
    }
}

#[utoipa::path(
    post,
    operation_id = "post_gallery",
    path = "/gallery",
    tag = "library",
    request_body = PostGalleryRequest,
    responses(
        (
            status = CREATED,
            body = GalleryResponse,
            content_type = "application/hal+json",
            headers(
                ("Location" = inline(UriReference), description = "URI of the newly created gallery"),
            ),
            description = "Gallery created",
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
            status = FORBIDDEN,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "The caller may not create a gallery"
        ),
        (
            status = UNPROCESSABLE_ENTITY,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "The gallery name is empty or too long"
        ),
        (
            status = CONFLICT,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "The caller already owns a gallery with this name"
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
    description = "A caller the `CreateChild` action on `GALLERY_COLLECTION` admits creates a\ngallery. The name is required, at most 100 characters long and must not begin or end\nwith whitespace;\n`is_public` defaults to `false` and selects a public or private gallery.\nPublic grants the viewer actions only, never moderation.",
    summary = "Create a gallery"
)]
pub(crate) async fn post_gallery(
    _query: Query<NoParametersQuery>,
    State(state): State<AppState>,
    caller: AuthenticatedUser,
    payload: JsonObject<PostGalleryRequest>,
) -> Result<Response, ApiError> {
    let request = payload.into_inner();
    let response = state
        .library_use_case_factory()
        .create_gallery()
        .execute(CreateGalleryCommand::new(
            caller.user_id(),
            request.name,
            request.is_public,
        ))
        .await?;
    let body = GalleryResponse::from(response);
    let location = body.links.self_link.href.clone();
    let mut http_response = hal_json(body);
    *http_response.status_mut() = StatusCode::CREATED;
    http_response.headers_mut().insert(
        header::LOCATION,
        HeaderValue::from_str(&location).map_err(|_| ApiError::InternalServerError)?,
    );
    Ok(http_response)
}
