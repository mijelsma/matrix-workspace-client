use matrix_sdk::{Client, ClientBuildError, ruma::ServerName};
use thiserror::Error;
use url::{Host, Url};

/// Credential-free information proven while resolving a Matrix homeserver.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HomeserverProbeResult {
    resolved_homeserver: String,
    supported_versions: Vec<String>,
}

impl HomeserverProbeResult {
    pub fn resolved_homeserver(&self) -> &str {
        &self.resolved_homeserver
    }

    pub fn supported_versions(&self) -> &[String] {
        &self.supported_versions
    }
}

/// A safe, user-facing category for homeserver discovery failures.
///
/// The SDK error is deliberately not retained because request errors may contain
/// the supplied URL. This boundary must never echo accidental URL credentials.
#[derive(Clone, Copy, Debug, Eq, Error, PartialEq)]
pub enum HomeserverProbeError {
    #[error("enter a valid Matrix server name or HTTPS homeserver URL")]
    InvalidInput,
    #[error("the Matrix homeserver could not be discovered")]
    DiscoveryFailed,
    #[error("the Matrix homeserver could not be reached")]
    ConnectionFailed,
    #[error("the server did not return valid Matrix protocol versions")]
    UnsupportedServer,
}

/// Resolves and validates a Matrix homeserver without authenticating a user.
pub async fn probe_homeserver(input: &str) -> Result<HomeserverProbeResult, HomeserverProbeError> {
    let server = validate_input(input)?;
    let client = Client::builder()
        .server_name_or_homeserver_url(server)
        .build()
        .await
        .map_err(classify_build_error)?;
    let supported = client
        .supported_versions()
        .await
        .map_err(|_| HomeserverProbeError::UnsupportedServer)?;

    Ok(HomeserverProbeResult {
        resolved_homeserver: client.homeserver().to_string(),
        supported_versions: supported
            .versions
            .iter()
            .map(|version| version.as_str().unwrap_or("v1.0").to_owned())
            .collect(),
    })
}

fn validate_input(input: &str) -> Result<&str, HomeserverProbeError> {
    let input = input.trim();
    if input.is_empty() || input.chars().any(char::is_control) {
        return Err(HomeserverProbeError::InvalidInput);
    }

    if let Ok(url) = Url::parse(input) {
        validate_url(&url)?;
    } else {
        ServerName::parse(input).map_err(|_| HomeserverProbeError::InvalidInput)?;
    }

    Ok(input)
}

fn validate_url(url: &Url) -> Result<(), HomeserverProbeError> {
    if !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
        || !matches!(url.path(), "" | "/")
    {
        return Err(HomeserverProbeError::InvalidInput);
    }

    match url.scheme() {
        "https" => Ok(()),
        "http" if is_loopback(url.host()) => Ok(()),
        _ => Err(HomeserverProbeError::InvalidInput),
    }
}

fn is_loopback(host: Option<Host<&str>>) -> bool {
    match host {
        Some(Host::Domain(domain)) => domain.eq_ignore_ascii_case("localhost"),
        Some(Host::Ipv4(address)) => address.is_loopback(),
        Some(Host::Ipv6(address)) => address.is_loopback(),
        None => false,
    }
}

fn classify_build_error(error: ClientBuildError) -> HomeserverProbeError {
    match error {
        ClientBuildError::MissingHomeserver
        | ClientBuildError::InvalidServerName
        | ClientBuildError::WellKnownLookupDisabled
        | ClientBuildError::Url(_) => HomeserverProbeError::InvalidInput,
        ClientBuildError::AutoDiscovery(_) => HomeserverProbeError::DiscoveryFailed,
        ClientBuildError::Http(_) => HomeserverProbeError::ConnectionFailed,
        _ => HomeserverProbeError::UnsupportedServer,
    }
}

#[cfg(all(test, not(target_family = "wasm")))]
mod tests {
    use std::net::TcpListener;

    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{method, path},
    };

    use super::*;

    #[tokio::test]
    async fn probes_a_direct_homeserver_url() {
        let homeserver = matrix_homeserver().await;

        let result = probe_homeserver(&homeserver.uri())
            .await
            .expect("mock homeserver should be valid");

        assert_eq!(
            result.resolved_homeserver().trim_end_matches('/'),
            homeserver.uri()
        );
        assert_eq!(result.supported_versions(), ["v1.1", "v1.11"]);
    }

    #[tokio::test]
    async fn follows_well_known_delegation() {
        let server_name = MockServer::start().await;
        let homeserver = matrix_homeserver().await;
        Mock::given(method("GET"))
            .and(path("/.well-known/matrix/client"))
            .respond_with(ResponseTemplate::new(200).set_body_raw(
                format!(
                    r#"{{"m.homeserver":{{"base_url":"{}"}}}}"#,
                    homeserver.uri()
                ),
                "application/json",
            ))
            .mount(&server_name)
            .await;

        let result = probe_homeserver(&server_name.uri())
            .await
            .expect("well-known delegation should resolve");

        assert_eq!(
            result.resolved_homeserver().trim_end_matches('/'),
            homeserver.uri()
        );
    }

    #[tokio::test]
    async fn rejects_malformed_and_secret_bearing_input() {
        for input in [
            "not a server name!",
            "https://user:password@example.com",
            "https://example.com/path",
            "http://example.com",
        ] {
            assert_eq!(
                probe_homeserver(input).await,
                Err(HomeserverProbeError::InvalidInput)
            );
        }
    }

    #[tokio::test]
    async fn classifies_an_unreachable_server_without_echoing_its_url() {
        let listener = TcpListener::bind("127.0.0.1:0").expect("bind unused test port");
        let address = listener.local_addr().expect("read test port");
        drop(listener);

        let error = probe_homeserver(&format!("http://{address}"))
            .await
            .expect_err("closed local port should be unreachable");

        assert_eq!(error, HomeserverProbeError::ConnectionFailed);
        assert_eq!(
            error.to_string(),
            "the Matrix homeserver could not be reached"
        );
    }

    async fn matrix_homeserver() -> MockServer {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/_matrix/client/versions"))
            .respond_with(ResponseTemplate::new(200).set_body_raw(
                r#"{"versions":["v1.1","v1.11"],"unstable_features":{}}"#,
                "application/json",
            ))
            .mount(&server)
            .await;
        server
    }
}
