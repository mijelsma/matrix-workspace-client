use std::{cell::RefCell, rc::Rc};

use matrix_sdk::{Client, ClientBuildError, Error};
use matrix_workspace_core::{
    AuthenticatedAccount, PasswordAuthenticator, PasswordSignInError, PasswordSignInFuture,
    PasswordSignInRequest,
};

use crate::{PersistentClientError, homeserver_input::validate_homeserver_input};

/// Authenticates with Matrix and retains the logged-in SDK client for later use.
///
/// Session persistence is intentionally owned by a later focused adapter. This
/// object keeps the live client in memory so authentication is not reduced to a
/// throwaway protocol call.
#[derive(Clone, Default)]
pub struct MatrixPasswordAuthenticator {
    authenticated_client: Rc<RefCell<Option<Client>>>,
}

impl PasswordAuthenticator for MatrixPasswordAuthenticator {
    fn authenticate(&self, request: PasswordSignInRequest) -> PasswordSignInFuture {
        let authenticated_client = self.authenticated_client.clone();
        Box::pin(async move {
            let (homeserver, username, password) = request.into_parts();
            validate_homeserver_input(&homeserver)
                .map_err(|_| PasswordSignInError::UnsupportedServer)?;
            let client = Client::builder()
                .server_name_or_homeserver_url(&homeserver)
                .build()
                .await
                .map_err(map_build_error)?;
            let response = client
                .matrix_auth()
                .login_username(username, &password)
                .initial_device_display_name("Matrix Workspace Client")
                .send()
                .await
                .map_err(map_login_error)?;
            let account = AuthenticatedAccount::new(response.user_id.to_string());
            authenticated_client.replace(Some(client));
            Ok(account)
        })
    }
}

fn map_build_error(error: ClientBuildError) -> PasswordSignInError {
    match PersistentClientError::from(error) {
        PersistentClientError::ConnectionFailed => PasswordSignInError::ConnectionFailed,
        PersistentClientError::InvalidInput
        | PersistentClientError::DiscoveryFailed
        | PersistentClientError::UnsupportedConfiguration => PasswordSignInError::UnsupportedServer,
        PersistentClientError::StoreUnavailable => PasswordSignInError::Unexpected,
    }
}

fn map_login_error(error: Error) -> PasswordSignInError {
    if error
        .as_client_api_error()
        .is_some_and(|error| error.status_code.as_u16() == 403)
    {
        return PasswordSignInError::InvalidCredentials;
    }

    match error {
        Error::Http(_) | Error::Io(_) | Error::Timeout => PasswordSignInError::ConnectionFailed,
        _ => PasswordSignInError::Unexpected,
    }
}

#[cfg(all(test, not(target_family = "wasm")))]
mod tests {
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{method, path},
    };

    use super::*;

    #[tokio::test]
    async fn authenticates_and_retains_the_sdk_client() {
        let server = matrix_homeserver().await;
        Mock::given(method("POST"))
            .and(path("/_matrix/client/v3/login"))
            .respond_with(ResponseTemplate::new(200).set_body_raw(
                r#"{"user_id":"@alice:example.org","access_token":"synthetic-access-token","home_server":"example.org","device_id":"TESTDEVICE"}"#,
                "application/json",
            ))
            .expect(1)
            .mount(&server)
            .await;
        let authenticator = MatrixPasswordAuthenticator::default();
        let request =
            PasswordSignInRequest::new(server.uri(), "alice".into(), "synthetic-password".into())
                .expect("test request should be complete");

        let account = authenticator
            .authenticate(request)
            .await
            .expect("mock login should succeed");

        assert_eq!(account.user_id(), "@alice:example.org");
        assert!(authenticator.authenticated_client.borrow().is_some());
    }

    #[tokio::test]
    async fn maps_forbidden_without_exposing_the_server_message() {
        let server = matrix_homeserver().await;
        Mock::given(method("POST"))
            .and(path("/_matrix/client/v3/login"))
            .respond_with(ResponseTemplate::new(403).set_body_raw(
                r#"{"errcode":"M_FORBIDDEN","error":"server-specific detail"}"#,
                "application/json",
            ))
            .expect(1)
            .mount(&server)
            .await;
        let authenticator = MatrixPasswordAuthenticator::default();
        let request =
            PasswordSignInRequest::new(server.uri(), "alice".into(), "synthetic-password".into())
                .expect("test request should be complete");

        assert_eq!(
            authenticator.authenticate(request).await,
            Err(PasswordSignInError::InvalidCredentials),
        );
        assert!(authenticator.authenticated_client.borrow().is_none());
    }

    async fn matrix_homeserver() -> MockServer {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/_matrix/client/versions"))
            .respond_with(ResponseTemplate::new(200).set_body_raw(
                r#"{"versions":["v1.11"],"unstable_features":{}}"#,
                "application/json",
            ))
            .mount(&server)
            .await;
        server
    }
}
