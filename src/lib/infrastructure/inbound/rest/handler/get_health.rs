//! The health endpoint.

use axum::extract::Query;
use axum::response::Response;
use serde::Serialize;
use utoipa::ToSchema;

use crate::infrastructure::inbound::rest::handler::NoParametersQuery;
use crate::infrastructure::inbound::rest::{SelfLinks, hal_json};

#[derive(Debug, Serialize, ToSchema)]
#[schema(description = "Service health status.")]
#[non_exhaustive]
pub(crate) struct HealthResponse {
    #[serde(rename = "_links")]
    pub links: SelfLinks,
    #[schema(example = json!("ok"))]
    pub status: String,
}

#[utoipa::path(
    get,
    operation_id = "get_health",
    path = "/health",
    tag = "system",
    servers(
        (url = "http://0.0.0.0:4080", description = "Root of the service, outside /api/v1")
    ),
    responses(
        (
            status = OK,
            body = HealthResponse,
            content_type = "application/hal+json",
            description = "Service is healthy",
        ),
    ),
    security(()),
    description = "Returns `200` with the current health status when the service is running.",
    summary = "Check service health"
)]
pub(crate) async fn get_health(_query: Query<NoParametersQuery>) -> Response {
    hal_json(HealthResponse {
        links: SelfLinks::new("/health"),
        status: "ok".to_owned(),
    })
}
