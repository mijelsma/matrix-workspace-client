#[cfg(not(target_family = "wasm"))]
use std::path::Path;

use matrix_sdk::Client;
#[cfg(not(target_family = "wasm"))]
use matrix_sdk::{Error, authentication::matrix::MatrixSession, store::RoomLoadSettings};

use crate::{PersistentClientError, homeserver_input::validate_homeserver_input};

/// Matrix SDK client backed by the target's encrypted persistent stores.
///
/// The wrapper keeps SDK types inside the infrastructure crate. Authentication,
/// sync, and translated application updates will be added as focused adapter
/// operations instead of exposing the raw client to presentation code.
pub struct PersistentMatrixClient {
    client: Client,
}

impl PersistentMatrixClient {
    pub fn resolved_homeserver(&self) -> String {
        self.client.homeserver().to_string()
    }

    #[cfg(not(target_family = "wasm"))]
    pub(crate) async fn restore_session(&self, session: MatrixSession) -> Result<(), Error> {
        self.client
            .matrix_auth()
            .restore_session(session, RoomLoadSettings::default())
            .await
    }

    #[cfg(not(target_family = "wasm"))]
    pub(crate) fn into_client(self) -> Client {
        self.client
    }
}

/// Opens the native SDK state, event-cache, media, and crypto stores in SQLite.
#[cfg(not(target_family = "wasm"))]
pub async fn open_persistent_client(
    homeserver: &str,
    store_path: impl AsRef<Path>,
    store_passphrase: Option<&str>,
) -> Result<PersistentMatrixClient, PersistentClientError> {
    let homeserver =
        validate_homeserver_input(homeserver).map_err(|_| PersistentClientError::InvalidInput)?;
    if store_path.as_ref().as_os_str().is_empty() {
        return Err(PersistentClientError::StoreUnavailable);
    }

    let client = Client::builder()
        .server_name_or_homeserver_url(homeserver)
        .sqlite_store(store_path, store_passphrase)
        .build()
        .await?;

    Ok(PersistentMatrixClient { client })
}

/// Opens the browser SDK state, event-cache, media, and crypto stores in IndexedDB.
#[cfg(target_family = "wasm")]
pub async fn open_persistent_client(
    homeserver: &str,
    store_name: &str,
    store_passphrase: Option<&str>,
) -> Result<PersistentMatrixClient, PersistentClientError> {
    let homeserver =
        validate_homeserver_input(homeserver).map_err(|_| PersistentClientError::InvalidInput)?;
    if store_name.trim().is_empty() || store_name.chars().any(char::is_control) {
        return Err(PersistentClientError::StoreUnavailable);
    }

    let client = Client::builder()
        .server_name_or_homeserver_url(homeserver)
        .indexeddb_store(store_name, store_passphrase)
        .build()
        .await?;

    Ok(PersistentMatrixClient { client })
}

#[cfg(all(test, not(target_family = "wasm")))]
mod tests {
    use tempfile::tempdir;
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{method, path},
    };

    use super::*;

    #[tokio::test]
    async fn opens_and_reopens_the_same_encrypted_sqlite_stores() {
        let directory = tempdir().expect("create isolated SDK store directory");
        let store_path = directory.path().join("matrix-sdk");
        let homeserver = matrix_homeserver().await;

        let first =
            open_persistent_client(&homeserver.uri(), &store_path, Some("test-only-store-key"))
                .await
                .expect("open encrypted SDK stores");
        assert_eq!(
            first.resolved_homeserver().trim_end_matches('/'),
            homeserver.uri()
        );
        drop(first);

        let reopened =
            open_persistent_client(&homeserver.uri(), &store_path, Some("test-only-store-key"))
                .await
                .expect("reopen encrypted SDK stores");
        assert_eq!(
            reopened.resolved_homeserver().trim_end_matches('/'),
            homeserver.uri()
        );
        drop(reopened);

        assert_eq!(
            open_persistent_client(
                &homeserver.uri(),
                &store_path,
                Some("different-test-store-key"),
            )
            .await
            .err(),
            Some(PersistentClientError::StoreUnavailable),
            "a different key must not open the encrypted SDK stores",
        );
        assert!(
            store_path
                .read_dir()
                .expect("read SDK store directory")
                .next()
                .is_some(),
            "the SDK should create persistent store files",
        );
    }

    #[tokio::test]
    async fn rejects_an_empty_store_path_without_touching_the_filesystem() {
        assert_eq!(
            open_persistent_client("https://example.com", "", None)
                .await
                .err(),
            Some(PersistentClientError::StoreUnavailable),
        );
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
