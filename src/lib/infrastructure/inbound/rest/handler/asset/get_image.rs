//! The `get_image` handler: fetch a typed image.

use axum::extract::{Path, Query, State};
use axum::http::{HeaderValue, header};
use axum::response::Response;
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

use crate::application::port::{
    GetImageCommand, GetImageError, GetImageResponse as GetImageResponseData,
};
use crate::domain::NumericID;
use crate::domain::model::Orientation;
use crate::infrastructure::inbound::rest::handler::NoParametersQuery;
use crate::infrastructure::inbound::rest::handler::asset::{
    asset_file_href, asset_image_href, content_href, format_date, parse_asset_id,
};
use crate::infrastructure::inbound::rest::middleware::AuthenticatedUser;
use crate::infrastructure::inbound::rest::{
    ApiError, AppState, CacheControlHeader, ErrorBody, Link, hal_json,
};

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[schema(
    description = "HAL links exposed by a typed-image representation.\n\nThe `self` link addresses the image and `file` names the stored file it\nbacks."
)]
#[non_exhaustive]
struct ImageLinks {
    pub content: Link,
    pub file: Link,
    #[serde(rename = "self")]
    pub self_link: Link,
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "Representation of a typed image.")]
#[non_exhaustive]
struct ImageResponse {
    #[schema(example = json!("2026-01-01"))]
    #[schema(format = "date", example = json!("2026-01-01"))]
    pub created_date: String,
    pub file_id: NumericID,
    pub height_px: i64,
    pub id: NumericID,
    #[serde(rename = "_links")]
    pub links: ImageLinks,
    #[schema(example = json!("cover.png"))]
    pub name: String,
    pub orientation: Orientation,
    pub width_px: i64,
}

impl ImageResponse {
    #[must_use]
    pub(crate) fn from_response(response: &GetImageResponseData) -> Self {
        Self {
            created_date: format_date(response.created_at()),
            file_id: response.file_id(),
            height_px: response.height_px(),
            id: response.id(),
            links: ImageLinks {
                content: content_href("image", response.id()),
                file: Link::new(&asset_file_href(response.file_id())),
                self_link: Link::new(&asset_image_href(response.id())),
            },
            name: response.name().to_owned(),
            orientation: response.orientation(),
            width_px: response.width_px(),
        }
    }
}

impl From<GetImageError> for ApiError {
    fn from(err: GetImageError) -> Self {
        match err {
            GetImageError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            GetImageError::NoSuchImage => Self::NotFound(err.to_string()),
            GetImageError::Unknown(_) => Self::InternalServerError,
        }
    }
}

#[utoipa::path(
    get,
    operation_id = "get_image",
    path = "/image/{image_id}",
    tag = "asset",
    params(
        ("image_id" = NumericID, Path, description = "Identifier of the image to fetch"),
    ),
    responses(
        (
            status = OK,
            body = ImageResponse,
            content_type = "application/hal+json",
            description = "Image found",
            headers(("Cache-Control" = inline(CacheControlHeader), description = "Always `private, max-age=60`"))
        ),
        (
            status = BAD_REQUEST,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Invalid image identifier"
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
            description = "Unknown or unreadable image"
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
    description = "The image follows the read rule of the resource that owns its file. An\nunknown image and an unreadable image answer the same `404 Not Found`.",
    summary = "Fetch a typed image"
)]
pub(crate) async fn get_image(
    _query: Query<NoParametersQuery>,
    Path(image_id_value): Path<String>,
    State(state): State<AppState>,
    caller: AuthenticatedUser,
) -> Result<Response, ApiError> {
    let image_id = parse_asset_id(&image_id_value, "image_id", "invalid image identifier")?;
    let response = state
        .asset_use_case_factory()
        .get_image()
        .execute(GetImageCommand::new(caller.user_id(), image_id))
        .await?;
    let mut representation = hal_json(ImageResponse::from_response(&response));
    representation.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("private, max-age=60"),
    );
    Ok(representation)
}
