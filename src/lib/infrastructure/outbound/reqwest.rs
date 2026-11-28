//! Shared pieces of the HTTP metadata adapters.
//!
//! Both adapters classify every failure at this boundary: the raw `reqwest`
//! error, whose `Display` can carry the request address and therefore an `OMDb`
//! query key, is never propagated or logged. A failure is reported as a
//! value-less [`ExternalServiceError`] and logged once with its stable
//! classification.
//!
//! Artwork is untrusted content fetched from a provider-supplied address, so
//! the download is https-only, restricted to the provider's own image hosts,
//! bounded in size and time and accepted only when the bytes sniff as an image.
//! The video adapters never follow a redirect; the music adapter's archive
//! addresses are followed, but only to a host already on its own allow-list. A
//! failed download yields no artwork and one catalogued event; it never fails
//! the lookup.

mod musicbrainz;
mod omdb;
mod tmdb;

pub(crate) use self::musicbrainz::MusicBrainzMetadataProvider;
pub(crate) use self::omdb::OmdbVideoMetadataProvider;
pub(crate) use self::tmdb::TmdbVideoMetadataProvider;

use std::time::Duration;

use reqwest::redirect::Policy;
use reqwest::{Client, Response, StatusCode, Url};
use serde::de::DeserializeOwned;
use tracing::{error, warn};

use crate::domain::model::{Artwork, ProviderId};
use crate::domain::port::ExternalServiceError;

pub(crate) const ARTWORK_MAX_BYTES: usize = 5 * 1024 * 1024;

const ARTWORK_TIMEOUT: Duration = Duration::from_secs(10);

const ARTWORK_MAX_REDIRECTS: usize = 3;

pub(crate) const REQUEST_TIMEOUT: Duration = Duration::from_secs(10);

pub(crate) struct ArtworkClient {
    allowed_hosts: Vec<String>,
    client: Client,
    secure_only: bool,
}

impl ArtworkClient {
    pub(crate) fn accepts_host(&self, host: &str) -> bool {
        host_is_allowed(&self.allowed_hosts, host)
    }

    async fn download(&self, provider: ProviderId, mut response: Response) -> Option<Artwork> {
        if !response.status().is_success() {
            return Self::reject(provider, "status");
        }
        let mut bytes: Vec<u8> = Vec::new();
        loop {
            match response.chunk().await {
                Ok(Some(chunk)) => {
                    if bytes.len().saturating_add(chunk.len()) > ARTWORK_MAX_BYTES {
                        return Self::reject(provider, "size");
                    }
                    bytes.extend_from_slice(&chunk);
                }
                Ok(None) => break,
                Err(_) => return Self::reject(provider, "transport"),
            }
        }
        let Some(kind) = infer::get(&bytes) else {
            return Self::reject(provider, "content_type");
        };
        let media_type = kind.mime_type().to_owned();
        if !media_type.starts_with("image/") {
            return Self::reject(provider, "content_type");
        }
        Some(Artwork::new(bytes, media_type))
    }

    pub(crate) async fn fetch(&self, provider: ProviderId, address: &str) -> Option<Artwork> {
        let url = self.permitted_url(provider, address, false)?;
        let Ok(response) = self.client.get(url).send().await else {
            return Self::reject(provider, "transport");
        };
        self.download(provider, response).await
    }

    pub(crate) async fn fetch_redirected(
        &self,
        provider: ProviderId,
        address: &str,
    ) -> Option<Artwork> {
        let url = self.permitted_url(provider, address, true)?;
        // important: The hop grant belongs to the archive download alone, so the client that
        // follows it is built here and the shared `client` keeps refusing
        // redirects for every other adapter.
        let allowed = self.allowed_hosts.clone();
        let secure_only = self.secure_only;
        let client = Client::builder()
            .redirect(Policy::custom(move |attempt| {
                let target = attempt.url();
                let permitted = target.scheme() == "https" || !secure_only;
                let known = target
                    .host_str()
                    .is_some_and(|host| host_is_allowed(&allowed, host));
                if permitted && known && attempt.previous().len() < ARTWORK_MAX_REDIRECTS {
                    attempt.follow()
                } else {
                    attempt.stop()
                }
            }))
            .timeout(ARTWORK_TIMEOUT)
            .build()
            .unwrap_or_default();
        let Ok(response) = client.get(url).send().await else {
            return Self::reject(provider, "transport");
        };
        if !self.accepts_host(response.url().host_str().unwrap_or_default()) {
            return Self::reject(provider, "host");
        }
        self.download(provider, response).await
    }

    #[cfg(test)]
    pub(crate) fn for_test(host: &str) -> Self {
        let client = Client::builder()
            .redirect(Policy::none())
            .timeout(ARTWORK_TIMEOUT)
            .build()
            .unwrap_or_default();
        Self {
            allowed_hosts: vec![host.to_owned()],
            client,
            secure_only: false,
        }
    }

    pub(crate) fn new(hosts: &[&str]) -> Self {
        let client = Client::builder()
            .redirect(Policy::none())
            .timeout(ARTWORK_TIMEOUT)
            .build()
            .unwrap_or_default();
        Self {
            allowed_hosts: hosts.iter().map(|host| (*host).to_owned()).collect(),
            client,
            secure_only: true,
        }
    }

    fn permitted_url(&self, provider: ProviderId, address: &str, upgrade: bool) -> Option<Url> {
        let Ok(mut url) = Url::parse(address) else {
            return Self::reject(provider, "address");
        };
        if upgrade
            && self.secure_only
            && url.scheme() == "http"
            && url.host_str().is_some_and(|host| self.accepts_host(host))
            && url.set_scheme("https").is_err()
        {
            return Self::reject(provider, "scheme");
        }
        if self.secure_only && url.scheme() != "https" {
            return Self::reject(provider, "scheme");
        }
        if !self.accepts_host(url.host_str().unwrap_or_default()) {
            return Self::reject(provider, "host");
        }
        Some(url)
    }

    fn reject<T>(provider: ProviderId, reason: &str) -> Option<T> {
        warn!(
            target: "security",
            event = "metadata_artwork_failed",
            provider = %provider.as_str(),
            reason = %reason,
            "a provider artwork download failed"
        );
        None
    }
}

fn host_is_allowed(hosts: &[String], host: &str) -> bool {
    hosts.iter().any(|entry| {
        if host.eq_ignore_ascii_case(entry) {
            return true;
        }
        host.len()
            .checked_sub(entry.len())
            .filter(|start| *start > 0)
            .is_some_and(|start| {
                host.get(start..)
                    .is_some_and(|tail| tail.eq_ignore_ascii_case(entry))
                    && host
                        .get(..start)
                        .is_some_and(|prefix| prefix.ends_with('.'))
            })
    })
}

pub(crate) fn classify_status(status: StatusCode) -> Result<(), ExternalServiceError> {
    if status.is_success() {
        return Ok(());
    }
    let error = match status.as_u16() {
        400 | 422 => ExternalServiceError::InvalidRequest,
        401 => ExternalServiceError::Unauthorized,
        403 => ExternalServiceError::Forbidden,
        408 => ExternalServiceError::Timeout,
        429 => ExternalServiceError::RateLimited,
        500..=599 => ExternalServiceError::DependencyFailure,
        _ => ExternalServiceError::Unknown(anyhow::anyhow!("the provider answered unexpectedly")),
    };
    Err(error)
}

pub(crate) fn classify_transport_error(failure: &reqwest::Error) -> ExternalServiceError {
    if failure.is_timeout() {
        ExternalServiceError::Timeout
    } else if failure.is_connect() {
        ExternalServiceError::Unavailable
    } else if failure.is_request() {
        ExternalServiceError::CommunicationFailure
    } else if failure.is_decode() {
        ExternalServiceError::DeserializationFailure
    } else {
        ExternalServiceError::Unknown(anyhow::anyhow!("the provider request failed"))
    }
}

pub(crate) async fn read_payload<T: DeserializeOwned>(
    response: Response,
) -> Result<T, ExternalServiceError> {
    let bytes = response
        .bytes()
        .await
        .map_err(|failure| classify_transport_error(&failure))?;
    serde_json::from_slice(&bytes).map_err(|_| ExternalServiceError::DeserializationFailure)
}

pub(crate) fn request_url(base: &str, path: &str, pairs: &[(&str, &str)]) -> Option<Url> {
    let mut url = Url::parse(&format!("{base}{path}")).ok()?;
    {
        let mut serializer = url.query_pairs_mut();
        for (name, value) in pairs.iter().copied() {
            serializer.append_pair(name, value);
        }
    }
    Some(url)
}

pub(crate) fn log_provider_fault(operation: &str, classification: &str) {
    error!(
        target: "security",
        event = "port_fault",
        kind = %classification,
        operation = %operation,
        "an outbound dependency failed"
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;
    use std::error::Error;
    use wiremock::matchers::method;
    use wiremock::{Mock, MockServer, ResponseTemplate};

    const MOVIE: &str = include_str!("reqwest/fixtures/omdb/movie.json");

    const MALFORMED: &[u8] = include_bytes!("reqwest/fixtures/malformed.json");

    #[tokio::test]
    async fn read_payload_decodes_a_stubbed_response() -> Result<(), Box<dyn Error>> {
        // Arrange
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200).set_body_string(MOVIE))
            .mount(&server)
            .await;
        let response = reqwest::Client::new().get(server.uri()).send().await?;

        // Act
        let payload = read_payload::<serde_json::Value>(response).await?;

        // Assert
        assert_eq!(
            payload.get("Title").and_then(serde_json::Value::as_str),
            Some("Inception")
        );
        Ok(())
    }

    #[tokio::test]
    async fn read_payload_classifies_a_malformed_body() -> Result<(), Box<dyn Error>> {
        // Arrange: the stub serves a body that is not JSON.
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(MALFORMED.to_vec()))
            .mount(&server)
            .await;
        let response = reqwest::Client::new().get(server.uri()).send().await?;

        // Act
        let failure = read_payload::<serde_json::Value>(response)
            .await
            .err()
            .ok_or("a malformed body must be an error")?;

        // Assert
        assert_eq!(failure.classification(), "deserialization_failure");
        Ok(())
    }

    #[rstest]
    #[case::success(StatusCode::OK, None)]
    #[case::unauthorized(StatusCode::UNAUTHORIZED, Some("unauthorized"))]
    #[case::forbidden(StatusCode::FORBIDDEN, Some("forbidden"))]
    #[case::invalid(StatusCode::BAD_REQUEST, Some("invalid_request"))]
    #[case::timeout(StatusCode::REQUEST_TIMEOUT, Some("timeout"))]
    #[case::rate_limited(StatusCode::TOO_MANY_REQUESTS, Some("rate_limited"))]
    #[case::dependency(StatusCode::SERVICE_UNAVAILABLE, Some("dependency_failure"))]
    fn classify_status_maps_each_status(
        #[case] status: StatusCode,
        #[case] expected: Option<&str>,
    ) {
        // Act
        let classified = classify_status(status);

        // Assert
        assert_eq!(
            classified.err().map(|error| error.classification()),
            expected
        );
    }

    #[test]
    fn request_url_appends_the_query_pairs() -> Result<(), Box<dyn Error>> {
        // Act
        let url = request_url(
            "https://example.test/3",
            "/search/movie",
            &[("query", "Inception"), ("api_key", "sentinel")],
        )
        .ok_or("the address must parse")?;

        // Assert
        assert_eq!(url.path(), "/3/search/movie");
        let pairs: Vec<(String, String)> = url
            .query_pairs()
            .map(|(name, value)| (name.into_owned(), value.into_owned()))
            .collect();
        assert_eq!(
            pairs,
            vec![
                ("query".to_owned(), "Inception".to_owned()),
                ("api_key".to_owned(), "sentinel".to_owned()),
            ]
        );
        Ok(())
    }
}
