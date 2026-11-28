//! The REST adapter: the router, the API error and the `OpenAPI` document.

mod api_error;
mod app_state;
mod hal;
pub(crate) mod handler;
pub(crate) mod middleware;

pub(crate) use self::api_error::{ApiError, ApiErrorMessage, ErrorBody, error_response};
pub(crate) use self::app_state::AppState;
pub(crate) use self::hal::{HAL_CONTENT_TYPE, Link, SelfLinks, hal_json};

use std::borrow::Cow;
use utoipa::openapi::RefOr;
use utoipa::openapi::schema::{KnownFormat, ObjectBuilder, Schema, SchemaFormat, Type};

#[cfg(feature = "api-docs")]
use utoipa::OpenApi as _;
#[cfg(feature = "api-docs")]
use utoipa::openapi::OpenApi;
#[cfg(feature = "api-docs")]
use utoipa::openapi::header::HeaderBuilder;
#[cfg(feature = "api-docs")]
use utoipa::openapi::path::{Operation, PathItem};
#[cfg(feature = "api-docs")]
use utoipa::openapi::response::ResponseBuilder;
#[cfg(feature = "api-docs")]
use utoipa::openapi::security::Http;
#[cfg(feature = "api-docs")]
use utoipa::openapi::security::HttpAuthScheme;
#[cfg(feature = "api-docs")]
use utoipa::openapi::security::SecurityScheme;
use utoipa::{PartialSchema, ToSchema};
#[cfg(feature = "api-docs")]
use utoipa_axum::router::OpenApiRouter;
#[cfg(feature = "api-docs")]
use utoipa_axum::routes;

#[cfg(feature = "api-docs")]
use crate::infrastructure::inbound::rest::handler::asset::asset_router;
#[cfg(feature = "api-docs")]
use crate::infrastructure::inbound::rest::handler::identity::{
    identity_protected_router, identity_public_router,
};
#[cfg(feature = "api-docs")]
use crate::infrastructure::inbound::rest::handler::library::library_router;
#[cfg(feature = "api-docs")]
use crate::infrastructure::inbound::rest::handler::user::user_router;
#[cfg(feature = "api-docs")]
use crate::infrastructure::inbound::rest::handler::{
    __path_get_api_index, __path_get_health, get_api_index, get_health,
};

#[derive(Debug)]
#[non_exhaustive]
pub(crate) struct UriReference;

impl PartialSchema for UriReference {
    fn schema() -> RefOr<Schema> {
        ObjectBuilder::new()
            .schema_type(Type::String)
            .format(Some(SchemaFormat::Custom("uri-reference".to_owned())))
            .description(Some("A URI reference.".to_owned()))
            .into()
    }
}

impl ToSchema for UriReference {
    fn name() -> Cow<'static, str> {
        Cow::Borrowed("UriReference")
    }

    fn schemas(_schemas: &mut Vec<(String, RefOr<Schema>)>) {}
}

#[derive(Debug)]
#[non_exhaustive]
pub(crate) struct ContentLength;

impl PartialSchema for ContentLength {
    fn schema() -> RefOr<Schema> {
        ObjectBuilder::new()
            .schema_type(Type::Integer)
            .format(Some(SchemaFormat::KnownFormat(KnownFormat::Int64)))
            .description(Some("Length of the served span, in bytes.".to_owned()))
            .into()
    }
}

impl ToSchema for ContentLength {
    fn name() -> Cow<'static, str> {
        Cow::Borrowed("ContentLength")
    }

    fn schemas(_schemas: &mut Vec<(String, RefOr<Schema>)>) {}
}

#[derive(Debug)]
#[non_exhaustive]
pub(crate) struct ChunkBody;

impl PartialSchema for ChunkBody {
    fn schema() -> RefOr<Schema> {
        ObjectBuilder::new()
            .schema_type(Type::String)
            .format(Some(SchemaFormat::KnownFormat(KnownFormat::Binary)))
            .description(Some("The raw bytes of the chunk.".to_owned()))
            .into()
    }
}

impl ToSchema for ChunkBody {
    fn name() -> Cow<'static, str> {
        Cow::Borrowed("ChunkBody")
    }

    fn schemas(_schemas: &mut Vec<(String, RefOr<Schema>)>) {}
}

#[derive(Debug)]
#[non_exhaustive]
pub(crate) struct HttpDate;

impl PartialSchema for HttpDate {
    fn schema() -> RefOr<Schema> {
        patterned_string(
            "An HTTP-date in IMF-fixdate form.",
            "^[A-Z][a-z]{2}, [0-9]{2} [A-Z][a-z]{2} [0-9]{4} [0-9]{2}:[0-9]{2}:[0-9]{2} GMT$",
        )
    }
}

impl ToSchema for HttpDate {
    fn name() -> Cow<'static, str> {
        Cow::Borrowed("HttpDate")
    }

    fn schemas(_schemas: &mut Vec<(String, RefOr<Schema>)>) {}
}

#[derive(Debug)]
#[non_exhaustive]
pub(crate) struct EntityTag;

impl PartialSchema for EntityTag {
    fn schema() -> RefOr<Schema> {
        patterned_string("A quoted opaque validator.", "^\"[^\"]+\"$")
    }
}

impl ToSchema for EntityTag {
    fn name() -> Cow<'static, str> {
        Cow::Borrowed("EntityTag")
    }

    fn schemas(_schemas: &mut Vec<(String, RefOr<Schema>)>) {}
}

#[derive(Debug)]
#[non_exhaustive]
pub(crate) struct ContentRangeHeader;

impl PartialSchema for ContentRangeHeader {
    fn schema() -> RefOr<Schema> {
        patterned_string(
            "A served span and total size, or an unsatisfiable total.",
            "^bytes (?:[0-9]+-[0-9]+|\\*)/[0-9]+$",
        )
    }
}

impl ToSchema for ContentRangeHeader {
    fn name() -> Cow<'static, str> {
        Cow::Borrowed("ContentRangeHeader")
    }

    fn schemas(_schemas: &mut Vec<(String, RefOr<Schema>)>) {}
}

#[derive(Debug)]
#[non_exhaustive]
pub(crate) struct AllowMethods;

impl PartialSchema for AllowMethods {
    fn schema() -> RefOr<Schema> {
        patterned_string("The methods the path accepts.", "^[A-Z]+(?:, ?[A-Z]+)*$")
    }
}

impl ToSchema for AllowMethods {
    fn name() -> Cow<'static, str> {
        Cow::Borrowed("AllowMethods")
    }

    fn schemas(_schemas: &mut Vec<(String, RefOr<Schema>)>) {}
}

#[derive(Debug)]
#[non_exhaustive]
pub(crate) struct AcceptRangesHeader;

impl PartialSchema for AcceptRangesHeader {
    fn schema() -> RefOr<Schema> {
        patterned_string("Always `bytes`.", "^bytes$")
    }
}

impl ToSchema for AcceptRangesHeader {
    fn name() -> Cow<'static, str> {
        Cow::Borrowed("AcceptRangesHeader")
    }

    fn schemas(_schemas: &mut Vec<(String, RefOr<Schema>)>) {}
}

#[derive(Debug)]
#[non_exhaustive]
pub(crate) struct CacheControlHeader;

impl PartialSchema for CacheControlHeader {
    fn schema() -> RefOr<Schema> {
        patterned_string(
            "A private, bounded cache lifetime.",
            "^private, max-age=[0-9]+$",
        )
    }
}

impl ToSchema for CacheControlHeader {
    fn name() -> Cow<'static, str> {
        Cow::Borrowed("CacheControlHeader")
    }

    fn schemas(_schemas: &mut Vec<(String, RefOr<Schema>)>) {}
}

#[derive(Debug)]
#[non_exhaustive]
pub(crate) struct ContentDispositionHeader;

impl PartialSchema for ContentDispositionHeader {
    fn schema() -> RefOr<Schema> {
        patterned_string(
            "An attachment naming the stored file, with an RFC 5987 fallback when needed.",
            "^attachment; filename=\"[^\"]*\"(?:; filename\\*=UTF-8''[A-Za-z0-9%._~-]+)?$",
        )
    }
}

impl ToSchema for ContentDispositionHeader {
    fn name() -> Cow<'static, str> {
        Cow::Borrowed("ContentDispositionHeader")
    }

    fn schemas(_schemas: &mut Vec<(String, RefOr<Schema>)>) {}
}

#[derive(Debug)]
#[non_exhaustive]
#[cfg(feature = "api-docs")]
pub(crate) struct BearerChallenge;

#[cfg(feature = "api-docs")]
impl PartialSchema for BearerChallenge {
    fn schema() -> RefOr<Schema> {
        patterned_string("A bearer challenge.", "^Bearer$")
    }
}

#[cfg(feature = "api-docs")]
impl ToSchema for BearerChallenge {
    fn name() -> Cow<'static, str> {
        Cow::Borrowed("BearerChallenge")
    }

    fn schemas(_schemas: &mut Vec<(String, RefOr<Schema>)>) {}
}

#[cfg(feature = "api-docs")]
struct SecurityAddon;

#[cfg(feature = "api-docs")]
impl utoipa::Modify for SecurityAddon {
    fn modify(&self, openapi: &mut OpenApi) {
        if let Some(components) = openapi.components.as_mut() {
            components.add_security_scheme(
                "bearer_auth",
                SecurityScheme::Http(Http::new(HttpAuthScheme::Bearer)),
            );
        }
    }
}

#[cfg(feature = "api-docs")]
struct UnauthorizedChallengeAddon;

#[cfg(feature = "api-docs")]
impl utoipa::Modify for UnauthorizedChallengeAddon {
    fn modify(&self, openapi: &mut OpenApi) {
        let challenge = HeaderBuilder::new()
            .description(Some("Bearer challenge"))
            .schema(Some(<BearerChallenge as PartialSchema>::schema()))
            .build();
        for path_item in openapi.paths.paths.values_mut() {
            for operation in operations_mut(path_item) {
                if let Some(&mut RefOr::T(ref mut response)) =
                    operation.responses.responses.get_mut("401")
                {
                    response
                        .headers
                        .insert("WWW-Authenticate".to_owned(), RefOr::T(challenge.clone()));
                }
            }
        }
    }
}

#[cfg(feature = "api-docs")]
struct UriTooLongAddon;

#[cfg(feature = "api-docs")]
impl utoipa::Modify for UriTooLongAddon {
    fn modify(&self, openapi: &mut OpenApi) {
        let response = RefOr::T(
            ResponseBuilder::new()
                .description("The request URI exceeds the transport's 64 KiB limit")
                .build(),
        );
        for path_item in openapi.paths.paths.values_mut() {
            for operation in operations_mut(path_item) {
                operation
                    .responses
                    .responses
                    .entry("414".to_owned())
                    .or_insert_with(|| response.clone());
            }
        }
    }
}

#[derive(utoipa::OpenApi)]
#[openapi(
    info(
        title = "Mnemorium API",
        version = env!("CARGO_PKG_VERSION"),
        description = "HTTP API of the Mnemorium service"
    ),
    servers(
        (url = "http://0.0.0.0:4080/api/v1", description = "Local development server")
    ),
    tags(
        (name = "system", description = "System-level endpoints"),
        (name = "asset", description = "Asset bounded context"),
        (name = "identity", description = "Identity bounded context"),
        (name = "library", description = "Library bounded context"),
        (name = "user", description = "User bounded context")
    ),
    modifiers(&SecurityAddon)
)]
#[cfg(feature = "api-docs")]
struct ApiDoc;

#[must_use]
#[cfg(feature = "api-docs")]
pub(crate) fn openapi() -> OpenApi {
    let (_, mut openapi) = OpenApiRouter::with_openapi(ApiDoc::openapi())
        .routes(routes!(get_health))
        .routes(routes!(get_api_index))
        .nest("/asset", asset_router(None))
        .nest(
            "/identity",
            OpenApiRouter::new()
                .merge(identity_protected_router())
                .merge(identity_public_router()),
        )
        .nest("/library", library_router())
        .nest("/user", user_router())
        .split_for_parts();
    utoipa::Modify::modify(&UnauthorizedChallengeAddon, &mut openapi);
    utoipa::Modify::modify(&UriTooLongAddon, &mut openapi);
    openapi
}

#[cfg(feature = "api-docs")]
fn operations_mut(path_item: &mut PathItem) -> impl Iterator<Item = &mut Operation> {
    [
        path_item.get.as_mut(),
        path_item.put.as_mut(),
        path_item.post.as_mut(),
        path_item.delete.as_mut(),
        path_item.options.as_mut(),
        path_item.head.as_mut(),
        path_item.patch.as_mut(),
        path_item.trace.as_mut(),
        path_item.query.as_mut(),
    ]
    .into_iter()
    .flatten()
    .chain(path_item.additional_operations.values_mut())
}

fn patterned_string(description: &str, pattern: &str) -> RefOr<Schema> {
    ObjectBuilder::new()
        .schema_type(Type::String)
        .pattern(Some(pattern.to_owned()))
        .description(Some(description.to_owned()))
        .into()
}
