//! The `get_image_content` handler: read the content of a typed image.

use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, Method};
use axum::response::Response;

use crate::application::port::AssetTarget;
use crate::domain::NumericID;
use crate::infrastructure::inbound::rest::handler::NoParametersQuery;
use crate::infrastructure::inbound::rest::handler::asset::{
    AssetContent, asset_content_response, content_command, parse_asset_id,
};
use crate::infrastructure::inbound::rest::middleware::AuthenticatedUser;
use crate::infrastructure::inbound::rest::{
    AcceptRangesHeader, ContentLength, ContentRangeHeader, EntityTag, HttpDate,
};
use crate::infrastructure::inbound::rest::{ApiError, AppState, ErrorBody};

#[utoipa::path(
    get,
    operation_id = "get_image_content",
    path = "/image/{image_id}/content",
    tag = "asset",
    params(
        ("image_id" = NumericID, Path, description = "Identifier of the image whose content is read"),
        ("Range" = Option<String>, Header, description = "Requested byte range, e.g. `bytes=0-99`"),
        ("If-Range" = Option<String>, Header, description = "Validator bounding a conditional range"),
        ("If-None-Match" = Option<String>, Header, description = "Validator suppressing unchanged content"),
    ),
    responses(
        (
            status = OK,
            body = AssetContent,
            content_type = "*/*",
            description = "Stored bytes of the image",
            headers(
                ("Accept-Ranges" = inline(AcceptRangesHeader), description = "Always `bytes`"),
                ("Content-Length" = inline(ContentLength), description = "Length of the served span"),
                ("ETag" = inline(EntityTag), description = "Validator from the stored digest, when present"),
                ("Last-Modified" = inline(HttpDate), description = "Modification instant of the content"),
            )
        ),
        (
            status = PARTIAL_CONTENT,
            body = AssetContent,
            content_type = "*/*",
            description = "The requested byte range",
            headers(
                ("Accept-Ranges" = inline(AcceptRangesHeader), description = "Always `bytes`"),
                ("Content-Length" = inline(ContentLength), description = "Length of the served span"),
                ("Content-Range" = inline(ContentRangeHeader), description = "Served span and total size"),
                ("ETag" = inline(EntityTag), description = "Validator from the stored digest, when present"),
                ("Last-Modified" = inline(HttpDate), description = "Modification instant of the content"),
            )
        ),
        (
            status = RANGE_NOT_SATISFIABLE,
            description = "The requested range cannot be satisfied",
            headers(
                ("Accept-Ranges" = inline(AcceptRangesHeader), description = "Always `bytes`"),
                ("Content-Range" = inline(ContentRangeHeader), description = "`bytes */<size>`"),
                ("ETag" = inline(EntityTag), description = "Validator from the stored digest, when present"),
                ("Last-Modified" = inline(HttpDate), description = "Modification instant of the content"),
            )
        ),
        (
            status = NOT_MODIFIED,
            description = "The content matches the presented validator",
            headers(
                ("ETag" = inline(EntityTag), description = "Validator from the stored digest, when present"),
                ("Last-Modified" = inline(HttpDate), description = "Modification instant of the content"),
            )
        ),
        (
            status = UNAUTHORIZED,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Missing, invalid or expired session token"
        ),
        (
            status = FORBIDDEN,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "The caller can discover the image but may not view it"
        ),
        (
            status = NOT_FOUND,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Unknown or undiscoverable image"
        ),
        (
            status = SERVICE_UNAVAILABLE,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "The library root is unavailable"
        ),
        (
            status = INTERNAL_SERVER_ERROR,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "Unexpected error or absent file bytes"
        ),
    ),
    security(
        ("bearer_auth" = [])
    ),
    description = "The request is authenticated and the backing file's `View` action is decided\nbefore any byte is read. An asset the caller cannot discover answers `404\nNot Found`; a discoverable one whose action refuses answers `403 Forbidden`;\nneither reads content.",
    summary = "Read the content of a typed image"
)]
pub(crate) async fn get_image_content(
    _query: Query<NoParametersQuery>,
    Path(image_id_value): Path<String>,
    State(state): State<AppState>,
    method: Method,
    headers: HeaderMap,
    caller: AuthenticatedUser,
) -> Result<Response, ApiError> {
    let image_id = parse_asset_id(&image_id_value, "image_id", "invalid image identifier")?;
    let command = content_command(
        caller.user_id(),
        AssetTarget::Image(image_id),
        &headers,
        &method,
    );
    let response = state
        .asset_use_case_factory()
        .get_asset_content()
        .execute(command)
        .await?;
    Ok(asset_content_response(response))
}
