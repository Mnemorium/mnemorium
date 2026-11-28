//! Shared Hypertext Application Language (HAL) link types and the `hal_json`
//! response wrapper.
//!
//! See `docs/development/TechnicalDesign.md` § HAL payload guidelines.

use axum::Json;
use axum::http::{HeaderValue, header};
use axum::response::{IntoResponse as _, Response};
use serde::{Deserialize, Serialize};
use utoipa::ToSchema;

pub(crate) const HAL_CONTENT_TYPE: &str = "application/hal+json";

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[schema(description = "A single HAL link.")]
#[non_exhaustive]
pub(crate) struct Link {
    #[schema(min_length = 1, format = "uri-template", pattern = "^/")]
    pub href: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[schema(example = json!(true))]
    pub templated: Option<bool>,
}

impl Link {
    #[must_use]
    pub(crate) fn new(href: &str) -> Self {
        Self {
            href: href.to_owned(),
            templated: None,
        }
    }

    #[must_use]
    pub(crate) fn templated(href: &str) -> Self {
        Self {
            href: href.to_owned(),
            templated: Some(true),
        }
    }
}

#[derive(Debug, Serialize, Deserialize, ToSchema)]
#[schema(
    description = "The `self` link of a HAL representation.\n\nEvery resource representation carries the URI it was served from, so clients\nnever construct or hardcode it themselves."
)]
#[non_exhaustive]
pub(crate) struct SelfLinks {
    #[serde(rename = "self")]
    pub self_link: Link,
}

impl SelfLinks {
    #[must_use]
    pub(crate) fn new(href: &str) -> Self {
        Self {
            self_link: Link::new(href),
        }
    }
}

#[must_use]
pub(crate) fn hal_json<T>(body: T) -> Response
where
    T: Serialize,
{
    let mut response = Json(body).into_response();
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static(HAL_CONTENT_TYPE),
    );
    response
}
