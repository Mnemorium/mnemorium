//! The `post_series` handler: create a show.

use axum::extract::{Query, State};
use axum::http::{HeaderValue, StatusCode, header};
use axum::response::Response;
use serde::Deserialize;
use tracing::warn;
use utoipa::ToSchema;

use crate::application::port::CreateSeriesCommand;
use crate::domain::NumericID;
use crate::infrastructure::inbound::rest::handler::library::{SeriesResponse, parse_wire_date};
use crate::infrastructure::inbound::rest::handler::{JsonObject, NoParametersQuery};
use crate::infrastructure::inbound::rest::middleware::AuthenticatedUser;
use crate::infrastructure::inbound::rest::{ApiError, AppState, ErrorBody, UriReference, hal_json};

#[derive(Debug, Deserialize, ToSchema)]
#[schema(description = "Payload to create a show.")]
#[non_exhaustive]
pub(crate) struct PostSeriesRequest {
    #[schema(example = "US", pattern = "^[A-Za-z]{2}$")]
    pub country_of_origin: Option<String>,
    #[schema(example = 1)]
    pub cover_image_id: Option<NumericID>,
    #[schema(
        format = "date",
        min_length = 10,
        max_length = 10,
        example = "1990-04-08"
    )]
    pub first_air_date: Option<String>,
    #[schema(min_length = 1)]
    pub genres: Option<Vec<String>>,
    #[schema(
        min_length = 1,
        max_length = 100,
        pattern = r"^[^\s\u0085](?:[\s\S]*[^\s\u0085])?$"
    )]
    pub name: String,
    pub plot: Option<String>,
}

#[utoipa::path(
    post,
    operation_id = "post_series",
    path = "/series",
    tag = "library",
    request_body = PostSeriesRequest,
    responses(
        (
            status = CREATED,
            body = SeriesResponse,
            content_type = "application/hal+json",
            headers(
                ("Location" = inline(UriReference), description = "URI of the newly created show"),
            ),
            description = "Show created",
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
            description = "The cover is not a viewable library image"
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
            description = "The name, country, genre or first-air date is invalid"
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
    description = "Creating a show requires the `CreateChild` action on the catalogue with the\nshow child kind. Creation is insert-only: the schema holds no unique show\nname, so a repeated name creates another show.",
    summary = "Create a show"
)]
pub(crate) async fn post_series(
    _query: Query<NoParametersQuery>,
    State(state): State<AppState>,
    caller: AuthenticatedUser,
    payload: JsonObject<PostSeriesRequest>,
) -> Result<Response, ApiError> {
    let request = payload.into_inner();
    let first_air_date = match request.first_air_date.as_deref() {
        Some(value) => Some(parse_wire_date(value).map_err(|()| {
            warn!(
                target: "security",
                event = "input_validation_failed",
                field = "first_air_date",
                reason = "invalid_date",
                "rejected a malformed first-air date"
            );
            ApiError::UnprocessableEntity("the first air date must use YYYY-MM-DD".to_owned())
        })?),
        None => None,
    };
    let response = state
        .library_use_case_factory()
        .create_series()
        .execute(CreateSeriesCommand::new(
            caller.user_id(),
            request.name,
            request.plot,
            request.country_of_origin,
            first_air_date,
            request.genres.unwrap_or_default(),
            request.cover_image_id,
        ))
        .await?;
    let body = SeriesResponse::from(response.series());
    let location = body.links.self_link.href.clone();
    let mut http_response = hal_json(body);
    *http_response.status_mut() = StatusCode::CREATED;
    http_response.headers_mut().insert(
        header::LOCATION,
        HeaderValue::from_str(&location).map_err(|_| ApiError::InternalServerError)?,
    );
    Ok(http_response)
}
