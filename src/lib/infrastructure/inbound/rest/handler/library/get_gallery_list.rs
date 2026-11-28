//! The `list_galleries` handler: list galleries.

use axum::extract::rejection::QueryRejection;
use axum::extract::{Query, State};
use axum::response::Response;
use serde::{Deserialize, Serialize};
use tracing::warn;
use utoipa::{IntoParams, ToSchema};

use crate::application::port::{ListGalleriesCommand, ListGalleriesError};
use crate::domain::NumericID;
use crate::infrastructure::inbound::rest::handler::library::GalleryResponse;
use crate::infrastructure::inbound::rest::handler::{DEFAULT_LIMIT, MAX_LIMIT};
use crate::infrastructure::inbound::rest::middleware::AuthenticatedUser;
use crate::infrastructure::inbound::rest::{ApiError, AppState, ErrorBody, Link, hal_json};

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
#[non_exhaustive]
pub(crate) struct ListGalleriesQuery {
    pub is_public: Option<bool>,
    #[param(default = 20, minimum = 1, maximum = 100)]
    pub limit: Option<usize>,
    pub name: Option<String>,
    #[param(default = 0, maximum = 18_446_744_073_709_551_615usize)]
    pub offset: Option<usize>,
    pub owner_id: Option<NumericID>,
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[schema(
    description = "HAL links exposed by a gallery collection representation.\n\nThe `self` link addresses the collection view the representation is about,\n`next` and `prev` navigate that same view when another page exists, and the\ntemplated `search` link exposes the collection filters. The active filters\nand the page size are carried into every link so a filtered or paginated\nlisting stays navigable."
)]
#[non_exhaustive]
struct GalleryListLinks {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub next: Option<Link>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub prev: Option<Link>,
    pub search: Link,
    #[serde(rename = "self")]
    pub self_link: Link,
}

impl GalleryListLinks {
    #[must_use]
    pub(crate) fn for_page(
        query: &ListGalleriesQuery,
        limit: usize,
        offset: usize,
        returned: usize,
        total: usize,
    ) -> Self {
        let page_href = |page_offset: usize| {
            let mut href = String::from("/api/v1/library/gallery?");
            if let Some(name) = query.name.as_deref() {
                href.push_str("name=");
                for byte in name.bytes() {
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
            if let Some(is_public) = query.is_public {
                href.push_str("is_public=");
                href.push_str(if is_public { "true" } else { "false" });
                href.push('&');
            }
            if let Some(owner_id) = query.owner_id {
                href.push_str("owner_id=");
                href.push_str(&owner_id.to_string());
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
            search: Link::templated(
                "/api/v1/library/gallery{?name,is_public,owner_id,limit,offset}",
            ),
            self_link: Link::new(&page_href(offset)),
        }
    }
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "Galleries matching the requested filters.")]
#[non_exhaustive]
struct GalleryListResponse {
    pub items: Vec<GalleryResponse>,
    #[serde(rename = "_links")]
    pub links: GalleryListLinks,
}

impl From<ListGalleriesError> for ApiError {
    fn from(err: ListGalleriesError) -> Self {
        match err {
            ListGalleriesError::NoSuchCaller => Self::Unauthorized(err.to_string()),
            ListGalleriesError::Unknown(_) => Self::InternalServerError,
        }
    }
}

#[utoipa::path(
    get,
    operation_id = "list_galleries",
    path = "/gallery",
    tag = "library",
    params(ListGalleriesQuery),
    responses(
        (
            status = OK,
            body = GalleryListResponse,
            content_type = "application/hal+json",
            description = "Galleries matching the filters"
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
    description = "Any authenticated caller may list galleries: public galleries are visible to\nall, private galleries only to their owner and the Root Admin. The\ncollection is paginated and filterable, and returned as a HAL collection\nwith navigation and search links.",
    summary = "List galleries"
)]
pub(crate) async fn get_gallery_list(
    raw_query: Result<Query<ListGalleriesQuery>, QueryRejection>,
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
        .library_use_case_factory()
        .list_galleries()
        .execute(ListGalleriesCommand::new(
            caller.user_id(),
            query.name.clone(),
            query.is_public,
            query.owner_id,
            Some(limit),
            Some(offset),
        ))
        .await?;

    let returned = response.galleries().len();
    let total = response.total();
    let body = GalleryListResponse {
        items: response
            .galleries()
            .iter()
            .cloned()
            .map(GalleryResponse::from)
            .collect(),
        links: GalleryListLinks::for_page(&query, limit, offset, returned, total),
    };
    Ok(hal_json(body))
}
