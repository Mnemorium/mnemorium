//! The `asset` handler module: its routes and the representations shared by its handlers.

mod delete_upload;
mod get_audio;
mod get_audio_content;
mod get_audio_file;
mod get_file;
mod get_file_content;
mod get_file_list;
mod get_image;
mod get_image_content;
mod get_image_file;
mod get_upload;
mod get_video;
mod get_video_content;
mod get_video_file;
mod post_upload;
mod post_upload_complete;
mod put_upload_chunk;

use std::borrow::Cow;

use axum::body::Body;
use axum::extract::DefaultBodyLimit;
use axum::http::{HeaderMap, HeaderName, HeaderValue, Method, StatusCode, header};
use axum::middleware;
use axum::response::{IntoResponse as _, Response};
use chrono::{NaiveDate, NaiveDateTime};
use serde::{Deserialize, Serialize};
use tokio_util::io::ReaderStream;
use tracing::warn;
use utoipa::openapi::RefOr;
use utoipa::openapi::schema::{KnownFormat, ObjectBuilder, Schema, SchemaFormat, Type};
use utoipa::{PartialSchema, ToSchema};
use utoipa_axum::router::{OpenApiRouter, UtoipaMethodRouterExt as _};
use utoipa_axum::routes;

use crate::application::port::{
    AssetTarget, ContentOutcome, GetAssetContentCommand, GetAssetContentError,
    GetAssetContentResponse, GetFileResponse as GetFileResponseData,
};
use crate::domain::NumericID;
use crate::infrastructure::inbound::rest::handler::TIMESTAMP_FORMAT;
use crate::infrastructure::inbound::rest::handler::user::user_self_href;
use crate::infrastructure::inbound::rest::middleware::authenticate;
use crate::infrastructure::inbound::rest::{ApiError, AppState, Link};
use crate::infrastructure::outbound::jwt::JwtTokenProvider;

const DATE_FORMAT: &str = "%Y-%m-%d";

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[schema(
    description = "HAL links exposed by an upload-session representation.\n\nThe `self` link addresses the session itself; the templated `chunk` link\nlets clients discover where to store a chunk instead of building the URL\nfrom the identifiers; the `complete` link lets clients discover how to\nfinish the session."
)]
#[non_exhaustive]
pub(crate) struct UploadSessionLinks {
    pub chunk: Link,
    pub complete: Link,
    #[serde(rename = "self")]
    pub self_link: Link,
}

impl UploadSessionLinks {
    #[must_use]
    pub(crate) fn for_upload(upload_id: NumericID) -> Self {
        Self {
            chunk: Link::templated(&format!(
                "/api/v1/asset/upload/{upload_id}/chunk/{{chunk_number}}"
            )),
            complete: Link::new(&format!("/api/v1/asset/upload/{upload_id}/complete")),
            self_link: Link::new(&upload_self_href(upload_id)),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(
    description = "State of an upload session returned by a successful lookup or chunk store."
)]
#[non_exhaustive]
pub(crate) struct UploadSessionResponse {
    #[schema(example = json!("110"))]
    pub bitmap: String,
    #[schema(format = "date-time", example = json!("2026-01-01T12:00:00Z"))]
    pub expires_at: String,
    pub file_id: Option<NumericID>,
    pub is_finished: bool,
    #[serde(rename = "_links")]
    pub links: UploadSessionLinks,
    pub total_chunks: usize,
}

impl UploadSessionResponse {
    #[must_use]
    pub(crate) fn new(
        upload_id: NumericID,
        bitmap: String,
        total_chunks: usize,
        expires_at: NaiveDateTime,
        is_finished: bool,
        file_id: Option<NumericID>,
    ) -> Self {
        Self {
            bitmap,
            expires_at: expires_at.format(TIMESTAMP_FORMAT).to_string(),
            file_id,
            is_finished,
            links: UploadSessionLinks::for_upload(upload_id),
            total_chunks,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[schema(
    description = "HAL links exposed by a stored-file representation.\n\nThe `self` link addresses the file; `owner` names the account that owns it,\nand `image`, `audio` and `video` name the typed medium the file backs when\none exists."
)]
#[non_exhaustive]
pub(crate) struct FileLinks {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub audio: Option<Link>,
    pub content: Link,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub image: Option<Link>,
    pub owner: Link,
    #[serde(rename = "self")]
    pub self_link: Link,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub video: Option<Link>,
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(
    description = "Representation of a stored file.\n\nThe fetched file and a stored-file collection item are the same resource, so\none representation serves both and `_links.self` of an item is the route\n`get_file` serves (`REQ-API-004`, `REQ-API-005`)."
)]
#[non_exhaustive]
pub(crate) struct FileResponse {
    pub id: NumericID,
    pub is_public: bool,
    #[serde(rename = "_links")]
    pub links: FileLinks,
    #[schema(
        example = json!("image/png"),
        pattern = "^[A-Za-z0-9!#$&^_.+-]+/[A-Za-z0-9!#$&^_.+-]+$"
    )]
    pub mime_type: String,
    #[schema(format = "date-time", example = json!("2026-01-01T12:00:00Z"))]
    pub modified_at: String,
    #[schema(example = json!("UPLOADED"))]
    pub origin: String,
    #[schema(example = json!("12_cover.png"))]
    pub path: String,
    pub size_bytes: i64,
    #[schema(format = "date", example = json!("2026-01-01"))]
    pub uploaded_date: String,
}

impl FileResponse {
    #[must_use]
    pub(crate) fn from_response(response: &GetFileResponseData) -> Self {
        Self {
            id: response.id(),
            is_public: response.is_public(),
            links: FileLinks {
                audio: response
                    .audio_id()
                    .map(|id| Link::new(&asset_audio_href(id))),
                content: content_href("file", response.id()),
                image: response
                    .image_id()
                    .map(|id| Link::new(&asset_image_href(id))),
                owner: Link::new(&user_self_href(response.owner_id())),
                self_link: Link::new(&asset_file_href(response.id())),
                video: response
                    .video_id()
                    .map(|id| Link::new(&asset_video_href(id))),
            },
            mime_type: response.mime_type_id().to_owned(),
            modified_at: response.modified_at().format(TIMESTAMP_FORMAT).to_string(),
            origin: response.origin().as_str().to_owned(),
            path: response.path().to_owned(),
            size_bytes: response.size_bytes(),
            uploaded_date: format_date(response.uploaded_at()),
        }
    }
}

#[derive(Debug)]
#[non_exhaustive]
pub(crate) struct AssetContent;

impl PartialSchema for AssetContent {
    fn schema() -> RefOr<Schema> {
        ObjectBuilder::new()
            .schema_type(Type::String)
            .format(Some(SchemaFormat::KnownFormat(KnownFormat::Binary)))
            .description(Some("Raw bytes of a stored asset."))
            .into()
    }
}

impl ToSchema for AssetContent {
    fn name() -> Cow<'static, str> {
        Cow::Borrowed("AssetContent")
    }

    fn schemas(_schemas: &mut Vec<(String, RefOr<Schema>)>) {}
}

impl From<GetAssetContentError> for ApiError {
    fn from(err: GetAssetContentError) -> Self {
        match err {
            GetAssetContentError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            GetAssetContentError::NoSuchAsset => Self::NotFound(err.to_string()),
            GetAssetContentError::Forbidden => Self::Forbidden(err.to_string()),
            GetAssetContentError::LibraryUnavailable => Self::ServiceUnavailable(err.to_string()),
            GetAssetContentError::BytesMissing | GetAssetContentError::Unknown(_) => {
                Self::InternalServerError
            }
        }
    }
}

#[must_use]
pub(crate) fn upload_self_href(upload_id: NumericID) -> String {
    format!("/api/v1/asset/upload/{upload_id}")
}

#[must_use]
pub(crate) fn asset_file_href(file_id: NumericID) -> String {
    format!("/api/v1/asset/file/{file_id}")
}

#[must_use]
pub(crate) fn asset_image_href(image_id: NumericID) -> String {
    format!("/api/v1/asset/image/{image_id}")
}

#[must_use]
pub(crate) fn asset_audio_href(audio_id: NumericID) -> String {
    format!("/api/v1/asset/audio/{audio_id}")
}

#[must_use]
pub(crate) fn asset_video_href(video_id: NumericID) -> String {
    format!("/api/v1/asset/video/{video_id}")
}

#[must_use]
pub(crate) fn content_href(kind: &str, id: NumericID) -> Link {
    Link::new(&format!("/api/v1/asset/{kind}/{id}/content"))
}

fn format_date(value: NaiveDate) -> String {
    value.format(DATE_FORMAT).to_string()
}

pub(crate) fn content_command(
    caller_id: NumericID,
    target: AssetTarget,
    headers: &HeaderMap,
    method: &Method,
) -> GetAssetContentCommand {
    GetAssetContentCommand::new(caller_id, target)
        .with_head(*method == Method::HEAD)
        .with_range(
            headers
                .get(header::RANGE)
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned),
        )
        .with_if_none_match(
            headers
                .get(header::IF_NONE_MATCH)
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned),
        )
        .with_if_range(
            headers
                .get(header::IF_RANGE)
                .and_then(|value| value.to_str().ok())
                .map(str::to_owned),
        )
}

pub(crate) fn asset_content_response(data: GetAssetContentResponse) -> Response {
    let outcome = data.outcome();
    let status = match outcome {
        ContentOutcome::Full => StatusCode::OK,
        ContentOutcome::Partial => StatusCode::PARTIAL_CONTENT,
        ContentOutcome::NotModified => StatusCode::NOT_MODIFIED,
        ContentOutcome::Unsatisfiable => StatusCode::RANGE_NOT_SATISFIABLE,
    };
    let mut response = status.into_response();
    let headers = response.headers_mut();
    headers.insert(
        HeaderName::from_static("accept-ranges"),
        HeaderValue::from_static("bytes"),
    );
    let content_type = HeaderValue::from_str(data.mime_type_id())
        .unwrap_or_else(|_error| HeaderValue::from_static("application/octet-stream"));
    headers.insert(header::CONTENT_TYPE, content_type);
    if let Some(etag) = data.etag()
        && let Ok(value) = HeaderValue::from_str(etag)
    {
        headers.insert(HeaderName::from_static("etag"), value);
    }
    let modified_at = data.modified_at().format("%a, %d %b %Y %H:%M:%S GMT");
    if let Ok(value) = HeaderValue::from_str(&modified_at.to_string()) {
        headers.insert(HeaderName::from_static("last-modified"), value);
    }
    match outcome {
        ContentOutcome::Full => {
            headers.insert(
                HeaderName::from_static("content-length"),
                HeaderValue::from_str(&data.size_bytes().to_string())
                    .unwrap_or_else(|_error| HeaderValue::from_static("0")),
            );
        }
        ContentOutcome::Partial => {
            if let Some((start, end)) = data.selected_range() {
                headers.insert(
                    HeaderName::from_static("content-range"),
                    HeaderValue::from_str(&format!("bytes {start}-{end}/{}", data.size_bytes()))
                        .unwrap_or_else(|_error| HeaderValue::from_static("bytes */0")),
                );
                headers.insert(
                    HeaderName::from_static("content-length"),
                    HeaderValue::from_str(&end.saturating_sub(start).saturating_add(1).to_string())
                        .unwrap_or_else(|_error| HeaderValue::from_static("0")),
                );
            }
        }
        ContentOutcome::Unsatisfiable => {
            headers.insert(
                HeaderName::from_static("content-range"),
                HeaderValue::from_str(&format!("bytes */{}", data.size_bytes()))
                    .unwrap_or_else(|_error| HeaderValue::from_static("bytes */0")),
            );
        }
        ContentOutcome::NotModified => {}
    }
    if let Some(reader) = data.into_reader() {
        *response.body_mut() = Body::from_stream(ReaderStream::new(reader));
    }
    response
}

pub(crate) fn content_disposition(name: &str) -> HeaderValue {
    if name.is_empty() {
        return HeaderValue::from_static("attachment; filename=\"download\"");
    }
    if is_plain(name) {
        return HeaderValue::from_str(&format!("attachment; filename=\"{name}\""))
            .unwrap_or_else(|_error| HeaderValue::from_static("attachment"));
    }
    let encoded = rfc5987(name);
    HeaderValue::from_str(&format!(
        "attachment; filename=\"{}\"; filename*=UTF-8''{encoded}",
        sanitized(name)
    ))
    .unwrap_or_else(|_error| HeaderValue::from_static("attachment"))
}

fn is_plain(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .all(|character| character.is_ascii_alphanumeric() || " ._-".contains(character))
}

fn sanitized(name: &str) -> String {
    let fallback: String = name
        .chars()
        .map(|character| {
            if character.is_ascii_alphanumeric() || " ._-".contains(character) {
                character
            } else {
                '_'
            }
        })
        .collect();
    if fallback.trim_matches(['.', ' ']).is_empty() {
        "download".to_owned()
    } else {
        fallback
    }
}

fn rfc5987(name: &str) -> String {
    use std::fmt::Write as _;
    let mut encoded = String::new();
    for byte in name.bytes() {
        if byte.is_ascii_alphanumeric()
            || matches!(
                byte,
                b'!' | b'#' | b'$' | b'&' | b'+' | b'-' | b'.' | b'^' | b'_' | b'`' | b'|' | b'~'
            )
        {
            encoded.push(char::from(byte));
        } else {
            let _ignored = write!(encoded, "%{byte:02X}");
        }
    }
    encoded
}

pub(crate) fn parse_asset_id(
    value: &str,
    field: &'static str,
    message: &'static str,
) -> Result<NumericID, ApiError> {
    value.parse::<NumericID>().map_err(|_error| {
        warn!(
            target: "security",
            event = "input_validation_failed",
            field = field,
            reason = "invalid_identifier",
            "rejected a malformed asset identifier"
        );
        ApiError::BadRequest(message.to_owned())
    })
}

#[cfg(feature = "api-docs")]
pub(crate) fn asset_router(chunk_body_limit: Option<usize>) -> OpenApiRouter<AppState> {
    authenticated_asset_router(chunk_body_limit).merge(content_asset_router())
}

fn authenticated_asset_router(chunk_body_limit: Option<usize>) -> OpenApiRouter<AppState> {
    let chunk = chunk_body_limit.map_or_else(
        || OpenApiRouter::new().routes(routes!(put_upload_chunk::put_upload_chunk)),
        |limit| {
            OpenApiRouter::new().routes(
                routes!(put_upload_chunk::put_upload_chunk).layer(DefaultBodyLimit::max(limit)),
            )
        },
    );

    OpenApiRouter::new()
        .routes(routes!(post_upload::post_upload))
        .routes(routes!(post_upload_complete::post_upload_complete))
        .routes(routes!(delete_upload::delete_upload))
        .routes(routes!(get_upload::get_upload))
        .merge(chunk)
        .routes(routes!(get_file::get_file))
        .routes(routes!(get_file_list::get_file_list))
        .routes(routes!(get_image::get_image))
        .routes(routes!(get_image_file::get_image_file))
        .routes(routes!(get_audio::get_audio))
        .routes(routes!(get_audio_file::get_audio_file))
        .routes(routes!(get_video::get_video))
        .routes(routes!(get_video_file::get_video_file))
}

fn content_asset_router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(get_file_content::get_file_content))
        .routes(routes!(get_image_content::get_image_content))
        .routes(routes!(get_audio_content::get_audio_content))
        .routes(routes!(get_video_content::get_video_content))
}

pub(crate) fn asset_routes(state: &AppState) -> OpenApiRouter<()> {
    // important: The chunk endpoint receives a full chunk (up to `chunk_size_bytes`), which
    // exceeds axum's 2 MiB default request body limit, so that route's limit is
    // raised to the configured chunk size; every other route keeps the default.
    // The limit is fixed when the router is built, so
    // `asset.upload.chunk_size_bytes` is a startup-only setting
    // (`STY-RUST-073`): a change applies after a restart.
    let chunk_body_limit =
        usize::try_from(state.configuration().asset().upload().chunk_size_bytes())
            .unwrap_or(usize::MAX);

    authenticated_asset_router(Some(chunk_body_limit))
        .merge(content_asset_router())
        .route_layer(middleware::from_fn_with_state(
            state.clone(),
            authenticate::<JwtTokenProvider>,
        ))
        .with_state(state.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_plain_name_is_a_quoted_filename() {
        // Act
        let value = content_disposition("holiday.png");

        // Assert
        assert_eq!(value, "attachment; filename=\"holiday.png\"");
    }

    #[test]
    fn a_quote_and_a_separator_are_encoded() {
        // Act
        let value = content_disposition("a\"b/c.png");

        // Assert
        assert_eq!(
            value,
            "attachment; filename=\"a_b_c.png\"; filename*=UTF-8''a%22b%2Fc.png"
        );
    }

    #[test]
    fn a_non_ascii_name_round_trips_through_the_encoded_parameter() {
        // Act
        let value = content_disposition("café.png");

        // Assert
        assert!(
            value
                .to_str()
                .is_ok_and(|text| text.contains("filename*=UTF-8''caf%C3%A9.png"))
        );
    }

    #[test]
    fn a_crlf_attempt_never_reaches_the_header() {
        // Act
        let value = content_disposition("a\r\nSet-Cookie: x.png");

        // Assert
        assert!(!value.to_str().unwrap_or_default().contains('\r'));
        assert!(!value.to_str().unwrap_or_default().contains('\n'));
        assert!(value.to_str().is_ok_and(|text| text.contains("%0D%0A")));
    }

    #[test]
    fn a_name_without_a_usable_fallback_degrades_to_download() {
        // Act
        let value = content_disposition("");

        // Assert
        assert_eq!(value, "attachment; filename=\"download\"");
    }

    #[test]
    fn the_content_command_carries_the_caller_and_request_values() {
        // Arrange
        let mut headers = HeaderMap::new();
        headers.insert(header::RANGE, HeaderValue::from_static("bytes=0-9"));
        headers.insert(header::IF_NONE_MATCH, HeaderValue::from_static("etag"));
        headers.insert(header::IF_RANGE, HeaderValue::from_static("if-range"));

        // Act
        let command = content_command(9, AssetTarget::File(100), &headers, &Method::HEAD);

        // Assert
        assert_eq!(command.caller_id(), 9);
        assert!(command.head());
        assert_eq!(command.range(), Some("bytes=0-9"));
        assert_eq!(command.if_none_match(), Some("etag"));
        assert_eq!(command.if_range(), Some("if-range"));
    }
}
