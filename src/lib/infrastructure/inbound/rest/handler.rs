//! The handler tree, the query extractor and the route table.

#![allow(
    clippy::missing_errors_doc,
    reason = "Handler are declared in the OpenAPI spec"
)]

pub(crate) mod asset;
mod get_health;
pub(crate) mod identity;
pub(crate) mod library;
pub(crate) mod user;

#[cfg(feature = "api-docs")]
pub(crate) use self::get_health::{__path_get_health, get_health};

use axum::extract::{FromRequest, Query, Request};
use axum::middleware;
use axum::response::Response;
use utoipa::ToSchema;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Number, Value};
use tracing::warn;

use axum::routing;
#[cfg(feature = "api-docs")]
use utoipa_scalar::Servable as _;

use crate::infrastructure::inbound::rest::handler::asset::asset_routes;
use crate::infrastructure::inbound::rest::handler::identity::identity_routes;
use crate::infrastructure::inbound::rest::handler::library::library_routes;
use crate::infrastructure::inbound::rest::handler::user::user_routes;
use crate::infrastructure::inbound::rest::middleware::{LoginRateLimiter, hal_errors, tracing};
use crate::infrastructure::inbound::rest::{ApiError, AppState, Link, SelfLinks, hal_json};
use crate::infrastructure::{integral_i64, integral_u64};

pub(crate) const TIMESTAMP_FORMAT: &str = "%Y-%m-%dT%H:%M:%SZ";

pub(crate) const DEFAULT_LIMIT: usize = 20;

pub(crate) const MAX_LIMIT: usize = 100;

#[derive(Debug, Serialize, ToSchema)]
#[schema(
    description = "HAL links exposed by the API index.\n\nThe `self` link addresses the index itself; every other relation reaches one\ncontext's entry collection or operation. Item routes are reached from a\nrepresentation, so the index never enumerates them. The `credential`\noperation is published as a URI template because its identifier is part of\nthe path the caller must fill."
)]
#[non_exhaustive]
pub(crate) struct ApiIndexLinks {
    pub credential: Link,
    pub current_user: Link,
    pub file: Link,
    pub gallery: Link,
    pub health: Link,
    pub login: Link,
    pub movie: Link,
    pub music_album: Link,
    pub music_group: Link,
    pub permission: Link,
    pub playlist: Link,
    pub register: Link,
    #[serde(rename = "self")]
    pub self_link: Link,
    pub series: Link,
    pub setup: Link,
    pub token: Link,
    pub upload: Link,
    pub user: Link,
}

#[derive(Debug, Serialize, ToSchema)]
#[schema(
    description = "The public entry point of the API: the one URI a client must know to reach\nthe surface."
)]
#[non_exhaustive]
pub(crate) struct ApiIndexResponse {
    #[serde(rename = "_links")]
    pub links: ApiIndexLinks,
}

pub(crate) struct JsonObject<T>(T);

impl<T> JsonObject<T> {
    pub(crate) fn into_inner(self) -> T {
        self.0
    }
}

#[derive(Debug, serde::Deserialize, utoipa::IntoParams)]
#[serde(deny_unknown_fields)]
pub(crate) struct NoParametersQuery {
    #[serde(skip)]
    #[param(ignore)]
    _private: (),
}

impl<T, S> FromRequest<S> for JsonObject<T>
where
    T: DeserializeOwned,
    S: Send + Sync,
{
    type Rejection = ApiError;

    async fn from_request(req: Request, state: &S) -> Result<Self, Self::Rejection> {
        let axum::Json(value) = axum::Json::<Value>::from_request(req, state)
            .await
            .map_err(ApiError::from)?;
        let normalised = normalise_numbers(value);
        if !normalised.is_object() {
            warn!(
                target: "security",
                event = "input_validation_failed",
                field = "body",
                reason = "not_object",
                "rejected a request body"
            );
            return Err(ApiError::UnprocessableEntity(
                "the request body must be a JSON object".to_owned(),
            ));
        }
        serde_json::from_value(normalised).map(Self).map_err(|_| {
            warn!(
                target: "security",
                event = "deserialization_failed",
                source = "json_body",
                reason = "schema_mismatch",
                "rejected a request body"
            );
            ApiError::UnprocessableEntity(
                "the request body does not match the expected schema".to_owned(),
            )
        })
    }
}

#[utoipa::path(
    get,
    operation_id = "get_api_index",
    path = "/",
    tag = "system",
    responses(
        (
            status = OK,
            body = ApiIndexResponse,
            content_type = "application/hal+json",
            description = "Entry points of the API",
        ),
    ),
    security(()),
    description = "The index is public and identical for every caller, so a client that knows\nonly the API base can reach every context by following its links.",
    summary = "Read the API index"
)]
pub(crate) async fn get_api_index(_query: Query<NoParametersQuery>) -> Response {
    hal_json(ApiIndexResponse {
        links: ApiIndexLinks {
            login: Link::new("/api/v1/identity/login"),
            register: Link::new("/api/v1/identity/register"),
            setup: Link::new("/api/v1/identity/setup"),
            token: Link::new("/api/v1/identity/token"),
            credential: Link::templated("/api/v1/identity/credential/{id}"),
            user: Link::new("/api/v1/user"),
            current_user: Link::new("/api/v1/user/me"),
            file: Link::new("/api/v1/asset/file"),
            gallery: Link::new("/api/v1/library/gallery"),
            permission: Link::new("/api/v1/identity/permission"),
            playlist: Link::new("/api/v1/library/music/playlist"),
            movie: Link::new("/api/v1/library/movie"),
            series: Link::new("/api/v1/library/series"),
            music_group: Link::new("/api/v1/library/music/group"),
            music_album: Link::new("/api/v1/library/music/album"),
            upload: Link::new("/api/v1/asset/upload"),
            health: Link::new("/health"),
            self_link: SelfLinks::new("/api/v1").self_link,
        },
    })
}

fn normalise_numbers(value: Value) -> Value {
    match value {
        Value::Number(number) => {
            if number.is_i64() || number.is_u64() {
                return Value::Number(number);
            }
            let Some(float) = number.as_f64() else {
                return Value::Number(number);
            };
            if !float.is_finite() || float.fract() != 0.0 {
                return Value::Number(number);
            }
            // important: Strict bounds: an integer literal just outside `i64` is parsed as
            // `f64` and rounds to -2^63 or 2^63. Converting that boundary value
            // would turn an out-of-range integer into a valid one, so leave it
            // for serde to reject. An integral `f64` inside these bounds is
            // exactly representable as its target integer.
            let i64_bound = 2.0f64.powi(63);
            if float > -i64_bound
                && float < i64_bound
                && let Some(integer) = integral_i64(float)
            {
                return Value::Number(Number::from(integer));
            }
            let u64_bound = 2.0f64.powi(64);
            if float > 0.0
                && float < u64_bound
                && let Some(integer) = integral_u64(float)
            {
                return Value::Number(Number::from(integer));
            }
            Value::Number(number)
        }
        Value::Array(items) => Value::Array(items.into_iter().map(normalise_numbers).collect()),
        Value::Object(entries) => Value::Object(
            entries
                .into_iter()
                .map(|(key, nested)| (key, normalise_numbers(nested)))
                .collect(),
        ),
        other @ (Value::Null | Value::Bool(_) | Value::String(_)) => other,
    }
}

pub(crate) fn setup_routes(state: &AppState, limiter: &LoginRateLimiter) -> axum::Router {
    let api: OpenApiRouter<()> = OpenApiRouter::new()
        .routes(routes!(get_health::get_health))
        .nest(
            "/api/v1",
            OpenApiRouter::new()
                .routes(routes!(get_api_index))
                .nest("/asset", asset_routes(state))
                .nest("/identity", identity_routes(state, limiter))
                .nest("/library", library_routes(state))
                .nest("/user", user_routes(state)),
        )
        // important: The document declares the index at `/`, which resolves to the
        // `/api/v1/` form of the server entry. Serve that trailing-slash form
        // too, so a client following the document reaches the index.
        .route("/api/v1/", routing::get(get_api_index));

    mount_documentation(api)
        .layer(middleware::from_fn(tracing))
        .layer(middleware::from_fn(hal_errors))
        .into()
}

#[cfg(feature = "api-docs")]
fn mount_documentation(api: OpenApiRouter<()>) -> OpenApiRouter<()> {
    use crate::infrastructure::inbound::rest::openapi;

    let document = openapi();
    let json_document = document.clone();
    let documentation: axum::Router = utoipa_scalar::Scalar::with_url("/doc", document).into();
    let specification: axum::Router = axum::Router::new().route(
        "/doc/openapi.json",
        routing::get(move || {
            let response_document = json_document.clone();
            async move { axum::Json(response_document) }
        }),
    );
    api.merge(OpenApiRouter::from(documentation.merge(specification)))
}

#[cfg(not(feature = "api-docs"))]
fn mount_documentation(api: OpenApiRouter<()>) -> OpenApiRouter<()> {
    api
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;
    use serde::Deserialize;
    use std::error::Error;

    use axum::body::Body as HttpBody;
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt as _;

    #[cfg(feature = "api-docs")]
    use axum::body::to_bytes;
    #[cfg(feature = "api-docs")]
    use axum::http::header::CONTENT_TYPE;

    use crate::infrastructure::inbound::rest::middleware::LoginRateLimiter;
    use crate::test_helpers::app_state;

    #[derive(Debug, Deserialize, PartialEq)]
    struct Body {
        id: i64,
        nested: Vec<u64>,
    }

    #[rstest]
    #[case::no_trailing_slash("/api/v1")]
    #[case::trailing_slash("/api/v1/")]
    #[tokio::test]
    async fn the_api_base_serves_the_index(#[case] uri: &str) -> Result<(), Box<dyn Error>> {
        // Arrange
        let state = app_state()?;
        let (limiter, _cleanup) =
            LoginRateLimiter::new(state.configuration().security().rate_limit());

        // Act
        let request = Request::builder().uri(uri).body(HttpBody::empty())?;
        let response = setup_routes(&state, &limiter).oneshot(request).await?;

        // Assert: the index is registered under the versioned base, so a
        assert_eq!(
            response.status(),
            StatusCode::OK,
            "{uri} must serve the index"
        );
        Ok(())
    }

    #[cfg(feature = "api-docs")]
    #[tokio::test]
    async fn the_served_document_is_the_published_contract() -> Result<(), Box<dyn Error>> {
        // Arrange
        let state = app_state()?;
        let (limiter, _cleanup) =
            LoginRateLimiter::new(state.configuration().security().rate_limit());
        let request = Request::builder()
            .uri("/doc/openapi.json")
            .body(HttpBody::empty())?;

        // Act
        let response = setup_routes(&state, &limiter).oneshot(request).await?;
        let status = response.status();
        let content_type = response
            .headers()
            .get(CONTENT_TYPE)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        let body = to_bytes(response.into_body(), usize::MAX).await?;

        // Assert
        assert_eq!(status, StatusCode::OK);
        assert_eq!(content_type.as_deref(), Some("application/json"));
        assert_eq!(String::from_utf8(body.to_vec())?, crate::openapi_json()?);
        Ok(())
    }

    #[test]
    fn whole_number_floats_become_integers() -> Result<(), Box<dyn Error>> {
        // Arrange
        let value: Value = serde_json::from_str(
            r#"{"id":-1435657098873592.0,"nested":[1.0,9223372036854775808.0]}"#,
        )?;
        // Act
        let body: Body = serde_json::from_value(normalise_numbers(value))?;
        // Assert
        assert_eq!(body.id, -1_435_657_098_873_592);
        assert_eq!(body.nested, [1, 9_223_372_036_854_775_808]);
        Ok(())
    }

    #[test]
    fn a_whole_float_is_read_exactly_before_normalisation() -> Result<(), Box<dyn Error>> {
        // Arrange
        let value: Value = serde_json::from_str(r#"{"id":2251799813685247.0,"nested":[]}"#)?;
        // Act
        let body: Body = serde_json::from_value(normalise_numbers(value))?;
        // Assert
        assert_eq!(body.id, 2_251_799_813_685_247);
        Ok(())
    }

    #[test]
    fn fractional_floats_are_left_for_serde_to_reject() -> Result<(), Box<dyn Error>> {
        // Arrange
        let value: Value = serde_json::from_str(r#"{"id":1.5,"nested":[]}"#)?;
        // Act
        let result = serde_json::from_value::<Body>(normalise_numbers(value));
        // Assert
        assert!(result.is_err());
        Ok(())
    }

    #[test]
    fn an_integer_outside_i64_stays_a_float() -> Result<(), Box<dyn Error>> {
        // Arrange
        let value: Value = serde_json::from_str(r#"{"id":-9223372036854775809,"nested":[]}"#)?;
        // Act
        let result = serde_json::from_value::<Body>(normalise_numbers(value));
        // Assert
        assert!(result.is_err());
        Ok(())
    }
}
