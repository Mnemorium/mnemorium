//! The `list_files` handler: list the stored files.

use axum::extract::rejection::QueryRejection;
use axum::extract::{Query, State};
use axum::response::Response;
use serde::{Deserialize, Serialize};
use tracing::warn;
use utoipa::{IntoParams, ToSchema};

use crate::application::port::{ListFilesCommand, ListFilesError};
use crate::infrastructure::inbound::rest::handler::asset::FileResponse;
use crate::infrastructure::inbound::rest::handler::{DEFAULT_LIMIT, MAX_LIMIT};
use crate::infrastructure::inbound::rest::middleware::AuthenticatedUser;
use crate::infrastructure::inbound::rest::{ApiError, AppState, ErrorBody, Link, hal_json};

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
#[non_exhaustive]
pub(crate) struct ListFilesQuery {
    #[param(default = 20, minimum = 1, maximum = 100)]
    pub limit: Option<usize>,
    #[param(default = 0, maximum = 18_446_744_073_709_551_615usize)]
    pub offset: Option<usize>,
    pub path: Option<String>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[schema(
    description = "HAL links exposed by a stored-file collection representation.\n\nThe `self` link addresses the collection view the representation is about,\n`next` and `prev` navigate that same view when another page exists, and the\ntemplated `search` link exposes the collection filters (`REQ-API-006`). The\nactive filter and the page size are carried into every link so a filtered or\npaginated listing stays navigable."
)]
#[non_exhaustive]
struct FileListLinks {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<Link>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prev: Option<Link>,
    pub search: Link,
    #[serde(rename = "self")]
    pub self_link: Link,
}

impl FileListLinks {
    #[must_use]
    fn for_page(
        query: &ListFilesQuery,
        limit: usize,
        offset: usize,
        returned: usize,
        total: usize,
    ) -> Self {
        let page_href = |page_offset: usize| {
            let mut href = String::from("/api/v1/asset/file?");
            if let Some(path) = query.path.as_deref() {
                href.push_str("path=");
                for byte in path.bytes() {
                    match byte {
                        b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                            href.push(char::from(byte));
                        }
                        _ => {
                            let high = char::from_digit(u32::from(byte >> 4u8), 16)
                                .unwrap_or('0')
                                .to_ascii_uppercase();
                            let low = char::from_digit(u32::from(byte & 0x0fu8), 16)
                                .unwrap_or('0')
                                .to_ascii_uppercase();
                            href.push('%');
                            href.push(high);
                            href.push(low);
                        }
                    }
                }
                href.push('&');
            }
            href.push_str("limit=");
            href.push_str(&limit.to_string());
            href.push_str("&offset=");
            href.push_str(&page_offset.to_string());
            href
        };
        let next = (offset.saturating_add(returned) < total)
            .then(|| Link::new(&page_href(offset.saturating_add(limit))));
        let prev = (offset > 0).then(|| Link::new(&page_href(offset.saturating_sub(limit))));
        Self {
            next,
            prev,
            search: Link::templated("/api/v1/asset/file{?path,limit,offset}"),
            self_link: Link::new(&page_href(offset)),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "Stored files matching the requested filters.")]
#[non_exhaustive]
struct FileListResponse {
    pub items: Vec<FileResponse>,
    #[serde(rename = "_links")]
    pub links: FileListLinks,
}

impl From<ListFilesError> for ApiError {
    fn from(err: ListFilesError) -> Self {
        match err {
            ListFilesError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            ListFilesError::Unknown(_) => Self::InternalServerError,
        }
    }
}

#[utoipa::path(
    get,
    operation_id = "list_files",
    path = "/file",
    tag = "asset",
    params(ListFilesQuery),
    responses(
        (
            status = OK,
            body = FileListResponse,
            content_type = "application/hal+json",
            description = "Stored files matching the filters"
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
            status = UNPROCESSABLE_ENTITY,
            body = ErrorBody,
            content_type = "application/hal+json",
            description = "The limit is out of range"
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
    description = "Any authenticated caller may list files: a file is listed when its `FILE`\nresource grants `Discover`, so a library asset a caller may read appears and\nanother caller's private upload does not. The collection is paginated and\nfilterable by one exact root-relative path, and returned as a HAL collection\nwith navigation and search links.",
    summary = "List the stored files"
)]
pub(crate) async fn get_file_list(
    raw_query: Result<Query<ListFilesQuery>, QueryRejection>,
    caller: AuthenticatedUser,
    State(state): State<AppState>,
) -> Result<Response, ApiError> {
    let Query(query) = raw_query.map_err(ApiError::from)?;
    let limit = query.limit.unwrap_or(DEFAULT_LIMIT);
    if limit == 0 || limit > MAX_LIMIT {
        warn!(
            target: "security",
            event = "input_validation_failed",
            field = "limit",
            reason = "out_of_range",
            "rejected an out-of-range page limit"
        );
        return Err(ApiError::UnprocessableEntity(format!(
            "limit must be between 1 and {MAX_LIMIT}"
        )));
    }
    let offset = query.offset.unwrap_or(0);
    let response = state
        .asset_use_case_factory()
        .list_files()
        .execute(ListFilesCommand::new(
            caller.user_id(),
            query.path.clone(),
            Some(limit),
            Some(offset),
        ))
        .await?;

    let returned = response.files().len();
    let total = response.total();
    let body = FileListResponse {
        items: response
            .files()
            .iter()
            .map(FileResponse::from_response)
            .collect(),
        links: FileListLinks::for_page(&query, limit, offset, returned, total),
    };
    Ok(hal_json(body))
}
