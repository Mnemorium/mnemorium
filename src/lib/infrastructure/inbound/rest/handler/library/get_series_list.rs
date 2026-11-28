//! The `list_series` handler: list shows.

use axum::extract::rejection::QueryRejection;
use axum::extract::{Query, State};
use axum::response::Response;
use serde::Deserialize;
use tracing::warn;
use utoipa::IntoParams;

use crate::application::port::ListSeriesCommand;
use crate::infrastructure::inbound::rest::handler::library::{
    SeriesEmbedded, SeriesListLinks, SeriesListResponse, SeriesSummaryResponse,
};
use crate::infrastructure::inbound::rest::handler::{DEFAULT_LIMIT, MAX_LIMIT};
use crate::infrastructure::inbound::rest::middleware::AuthenticatedUser;
use crate::infrastructure::inbound::rest::{ApiError, AppState, ErrorBody, hal_json};

#[derive(Debug, Deserialize, IntoParams)]
#[serde(deny_unknown_fields)]
#[into_params(parameter_in = Query)]
#[non_exhaustive]
pub(crate) struct ListSeriesQuery {
    #[param(default = 20, minimum = 1, maximum = 100)]
    pub limit: Option<usize>,
    pub name: Option<String>,
    #[param(default = 0, maximum = 18_446_744_073_709_551_615usize)]
    pub offset: Option<usize>,
}

#[utoipa::path(
    get,
    operation_id = "list_series",
    path = "/series",
    tag = "library",
    params(ListSeriesQuery),
    responses(
        (
            status = OK,
            body = SeriesListResponse,
            content_type = "application/hal+json",
            description = "Shows matching the filters"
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
    description = "The collection holds the shows the caller may `Discover`; a show is not\nowned and carries no visibility flag. It is paginated and filterable, and\neach item carries only the show's identifier, name and cover as a navigation\nindex.",
    summary = "List shows"
)]
pub(crate) async fn get_series_list(
    raw_query: Result<Query<ListSeriesQuery>, QueryRejection>,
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
        .list_series()
        .execute(ListSeriesCommand::new(
            caller.user_id(),
            query.name.clone(),
            Some(limit),
            Some(offset),
        ))
        .await?;

    let returned = response.series().len();
    let total = response.total();
    let body = SeriesListResponse {
        embedded: SeriesEmbedded {
            items: response
                .series()
                .iter()
                .map(SeriesSummaryResponse::from)
                .collect(),
        },
        links: SeriesListLinks::for_page(&query, limit, offset, returned, total),
    };
    Ok(hal_json(body))
}
