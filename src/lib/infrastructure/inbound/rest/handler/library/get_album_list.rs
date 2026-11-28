//! The `list_albums` handler: list music albums.

use axum::extract::rejection::QueryRejection;
use axum::extract::{Query, State};
use axum::response::Response;
use serde::Deserialize;
use tracing::warn;
use utoipa::IntoParams;

use crate::application::port::ListAlbumsCommand;
use crate::infrastructure::inbound::rest::handler::library::{
    AlbumEmbedded, AlbumListLinks, AlbumListResponse, AlbumSummary,
};
use crate::infrastructure::inbound::rest::handler::{DEFAULT_LIMIT, MAX_LIMIT};
use crate::infrastructure::inbound::rest::middleware::AuthenticatedUser;
use crate::infrastructure::inbound::rest::{ApiError, AppState, ErrorBody, hal_json};

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
#[non_exhaustive]
pub(crate) struct ListAlbumsQuery {
    #[param(default = 20, minimum = 1, maximum = 100)]
    pub limit: Option<usize>,
    pub name: Option<String>,
    #[param(default = 0, maximum = 18_446_744_073_709_551_615usize)]
    pub offset: Option<usize>,
}

#[utoipa::path(
    get,
    operation_id = "list_albums",
    path = "/music/album",
    tag = "library",
    params(ListAlbumsQuery),
    responses(
        (
            status = OK,
            body = AlbumListResponse,
            content_type = "application/hal+json",
            description = "Music albums matching the filters"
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
    description = "Any authenticated caller may list albums: an album is not owned and carries\nno visibility flag, so the collection is the same for every caller. It is\npaginated and filterable, and returned as a HAL collection with navigation\nand search links.",
    summary = "List music albums"
)]
pub(crate) async fn get_album_list(
    raw_query: Result<Query<ListAlbumsQuery>, QueryRejection>,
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
        .list_albums()
        .execute(ListAlbumsCommand::new(
            caller.user_id(),
            query.name.clone(),
            Some(limit),
            Some(offset),
        ))
        .await?;

    let returned = response.albums().len();
    let total = response.total();
    let body = AlbumListResponse {
        embedded: AlbumEmbedded {
            items: response.albums().iter().map(AlbumSummary::from).collect(),
        },
        links: AlbumListLinks::for_page(&query, limit, offset, returned, total),
    };
    Ok(hal_json(body))
}
