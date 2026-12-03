#[cfg(target_family = "wasm")]
mod browser_sso;
#[cfg(not(target_family = "wasm"))]
mod native_sso;
mod sso_callback;

#[cfg(target_family = "wasm")]
use std::rc::Rc as Shared;
#[cfg(not(target_family = "wasm"))]
use std::sync::Arc as Shared;
use std::sync::Mutex;

use matrix_sdk::{Client, ClientBuildError, Error};
use matrix_workspace_core::{
    AuthenticatedAccount, JoinedRoomsError, JoinedRoomsFuture, LocalMatrixData,
    LocalMatrixDataError, LocalMatrixDataStatus, LocalMatrixDataStatusFuture, OutgoingText,
    PasswordAuthenticator, PasswordSignInError, PasswordSignInFuture, PasswordSignInRequest,
    RemoteSignOutStatus, RemoveLocalMatrixDataFuture, RoomAccess, RoomHistoryError,
    RoomHistoryFuture, RoomSyncError, RoomSyncFuture, SendTextError, SendTextFuture,
    SessionRestoreError, SessionRestoreFuture, SessionRestorer, SessionSignOut, SignOutError,
    SignOutFuture, SignOutOutcome,
};

#[cfg(target_family = "wasm")]
use crate::{BrowserSessionPersistence, BrowserSessionPersistenceError};
#[cfg(not(target_family = "wasm"))]
use crate::{NativeSessionPersistence, NativeSessionPersistenceError};
use crate::{
    PersistentClientError,
    homeserver_input::validate_homeserver_input,
    joined_rooms::load_joined_rooms,
    open_persistent_client,
    room_history::load_recent_messages,
    room_sync::sync_room_updates,
    sdk_operation::run_sdk_operation,
    send_text::send_text,
    session_refresh::{SessionRefresh, session_was_rejected},
};

/// Owns the active Matrix SDK client across authentication and restoration.
///
/// Authentication completes after the session is attached to its encrypted
/// SDK store and the platform credential store.
#[derive(Clone)]
pub struct MatrixAccountSession {
    authenticated_client: Shared<Mutex<Option<Client>>>,
    #[cfg(target_family = "wasm")]
    browser_persistence: Option<BrowserSessionPersistence>,
    #[cfg(not(target_family = "wasm"))]
    native_persistence: Option<NativeSessionPersistence>,
}

impl Default for MatrixAccountSession {
    fn default() -> Self {
        Self {
            authenticated_client: Shared::default(),
            #[cfg(target_family = "wasm")]
            browser_persistence: BrowserSessionPersistence::system().ok(),
            #[cfg(not(target_family = "wasm"))]
            native_persistence: NativeSessionPersistence::system(),
        }
    }
}

impl PasswordAuthenticator for MatrixAccountSession {
    fn authenticate(&self, request: PasswordSignInRequest) -> PasswordSignInFuture {
        let account_session = self.clone();
        let operation = async move {
            let (homeserver, username, password) = request.into_parts();
            let transient_client = build_sign_in_client(&homeserver).await?;
            transient_client
                .matrix_auth()
                .login_username(username, &password)
                .initial_device_display_name("Matrix Workspace Client")
                .request_refresh_token()
                .send()
                .await
                .map_err(map_login_error)?;

            account_session.activate_session(transient_client).await
        };
        run_sdk_operation(operation, PasswordSignInError::Unexpected)
    }
}

async fn build_sign_in_client(homeserver: &str) -> Result<Client, PasswordSignInError> {
    let homeserver = validate_homeserver_input(homeserver)
        .map_err(|_| PasswordSignInError::UnsupportedServer)?;
    Client::builder()
        .server_name_or_homeserver_url(homeserver)
        .build()
        .await
        .map_err(map_build_error)
}

impl MatrixAccountSession {
    async fn activate_session(
        &self,
        transient_client: Client,
    ) -> Result<AuthenticatedAccount, PasswordSignInError> {
        let session = transient_client
            .matrix_auth()
            .session()
            .ok_or(PasswordSignInError::Unexpected)?;
        let homeserver = transient_client.homeserver().to_string();

        #[cfg(target_family = "wasm")]
        let (persistence, mut record, persistent_client) = {
            let persistence = self
                .browser_persistence
                .as_ref()
                .ok_or(PasswordSignInError::Unexpected)?;
            let existing = persistence
                .load_credentials()
                .map_err(map_browser_persistence_sign_in_error)?;
            let record = persistence
                .record_for(homeserver, session, existing)
                .map_err(map_browser_persistence_sign_in_error)?;
            let client = open_persistent_client(
                record.homeserver(),
                record.store_id(),
                Some(record.store_passphrase()),
            )
            .await
            .map_err(map_persistent_sign_in_error)?;
            (persistence, record, client)
        };

        #[cfg(not(target_family = "wasm"))]
        let (persistence, mut record, persistent_client) = {
            let persistence = self
                .native_persistence
                .as_ref()
                .ok_or(PasswordSignInError::Unexpected)?;
            let existing = persistence
                .load()
                .await
                .map_err(map_persistence_sign_in_error)?;
            let record = persistence
                .record_for(homeserver, session, existing)
                .await
                .map_err(map_persistence_sign_in_error)?;
            let store_path = persistence
                .store_path(&record)
                .map_err(map_persistence_sign_in_error)?;
            let client = open_persistent_client(
                record.homeserver(),
                store_path,
                Some(record.store_passphrase()),
            )
            .await
            .map_err(map_persistent_sign_in_error)?;
            (persistence, record, client)
        };

        let client = persistent_client
            .restore_session(record.session().clone())
            .await
            .map_err(map_login_error)?;
        let account = authenticated_account(&client).ok_or(PasswordSignInError::Unexpected)?;
        record.replace_session(
            client
                .matrix_auth()
                .session()
                .ok_or(PasswordSignInError::Unexpected)?,
        );
        #[cfg(target_family = "wasm")]
        persistence
            .save(&record)
            .map_err(map_browser_persistence_sign_in_error)?;
        #[cfg(not(target_family = "wasm"))]
        persistence
            .save(&record)
            .await
            .map_err(map_persistence_sign_in_error)?;
        SessionRefresh::install(&client, persistence, &record)
            .map_err(|_| PasswordSignInError::Unexpected)?;

        *self.authenticated_client.lock().expect("active client") = Some(client);
        Ok(account)
    }
}

impl SessionRestorer for MatrixAccountSession {
    fn restore(&self) -> SessionRestoreFuture {
        let authenticated_client = self.authenticated_client.clone();
        #[cfg(target_family = "wasm")]
        let account_session = self.clone();
        #[cfg(target_family = "wasm")]
        let browser_persistence = self.browser_persistence.clone();
        #[cfg(not(target_family = "wasm"))]
        let native_persistence = self.native_persistence.clone();
        let operation = async move {
            #[cfg(target_family = "wasm")]
            let (persistence, record, persistent_client) = {
                if let Some(account) = account_session
                    .resume_browser_sso()
                    .await
                    .map_err(SessionRestoreError::BrowserSignInFailed)?
                {
                    return Ok(Some(account));
                }
                let persistence =
                    browser_persistence.ok_or(SessionRestoreError::CredentialStoreUnavailable)?;
                let Some(record) = persistence
                    .load_credentials()
                    .map_err(map_browser_restore_error)?
                else {
                    return Ok(None);
                };
                let persistent_client = open_persistent_client(
                    record.homeserver(),
                    record.store_id(),
                    Some(record.store_passphrase()),
                )
                .await
                .map_err(|_| SessionRestoreError::MatrixStoreUnavailable)?;
                (persistence, record, persistent_client)
            };

            #[cfg(not(target_family = "wasm"))]
            let (persistence, record, persistent_client) = {
                let persistence =
                    native_persistence.ok_or(SessionRestoreError::CredentialStoreUnavailable)?;
                let Some(record) = persistence.load().await.map_err(map_restore_error)? else {
                    return Ok(None);
                };
                let store_path = persistence.store_path(&record).map_err(map_restore_error)?;
                let persistent_client = open_persistent_client(
                    record.homeserver(),
                    store_path,
                    Some(record.store_passphrase()),
                )
                .await
                .map_err(|_| SessionRestoreError::MatrixStoreUnavailable)?;
                (persistence, record, persistent_client)
            };

            let refresh =
                SessionRefresh::install(persistent_client.client(), &persistence, &record)
                    .map_err(|_| SessionRestoreError::RestoreFailed)?;
            let client = persistent_client
                .restore_session(record.session().clone())
                .await
                .map_err(|_| SessionRestoreError::RestoreFailed)?;
            validate_restored_account(&client, record.session().meta.user_id.as_str()).await?;
            if !refresh.is_persisted(&client) {
                return Err(SessionRestoreError::CredentialStoreUnavailable);
            }
            let account =
                authenticated_account(&client).ok_or(SessionRestoreError::RestoreFailed)?;
            *authenticated_client.lock().expect("active client") = Some(client);
            Ok(Some(account))
        };
        run_sdk_operation(operation, SessionRestoreError::RestoreFailed)
    }
}

impl RoomAccess for MatrixAccountSession {
    fn load_joined_rooms(&self, account: AuthenticatedAccount) -> JoinedRoomsFuture {
        let authenticated_client = self.authenticated_client.clone();
        let operation = async move {
            let client = active_client(&authenticated_client, &account)
                .ok_or(JoinedRoomsError::SessionChanged)?;
            load_joined_rooms(client).await
        };
        run_sdk_operation(operation, JoinedRoomsError::Unavailable)
    }

    fn load_recent_messages(
        &self,
        account: AuthenticatedAccount,
        room_id: String,
    ) -> RoomHistoryFuture {
        let authenticated_client = self.authenticated_client.clone();
        let operation = async move {
            let client = active_client(&authenticated_client, &account)
                .ok_or(RoomHistoryError::RoomUnavailable)?;
            load_recent_messages(client, room_id).await
        };
        run_sdk_operation(operation, RoomHistoryError::RequestFailed)
    }

    fn send_text(&self, account: AuthenticatedAccount, request: OutgoingText) -> SendTextFuture {
        let authenticated_client = self.authenticated_client.clone();
        let operation = async move {
            let client = active_client(&authenticated_client, &account)
                .ok_or(SendTextError::RoomUnavailable)?;
            send_text(client, &account, request).await
        };
        run_sdk_operation(operation, SendTextError::RequestFailed)
    }

    fn sync_room_updates(&self, account: AuthenticatedAccount) -> RoomSyncFuture {
        let authenticated_client = self.authenticated_client.clone();
        let operation = async move {
            let client = active_client(&authenticated_client, &account)
                .ok_or(RoomSyncError::SessionChanged)?;
            sync_room_updates(client).await
        };
        run_sdk_operation(operation, RoomSyncError::Unavailable)
    }
}

impl SessionSignOut for MatrixAccountSession {
    fn sign_out(&self) -> SignOutFuture {
        let authenticated_client = self.authenticated_client.clone();
        let client = self
            .authenticated_client
            .lock()
            .expect("active client")
            .clone();
        #[cfg(target_family = "wasm")]
        let browser_persistence = self.browser_persistence.clone();
        #[cfg(not(target_family = "wasm"))]
        let native_persistence = self.native_persistence.clone();
        let operation = async move {
            let client = client.ok_or(SignOutError::NoActiveSession)?;

            #[cfg(not(target_family = "wasm"))]
            {
                let persistence = native_persistence
                    .as_ref()
                    .ok_or(SignOutError::LocalDataRetentionFailed)?;
                let record = persistence
                    .load()
                    .await
                    .map_err(|_| SignOutError::LocalDataRetentionFailed)?
                    .ok_or(SignOutError::LocalDataRetentionFailed)?;
                if client.user_id() != Some(&record.session().meta.user_id)
                    || client.homeserver().as_str() != record.homeserver()
                {
                    return Err(SignOutError::LocalDataRetentionFailed);
                }
                persistence
                    .retain_store(&record)
                    .await
                    .map_err(|_| SignOutError::LocalDataRetentionFailed)?;
            }

            #[cfg(target_family = "wasm")]
            {
                let persistence = browser_persistence
                    .as_ref()
                    .ok_or(SignOutError::LocalDataRetentionFailed)?;
                let record = persistence
                    .load_credentials()
                    .map_err(|_| SignOutError::LocalDataRetentionFailed)?
                    .ok_or(SignOutError::LocalDataRetentionFailed)?;
                if client.user_id() != Some(record.session().meta.user_id.as_ref())
                    || client.homeserver().as_str() != record.homeserver()
                {
                    return Err(SignOutError::LocalDataRetentionFailed);
                }
                persistence
                    .retain_store(&record)
                    .map_err(|_| SignOutError::LocalDataRetentionFailed)?;
            }

            let remote_status = if client.logout().await.is_ok() {
                RemoteSignOutStatus::Confirmed
            } else {
                RemoteSignOutStatus::NotConfirmed
            };

            #[cfg(target_family = "wasm")]
            browser_persistence
                .ok_or(SignOutError::LocalCredentialRemovalFailed)?
                .remove_credentials()
                .map_err(|_| SignOutError::LocalCredentialRemovalFailed)?;
            #[cfg(not(target_family = "wasm"))]
            native_persistence
                .ok_or(SignOutError::LocalCredentialRemovalFailed)?
                .remove_credentials()
                .await
                .map_err(|_| SignOutError::LocalCredentialRemovalFailed)?;

            *authenticated_client.lock().expect("active client") = None;
            Ok(SignOutOutcome::new(remote_status))
        };
        run_sdk_operation(operation, SignOutError::LocalCredentialRemovalFailed)
    }
}

impl LocalMatrixData for MatrixAccountSession {
    fn status(&self) -> LocalMatrixDataStatusFuture {
        #[cfg(target_family = "wasm")]
        let browser_persistence = self.browser_persistence.clone();
        #[cfg(not(target_family = "wasm"))]
        let native_persistence = self.native_persistence.clone();
        Box::pin(async move {
            #[cfg(target_family = "wasm")]
            {
                browser_persistence
                    .ok_or(LocalMatrixDataError::StorageUnavailable)?
                    .local_store_status()
                    .map(|available| {
                        if available {
                            LocalMatrixDataStatus::Available
                        } else {
                            LocalMatrixDataStatus::Absent
                        }
                    })
                    .map_err(map_browser_local_data_error)
            }

            #[cfg(not(target_family = "wasm"))]
            {
                let persistence =
                    native_persistence.ok_or(LocalMatrixDataError::StorageUnavailable)?;
                persistence
                    .local_store_status()
                    .await
                    .map(|available| {
                        if available {
                            LocalMatrixDataStatus::Available
                        } else {
                            LocalMatrixDataStatus::Absent
                        }
                    })
                    .map_err(map_local_data_error)
            }
        })
    }

    fn remove(&self) -> RemoveLocalMatrixDataFuture {
        let has_active_client = self
            .authenticated_client
            .lock()
            .expect("active client")
            .is_some();
        #[cfg(target_family = "wasm")]
        let browser_persistence = self.browser_persistence.clone();
        #[cfg(not(target_family = "wasm"))]
        let native_persistence = self.native_persistence.clone();
        Box::pin(async move {
            if has_active_client {
                return Err(LocalMatrixDataError::ActiveSession);
            }

            #[cfg(target_family = "wasm")]
            {
                browser_persistence
                    .ok_or(LocalMatrixDataError::StorageUnavailable)?
                    .remove_local_store()
                    .await
                    .map_err(map_browser_local_data_error)
            }

            #[cfg(not(target_family = "wasm"))]
            {
                native_persistence
                    .ok_or(LocalMatrixDataError::StorageUnavailable)?
                    .remove_local_store()
                    .await
                    .map_err(map_local_data_error)
            }
        })
    }
}

#[cfg(not(target_family = "wasm"))]
impl MatrixAccountSession {
    #[cfg(test)]
    pub(crate) fn with_native_persistence(native_persistence: NativeSessionPersistence) -> Self {
        Self {
            authenticated_client: Shared::default(),
            native_persistence: Some(native_persistence),
        }
    }
}

fn authenticated_account(client: &Client) -> Option<AuthenticatedAccount> {
    Some(AuthenticatedAccount::new(client.user_id()?.to_string()))
}

fn active_client(client: &Mutex<Option<Client>>, account: &AuthenticatedAccount) -> Option<Client> {
    client
        .lock()
        .expect("active client")
        .as_ref()
        .filter(|client| {
            client
                .user_id()
                .is_some_and(|id| id.as_str() == account.user_id())
        })
        .cloned()
}

async fn validate_restored_account(
    client: &Client,
    expected_user_id: &str,
) -> Result<(), SessionRestoreError> {
    match client.whoami().await {
        Ok(response) if response.user_id.as_str() == expected_user_id => Ok(()),
        Ok(_) => Err(SessionRestoreError::RestoreFailed),
        Err(error) if session_was_rejected(&error) => Err(SessionRestoreError::RestoreFailed),
        // A transport failure leaves the locally restored session intact. Sync
        // owns reconnecting and will later surface a rejected access token.
        Err(_) => Ok(()),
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

fn map_persistent_sign_in_error(error: PersistentClientError) -> PasswordSignInError {
    match error {
        PersistentClientError::InvalidInput
        | PersistentClientError::DiscoveryFailed
        | PersistentClientError::UnsupportedConfiguration => PasswordSignInError::UnsupportedServer,
        PersistentClientError::ConnectionFailed => PasswordSignInError::ConnectionFailed,
        PersistentClientError::StoreUnavailable => PasswordSignInError::Unexpected,
    }
}

#[cfg(target_family = "wasm")]
fn map_browser_persistence_sign_in_error(_: BrowserSessionPersistenceError) -> PasswordSignInError {
    PasswordSignInError::Unexpected
}

#[cfg(not(target_family = "wasm"))]
fn map_persistence_sign_in_error(_: NativeSessionPersistenceError) -> PasswordSignInError {
    PasswordSignInError::Unexpected
}

#[cfg(not(target_family = "wasm"))]
fn map_restore_error(error: NativeSessionPersistenceError) -> SessionRestoreError {
    match error {
        NativeSessionPersistenceError::Unavailable => {
            SessionRestoreError::CredentialStoreUnavailable
        }
        NativeSessionPersistenceError::Corrupt => SessionRestoreError::CorruptSession,
    }
}

#[cfg(not(target_family = "wasm"))]
fn map_local_data_error(error: NativeSessionPersistenceError) -> LocalMatrixDataError {
    match error {
        NativeSessionPersistenceError::Unavailable => LocalMatrixDataError::StorageUnavailable,
        NativeSessionPersistenceError::Corrupt => LocalMatrixDataError::CorruptRecord,
    }
}

#[cfg(target_family = "wasm")]
fn map_browser_restore_error(error: BrowserSessionPersistenceError) -> SessionRestoreError {
    match error {
        BrowserSessionPersistenceError::Unavailable => {
            SessionRestoreError::CredentialStoreUnavailable
        }
        BrowserSessionPersistenceError::Corrupt => SessionRestoreError::CorruptSession,
    }
}

#[cfg(target_family = "wasm")]
fn map_browser_local_data_error(error: BrowserSessionPersistenceError) -> LocalMatrixDataError {
    match error {
        BrowserSessionPersistenceError::Unavailable => LocalMatrixDataError::StorageUnavailable,
        BrowserSessionPersistenceError::Corrupt => LocalMatrixDataError::CorruptRecord,
    }
}

#[cfg(all(test, not(target_family = "wasm")))]
mod tests {
    use std::sync::{Arc, Mutex};

    #[cfg(target_os = "macos")]
    use std::{env, process::Command};

    use tempfile::TempDir;
    use wiremock::{
        Mock, MockServer, ResponseTemplate,
        matchers::{bearer_token, body_partial_json, method, path},
    };

    use super::*;
    use crate::native_session_persistence::NativeSessionSecretStore;

    #[tokio::test]
    async fn authenticates_persists_and_restores_the_same_sdk_store() {
        let server = matrix_homeserver().await;
        mock_login(&server, 200, successful_login()).await;
        mock_whoami(&server, 200, successful_whoami()).await;
        let directory = TempDir::new().expect("create isolated app data");
        let secrets = Arc::new(MemorySecretStore::default());
        let persistence = NativeSessionPersistence::new(directory.path().into(), secrets.clone());
        let first = MatrixAccountSession::with_native_persistence(persistence.clone());
        let request =
            PasswordSignInRequest::new(server.uri(), "alice".into(), "synthetic-password".into())
                .expect("test request should be complete");

        let account = first
            .authenticate(request)
            .await
            .expect("mock login should persist");
        assert_eq!(account.user_id(), "@alice:example.org");
        assert!(
            first
                .authenticated_client
                .lock()
                .expect("active client")
                .is_some()
        );
        drop(first);

        let restored = MatrixAccountSession::with_native_persistence(persistence)
            .restore()
            .await
            .expect("saved session should restore")
            .expect("saved session should exist");
        assert_eq!(restored.user_id(), "@alice:example.org");
        assert!(secrets.saved.lock().expect("lock test store").is_some());
        assert!(directory.path().join("matrix-sdk").is_dir());
    }

    #[tokio::test]
    async fn persists_rotated_credentials_before_restoring_the_same_device() {
        let server = refresh_fixture_server().await;
        let login = mount_refreshable_login(&server).await;
        let refreshed_access = zeroize::Zeroizing::new(fixture_token());
        let refreshed_refresh = zeroize::Zeroizing::new(fixture_token());
        Mock::given(method("GET"))
            .and(path("/_matrix/client/v3/account/whoami"))
            .and(bearer_token(
                login["access_token"].as_str().expect("access token"),
            ))
            .respond_with(unknown_token(401))
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/_matrix/client/v3/account/whoami"))
            .and(bearer_token(refreshed_access.as_str()))
            .respond_with(
                ResponseTemplate::new(200).set_body_raw(successful_whoami(), "application/json"),
            )
            .expect(2)
            .mount(&server)
            .await;
        mount_refresh(
            &server,
            login["refresh_token"].as_str().expect("refresh token"),
            ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "access_token": refreshed_access.as_str(),
                "refresh_token": refreshed_refresh.as_str(),
            })),
        )
        .await;

        let directory = TempDir::new().expect("isolated Matrix data");
        let persistence = NativeSessionPersistence::new(
            directory.path().into(),
            Arc::new(MemorySecretStore::default()),
        );
        sign_in_for_refresh_test(&server, &persistence).await;
        let before = persistence.load().await.unwrap().unwrap();

        for _ in 0..2 {
            let account = MatrixAccountSession::with_native_persistence(persistence.clone())
                .restore()
                .await
                .expect("session with a refresh token restores")
                .expect("saved session is present");
            assert_eq!(account.user_id(), "@alice:example.org");
        }
        let after = persistence.load().await.unwrap().unwrap();
        assert_eq!(after.store_id(), before.store_id());
        assert_eq!(after.session().meta, before.session().meta);
        assert!(after.session().tokens.access_token == *refreshed_access);
        assert!(
            after.session().tokens.refresh_token.as_deref() == Some(refreshed_refresh.as_str())
        );
    }

    #[tokio::test]
    async fn rejected_refresh_keeps_the_encrypted_store_for_sign_in() {
        let server = refresh_fixture_server().await;
        let login = mount_refreshable_login(&server).await;
        mock_whoami(
            &server,
            401,
            r#"{"errcode":"M_UNKNOWN_TOKEN","error":"expired fixture session"}"#,
        )
        .await;
        mount_refresh(
            &server,
            login["refresh_token"].as_str().expect("refresh token"),
            unknown_token(403),
        )
        .await;
        let directory = TempDir::new().expect("isolated Matrix data");
        let persistence = NativeSessionPersistence::new(
            directory.path().into(),
            Arc::new(MemorySecretStore::default()),
        );
        sign_in_for_refresh_test(&server, &persistence).await;
        let before = persistence.load().await.unwrap().unwrap();

        assert_eq!(
            MatrixAccountSession::with_native_persistence(persistence.clone())
                .restore()
                .await,
            Err(SessionRestoreError::RestoreFailed),
        );
        let stored = persistence.load().await.unwrap().unwrap();
        assert_eq!(stored.store_id(), before.store_id());
        assert!(stored.session().tokens == before.session().tokens);
        assert!(persistence.store_path(&stored).unwrap().is_dir());
    }

    #[tokio::test]
    async fn a_refresh_from_a_signed_out_client_cannot_recreate_credentials() {
        let server = refresh_fixture_server().await;
        let login = mount_refreshable_login(&server).await;
        mock_logout(&server, 200).await;
        mount_refresh(
            &server,
            login["refresh_token"].as_str().expect("refresh token"),
            ResponseTemplate::new(200)
                .set_body_json(serde_json::json!({"access_token": fixture_token()})),
        )
        .await;
        let directory = TempDir::new().expect("isolated Matrix data");
        let persistence = NativeSessionPersistence::new(
            directory.path().into(),
            Arc::new(MemorySecretStore::default()),
        );
        let session = sign_in_for_refresh_test(&server, &persistence).await;
        let old_client = session
            .authenticated_client
            .lock()
            .unwrap()
            .clone()
            .unwrap();

        session.sign_out().await.expect("test sign-out succeeds");
        old_client
            .matrix_auth()
            .refresh_access_token()
            .await
            .expect("fixture simulates a late successful refresh");
        assert!(persistence.load().await.unwrap().is_none());
    }

    fn fixture_token() -> String {
        let mut bytes = zeroize::Zeroizing::new([0_u8; 16]);
        getrandom::fill(&mut *bytes).expect("generate isolated fixture token");
        hex::encode(*bytes)
    }

    async fn mount_refreshable_login(server: &MockServer) -> serde_json::Value {
        let mut login: serde_json::Value = serde_json::from_str(successful_login()).unwrap();
        login["access_token"] = fixture_token().into();
        login["refresh_token"] = fixture_token().into();
        Mock::given(method("POST"))
            .and(path("/_matrix/client/v3/login"))
            .and(body_partial_json(
                serde_json::json!({"refresh_token": true}),
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(&login))
            .expect(1)
            .mount(server)
            .await;
        login
    }

    async fn mount_refresh(server: &MockServer, refresh_token: &str, response: ResponseTemplate) {
        Mock::given(method("POST"))
            .and(path("/_matrix/client/v3/refresh"))
            .and(body_partial_json(
                serde_json::json!({"refresh_token": refresh_token}),
            ))
            .respond_with(response)
            .expect(1)
            .mount(server)
            .await;
    }

    fn unknown_token(status: u16) -> ResponseTemplate {
        ResponseTemplate::new(status).set_body_raw(
            r#"{"errcode":"M_UNKNOWN_TOKEN","error":"expired fixture session"}"#,
            "application/json",
        )
    }

    async fn sign_in_for_refresh_test(
        server: &MockServer,
        persistence: &NativeSessionPersistence,
    ) -> MatrixAccountSession {
        let session = MatrixAccountSession::with_native_persistence(persistence.clone());
        let request =
            PasswordSignInRequest::new(server.uri(), "alice".into(), "synthetic-password".into())
                .expect("test request should be complete");
        session
            .authenticate(request)
            .await
            .expect("fixture sign-in succeeds");
        session
    }

    #[tokio::test]
    async fn exchanges_the_gitlab_callback_and_restores_the_persisted_session() {
        use tokio::{
            io::{AsyncReadExt, AsyncWriteExt},
            net::TcpStream,
            time::timeout,
        };
        use url::Url;

        let server = matrix_homeserver().await;
        Mock::given(method("POST"))
            .and(path("/_matrix/client/v3/login"))
            .and(wiremock::matchers::body_partial_json(serde_json::json!({
                "type": "m.login.token",
                "token": "synthetic-once",
            })))
            .respond_with(
                ResponseTemplate::new(200).set_body_raw(successful_login(), "application/json"),
            )
            .expect(1)
            .mount(&server)
            .await;
        mock_whoami(&server, 200, successful_whoami()).await;
        let directory = TempDir::new().expect("create isolated app data");
        let persistence = NativeSessionPersistence::new(
            directory.path().into(),
            Arc::new(MemorySecretStore::default()),
        );
        let session = MatrixAccountSession::with_native_persistence(persistence.clone());
        let homeserver = server.uri();
        let mut browser_response = None;
        let operation = native_sso::sign_in(&session, &homeserver, Some("oidc-gitlab"), |url| {
            let url = Url::parse(url).expect("SDK should build a sign-in URL");
            assert!(url.path().ends_with("/login/sso/redirect/oidc-gitlab"));
            let callback = url
                .query_pairs()
                .find_map(|(name, value)| (name == "redirectUrl").then_some(value))
                .expect("redirect parameter");
            let mut callback = Url::parse(&callback).expect("valid loopback callback");
            assert_eq!(callback.host_str(), Some("127.0.0.1"));
            assert!(
                callback
                    .query_pairs()
                    .any(|(name, value)| name == "state" && value.len() == 64)
            );
            callback
                .query_pairs_mut()
                .append_pair("loginToken", "synthetic-once");
            browser_response = Some(tokio::spawn(async move {
                let port = callback.port().expect("loopback port");
                let mut socket = TcpStream::connect((std::net::Ipv4Addr::LOCALHOST, port))
                    .await
                    .expect("loopback callback listener");
                let query = callback.query().expect("callback parameters");
                let request = format!(
                    "GET /?{query} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"
                );
                socket
                    .write_all(request.as_bytes())
                    .await
                    .expect("send callback");
                let mut response = Vec::new();
                socket
                    .read_to_end(&mut response)
                    .await
                    .expect("read callback page");
                assert!(
                    String::from_utf8_lossy(&response)
                        .contains("Return to Matrix Workspace Client")
                );
            }));
            Ok(())
        });
        let account = timeout(std::time::Duration::from_secs(10), operation)
            .await
            .expect("synthetic callback should arrive")
            .expect("SSO should activate the persisted session");
        browser_response
            .expect("browser was launched")
            .await
            .expect("callback page arrived");
        assert_eq!(account.user_id(), "@alice:example.org");
        drop(session);
        let restored = MatrixAccountSession::with_native_persistence(persistence)
            .restore()
            .await
            .expect("restore saved SSO session")
            .expect("saved account");
        assert_eq!(restored, account);
    }

    #[tokio::test]
    async fn reads_joined_channels_and_recent_text_for_the_authenticated_account() {
        let server = matrix_homeserver().await;
        mock_login(&server, 200, successful_login()).await;
        let directory = TempDir::new().expect("create isolated app data");
        let persistence = NativeSessionPersistence::new(
            directory.path().into(),
            Arc::new(MemorySecretStore::default()),
        );
        let session = MatrixAccountSession::with_native_persistence(persistence);
        let request =
            PasswordSignInRequest::new(server.uri(), "alice".into(), "synthetic-password".into())
                .expect("test request should be complete");
        let account = session.authenticate(request).await.expect("mock login");
        let wrong_account = AuthenticatedAccount::new("@bob:example.org".into());
        assert_eq!(
            session.load_joined_rooms(wrong_account).await,
            Err(JoinedRoomsError::SessionChanged),
        );
        assert_eq!(
            session.load_joined_rooms(account.clone()).await,
            Err(JoinedRoomsError::Unavailable),
        );

        Mock::given(method("GET"))
            .and(path("/_matrix/client/v3/sync"))
            .and(wiremock::matchers::header(
                "authorization",
                "Bearer synthetic-access-token",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_raw(
                r#"{
                    "next_batch":"channels",
                    "rooms":{"join":{
                        "!zebra:example.org":{
                            "state":{"events":[
                                {"type":"m.room.name","state_key":"","sender":"@alice:example.org","origin_server_ts":0,"event_id":"$zebra","content":{"name":"Zebra"}},
                                {"type":"m.room.topic","state_key":"","sender":"@alice:example.org","origin_server_ts":0,"event_id":"$topic","content":{"topic":"Planning"}}
                            ]},
                            "unread_notifications":{"notification_count":3}
                        },
                        "!apple:example.org":{
                            "state":{"events":[
                                {"type":"m.room.name","state_key":"","sender":"@alice:example.org","origin_server_ts":0,"event_id":"$apple","content":{"name":"Apple"}}
                            ]}
                        },
                        "!space:example.org":{
                            "state":{"events":[
                                {"type":"m.room.create","state_key":"","sender":"@alice:example.org","origin_server_ts":0,"event_id":"$space","content":{"creator":"@alice:example.org","room_version":"10","type":"m.space"}}
                            ]}
                        }
                    }}
                }"#,
                "application/json",
            ))
            .mount(&server)
            .await;

        let rooms = session
            .load_joined_rooms(account.clone())
            .await
            .expect("SDK should project the joined channels");
        assert_eq!(rooms.len(), 2);
        assert_eq!(rooms[0].name, "Apple");
        assert_eq!(rooms[1].id, "!zebra:example.org");
        assert_eq!(rooms[1].name, "Zebra");
        assert_eq!(rooms[1].topic, "Planning");
        assert_eq!(rooms[1].unread_count, 3);
        assert!(rooms.iter().all(|room| room.messages.is_empty()));
        let requests = server.received_requests().await.expect("record requests");
        let filter = requests
            .iter()
            .rev()
            .find(|request| request.url.path() == "/_matrix/client/v3/sync")
            .expect("authenticated sync request")
            .url
            .query_pairs()
            .find_map(|(key, value)| (key == "filter").then_some(value))
            .expect("sync should carry its metadata filter");
        let filter: serde_json::Value = serde_json::from_str(&filter).expect("sync filter JSON");
        assert_eq!(filter["room"]["timeline"]["types"], serde_json::json!([]));

        assert!(matches!(
            session
                .load_recent_messages(account.clone(), "!space:example.org".into())
                .await,
            Err(RoomHistoryError::RoomUnavailable),
        ));
        Mock::given(method("GET"))
            .and(wiremock::matchers::path_regex(r"/_matrix/client/v3/rooms/.*zebra.*/messages$"))
            .and(wiremock::matchers::query_param("dir", "b"))
            .and(wiremock::matchers::query_param("limit", "30"))
            .respond_with(ResponseTemplate::new(200).set_body_raw(
                r#"{
                    "start":"newest",
                    "chunk":[
                        {"type":"m.room.message","sender":"@alice:example.org","origin_server_ts":120000,"room_id":"!zebra:example.org","event_id":"$new","content":{"msgtype":"m.text","body":"Newer synthetic message"}},
                        {"type":"m.room.encrypted","sender":"@alice:example.org","origin_server_ts":90000,"room_id":"!zebra:example.org","event_id":"$encrypted","content":{"algorithm":"m.megolm.v1.aes-sha2","ciphertext":"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA","session_id":"fixture-only","sender_key":"AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA","device_id":"TESTDEVICE"}},
                        {"type":"m.room.message","sender":"@alice:example.org","origin_server_ts":60000,"room_id":"!zebra:example.org","event_id":"$old","content":{"msgtype":"m.text","body":"First synthetic message"}},
                        {"type":"m.room.message","sender":"@alice:example.org","origin_server_ts":60000,"room_id":"!zebra:example.org","event_id":"$old","content":{"msgtype":"m.text","body":"First synthetic message"}}
                    ]
                }"#,
                "application/json",
            ))
            .expect(1)
            .mount(&server)
            .await;
        let history = session
            .load_recent_messages(account.clone(), "!zebra:example.org".into())
            .await
            .expect("SDK should return recent text");
        assert!(history.has_unavailable_encrypted_events);
        assert_eq!(history.messages.len(), 2);
        assert_eq!(history.messages[0].body, "First synthetic message");
        assert_eq!(history.messages[0].sender, "@alice:example.org");
        assert_eq!(history.messages[0].timestamp, "1970-01-01 00:01 UTC");
        assert_eq!(history.messages[1].body, "Newer synthetic message");

        let request = OutgoingText::new("!zebra:example.org".into(), "Send 🌍\nSecond line".into())
            .expect("nonempty synthetic text");
        Mock::given(method("GET"))
            .and(wiremock::matchers::path_regex(
                r"/_matrix/client/v3/rooms/.*zebra.*/state/m\.room\.encryption/?$",
            ))
            .respond_with(ResponseTemplate::new(404).set_body_raw(
                r#"{"errcode":"M_NOT_FOUND","error":"Room is not encrypted"}"#,
                "application/json",
            ))
            .mount(&server)
            .await;
        let transaction_match = format!(
            r"/_matrix/client/v3/rooms/.*zebra.*/send/m\.room\.message/{}$",
            request.transaction_id()
        );
        Mock::given(method("PUT"))
            .and(wiremock::matchers::path_regex(transaction_match))
            .and(wiremock::matchers::body_partial_json(serde_json::json!({
                "msgtype": "m.text",
                "body": "Send 🌍\nSecond line",
            })))
            .respond_with(
                ResponseTemplate::new(200)
                    .set_body_raw(r#"{"event_id":"$sent"}"#, "application/json"),
            )
            .expect(1)
            .mount(&server)
            .await;
        let sent = session
            .send_text(account, request)
            .await
            .expect("SDK should send the text");
        assert_eq!(sent.id, "$sent");
        assert_eq!(sent.body, "Send 🌍\nSecond line");
    }

    #[tokio::test]
    #[cfg(target_os = "macos")]
    #[ignore = "uses an isolated macOS Keychain entry and a second test process"]
    async fn restores_the_same_sdk_store_after_a_process_restart() {
        let server = matrix_homeserver().await;
        mock_login(&server, 200, successful_login()).await;
        let directory = TempDir::new().expect("create isolated app data");
        let (service, account) = isolated_keyring_identity();
        let entry = keyring::Entry::new(&service, &account)
            .expect("open isolated Keychain verification entry");
        let _cleanup = KeyringCleanup(entry);
        let persistence = NativeSessionPersistence::with_keyring(
            directory.path().into(),
            service.clone(),
            account.clone(),
        );
        let request =
            PasswordSignInRequest::new(server.uri(), "alice".into(), "synthetic-password".into())
                .expect("test request should be complete");

        MatrixAccountSession::with_native_persistence(persistence)
            .authenticate(request)
            .await
            .expect("mock login should persist before restart");
        drop(server);

        let status = Command::new(env::current_exe().expect("locate Matrix test executable"))
            .arg("matrix_account_session::tests::restore_saved_session_in_fresh_process")
            .arg("--exact")
            .arg("--ignored")
            .arg("--nocapture")
            .env("MATRIX_TEST_DATA_ROOT", directory.path())
            .env("MATRIX_TEST_KEYRING_SERVICE", &service)
            .env("MATRIX_TEST_KEYRING_ACCOUNT", &account)
            .status()
            .expect("start fresh Matrix restore test process");

        assert!(status.success(), "fresh restore process should succeed");
        assert!(directory.path().join("matrix-sdk").is_dir());
    }

    #[test]
    #[cfg(target_os = "macos")]
    #[ignore = "helper for the process-restart integration test"]
    fn restore_saved_session_in_fresh_process() {
        let Some(data_root) = env::var_os("MATRIX_TEST_DATA_ROOT") else {
            return;
        };
        let service = env::var("MATRIX_TEST_KEYRING_SERVICE")
            .expect("restart test should provide a synthetic service name");
        let account = env::var("MATRIX_TEST_KEYRING_ACCOUNT")
            .expect("restart test should provide a synthetic account name");
        let persistence =
            NativeSessionPersistence::with_keyring(data_root.into(), service, account);
        let runtime = tokio::runtime::Runtime::new().expect("start restore runtime");

        let restored = runtime
            .block_on(MatrixAccountSession::with_native_persistence(persistence).restore())
            .expect("saved session should restore in a fresh process")
            .expect("saved session should exist in a fresh process");
        assert_eq!(restored.user_id(), "@alice:example.org");
    }

    #[tokio::test]
    async fn maps_forbidden_without_persisting_the_server_message() {
        let server = matrix_homeserver().await;
        mock_login(
            &server,
            403,
            r#"{"errcode":"M_FORBIDDEN","error":"server-specific detail"}"#,
        )
        .await;
        let directory = TempDir::new().expect("create isolated app data");
        let secrets = Arc::new(MemorySecretStore::default());
        let session = MatrixAccountSession::with_native_persistence(NativeSessionPersistence::new(
            directory.path().into(),
            secrets.clone(),
        ));
        let request =
            PasswordSignInRequest::new(server.uri(), "alice".into(), "synthetic-password".into())
                .expect("test request should be complete");

        assert_eq!(
            session.authenticate(request).await,
            Err(PasswordSignInError::InvalidCredentials),
        );
        assert!(secrets.saved.lock().expect("lock test store").is_none());
    }

    #[tokio::test]
    async fn missing_and_corrupt_records_fail_safely() {
        let directory = TempDir::new().expect("create isolated app data");
        let secrets = Arc::new(MemorySecretStore::default());
        let persistence = NativeSessionPersistence::new(directory.path().into(), secrets.clone());
        assert_eq!(
            MatrixAccountSession::with_native_persistence(persistence.clone())
                .restore()
                .await,
            Ok(None),
        );

        *secrets.saved.lock().expect("lock test store") = Some(vec![1, 2, 3]);
        assert_eq!(
            MatrixAccountSession::with_native_persistence(persistence)
                .restore()
                .await,
            Err(SessionRestoreError::CorruptSession),
        );
    }

    #[tokio::test]
    async fn does_not_replace_a_corrupt_record_during_sign_in() {
        let server = matrix_homeserver().await;
        mock_login(&server, 200, successful_login()).await;
        let directory = TempDir::new().expect("create isolated app data");
        let secrets = Arc::new(MemorySecretStore::default());
        let corrupt_record = vec![1, 2, 3];
        *secrets.saved.lock().expect("lock test store") = Some(corrupt_record.clone());
        let persistence = NativeSessionPersistence::new(directory.path().into(), secrets.clone());
        let request =
            PasswordSignInRequest::new(server.uri(), "alice".into(), "synthetic-password".into())
                .expect("test request should be complete");

        assert_eq!(
            MatrixAccountSession::with_native_persistence(persistence)
                .authenticate(request)
                .await,
            Err(PasswordSignInError::Unexpected),
        );
        assert_eq!(
            secrets.saved.lock().expect("lock test store").as_ref(),
            Some(&corrupt_record),
        );
        assert!(!directory.path().join("matrix-sdk").exists());
    }

    #[tokio::test]
    async fn signs_out_remotely_and_keeps_the_local_sdk_store() {
        let server = matrix_homeserver().await;
        mock_login(&server, 200, successful_login()).await;
        mock_logout(&server, 200).await;
        let directory = TempDir::new().expect("create isolated app data");
        let secrets = Arc::new(MemorySecretStore::default());
        let persistence = NativeSessionPersistence::new(directory.path().into(), secrets.clone());
        let account_session = MatrixAccountSession::with_native_persistence(persistence);
        let request =
            PasswordSignInRequest::new(server.uri(), "alice".into(), "synthetic-password".into())
                .expect("test request should be complete");
        account_session
            .authenticate(request)
            .await
            .expect("mock login should persist");

        let outcome = account_session
            .sign_out()
            .await
            .expect("local sign-out should succeed");

        assert_eq!(outcome.remote_status(), RemoteSignOutStatus::Confirmed);
        assert!(secrets.saved.lock().expect("lock test store").is_none());
        assert!(directory.path().join("matrix-sdk").is_dir());
        assert!(
            account_session
                .authenticated_client
                .lock()
                .expect("active client")
                .is_none()
        );
        assert_eq!(
            account_session.status().await,
            Ok(LocalMatrixDataStatus::Available),
        );
        account_session
            .remove()
            .await
            .expect("confirmed local removal should succeed");
        assert_eq!(
            std::fs::read_dir(directory.path().join("matrix-sdk"))
                .expect("SDK store root should remain")
                .count(),
            0,
        );
        assert_eq!(
            account_session.status().await,
            Ok(LocalMatrixDataStatus::Absent),
        );
        assert_eq!(
            account_session.sign_out().await,
            Err(SignOutError::NoActiveSession)
        );
    }

    #[tokio::test]
    async fn refuses_local_data_removal_while_a_session_is_active() {
        let server = matrix_homeserver().await;
        mock_login(&server, 200, successful_login()).await;
        let directory = TempDir::new().expect("create isolated app data");
        let persistence = NativeSessionPersistence::new(
            directory.path().into(),
            Arc::new(MemorySecretStore::default()),
        );
        let account_session = MatrixAccountSession::with_native_persistence(persistence);
        let request =
            PasswordSignInRequest::new(server.uri(), "alice".into(), "synthetic-password".into())
                .expect("test request should be complete");
        account_session
            .authenticate(request)
            .await
            .expect("mock login should persist");

        assert_eq!(
            account_session.remove().await,
            Err(LocalMatrixDataError::ActiveSession),
        );
        assert!(directory.path().join("matrix-sdk").is_dir());
    }

    #[tokio::test]
    async fn refuses_to_retain_another_accounts_store_during_sign_out() {
        let server = matrix_homeserver().await;
        mock_login(&server, 200, successful_login()).await;
        let directory = TempDir::new().expect("create isolated app data");
        let secrets = Arc::new(MemorySecretStore::default());
        let persistence = NativeSessionPersistence::new(directory.path().into(), secrets);
        let account_session = MatrixAccountSession::with_native_persistence(persistence.clone());
        let request =
            PasswordSignInRequest::new(server.uri(), "alice".into(), "synthetic-password".into())
                .expect("test request should be complete");
        account_session
            .authenticate(request)
            .await
            .expect("mock login should persist");
        let other_account = persistence
            .record_for(
                server.uri(),
                matrix_sdk::authentication::matrix::MatrixSession {
                    meta: matrix_sdk::SessionMeta {
                        user_id: "@bob:example.org".try_into().expect("valid synthetic user"),
                        device_id: "BOBDEVICE".into(),
                    },
                    tokens: matrix_sdk::SessionTokens {
                        access_token: "synthetic-bob-access-token".into(),
                        refresh_token: None,
                    },
                },
                None,
            )
            .await
            .expect("create another account record");
        persistence
            .save(&other_account)
            .await
            .expect("replace credentials with another valid account record");

        assert_eq!(
            account_session.sign_out().await,
            Err(SignOutError::LocalDataRetentionFailed),
        );
        assert!(
            account_session
                .authenticated_client
                .lock()
                .expect("active client")
                .is_some()
        );
        assert_eq!(
            account_session.status().await,
            Ok(LocalMatrixDataStatus::Absent),
        );
    }

    #[tokio::test]
    async fn signs_out_locally_when_remote_logout_is_not_confirmed() {
        let server = matrix_homeserver().await;
        mock_login(&server, 200, successful_login()).await;
        mock_logout(&server, 401).await;
        let directory = TempDir::new().expect("create isolated app data");
        let secrets = Arc::new(MemorySecretStore::default());
        let persistence = NativeSessionPersistence::new(directory.path().into(), secrets.clone());
        let account_session = MatrixAccountSession::with_native_persistence(persistence);
        let request =
            PasswordSignInRequest::new(server.uri(), "alice".into(), "synthetic-password".into())
                .expect("test request should be complete");
        account_session
            .authenticate(request)
            .await
            .expect("mock login should persist");

        let outcome = account_session
            .sign_out()
            .await
            .expect("local sign-out should succeed");

        assert_eq!(outcome.remote_status(), RemoteSignOutStatus::NotConfirmed);
        assert!(secrets.saved.lock().expect("lock test store").is_none());
        assert!(directory.path().join("matrix-sdk").is_dir());
    }

    #[tokio::test]
    async fn keeps_the_active_client_when_credential_removal_fails() {
        let server = matrix_homeserver().await;
        mock_login(&server, 200, successful_login()).await;
        mock_logout(&server, 200).await;
        let directory = TempDir::new().expect("create isolated app data");
        let persistence = NativeSessionPersistence::new(
            directory.path().into(),
            Arc::new(RemovalFailingSecretStore::default()),
        );
        let account_session = MatrixAccountSession::with_native_persistence(persistence);
        let request =
            PasswordSignInRequest::new(server.uri(), "alice".into(), "synthetic-password".into())
                .expect("test request should be complete");
        account_session
            .authenticate(request)
            .await
            .expect("mock login should persist");

        assert_eq!(
            account_session.sign_out().await,
            Err(SignOutError::LocalCredentialRemovalFailed),
        );
        assert!(
            account_session
                .authenticated_client
                .lock()
                .expect("active client")
                .is_some()
        );
        assert!(directory.path().join("matrix-sdk").is_dir());
    }

    #[tokio::test]
    async fn keeps_local_data_when_the_server_rejects_a_restored_session() {
        let server = matrix_homeserver().await;
        mock_login(&server, 200, successful_login()).await;
        mock_whoami(
            &server,
            401,
            r#"{"errcode":"M_UNKNOWN_TOKEN","error":"synthetic expired session"}"#,
        )
        .await;
        let directory = TempDir::new().expect("create isolated app data");
        let secrets = Arc::new(MemorySecretStore::default());
        let persistence = NativeSessionPersistence::new(directory.path().into(), secrets.clone());
        let request =
            PasswordSignInRequest::new(server.uri(), "alice".into(), "synthetic-password".into())
                .expect("test request should be complete");
        MatrixAccountSession::with_native_persistence(persistence.clone())
            .authenticate(request)
            .await
            .expect("mock login should persist before revocation");

        assert_eq!(
            MatrixAccountSession::with_native_persistence(persistence)
                .restore()
                .await,
            Err(SessionRestoreError::RestoreFailed),
        );
        assert!(secrets.saved.lock().expect("lock test store").is_some());
        assert!(directory.path().join("matrix-sdk").is_dir());
    }

    #[derive(Default)]
    struct MemorySecretStore {
        saved: Mutex<Option<Vec<u8>>>,
    }

    #[derive(Default)]
    struct RemovalFailingSecretStore {
        saved: Mutex<Option<Vec<u8>>>,
    }

    impl NativeSessionSecretStore for RemovalFailingSecretStore {
        fn load(&self) -> Result<Option<Vec<u8>>, NativeSessionPersistenceError> {
            Ok(self.saved.lock().expect("lock test store").clone())
        }

        fn save(&self, secret: &[u8]) -> Result<(), NativeSessionPersistenceError> {
            *self.saved.lock().expect("lock test store") = Some(secret.to_vec());
            Ok(())
        }

        fn remove(&self) -> Result<(), NativeSessionPersistenceError> {
            Err(NativeSessionPersistenceError::Unavailable)
        }
    }

    impl NativeSessionSecretStore for MemorySecretStore {
        fn load(&self) -> Result<Option<Vec<u8>>, NativeSessionPersistenceError> {
            Ok(self.saved.lock().expect("lock test store").clone())
        }

        fn save(&self, secret: &[u8]) -> Result<(), NativeSessionPersistenceError> {
            *self.saved.lock().expect("lock test store") = Some(secret.to_vec());
            Ok(())
        }

        fn remove(&self) -> Result<(), NativeSessionPersistenceError> {
            self.saved.lock().expect("lock test store").take();
            Ok(())
        }
    }

    async fn matrix_homeserver() -> MockServer {
        configure_homeserver(MockServer::start().await).await
    }

    async fn refresh_fixture_server() -> MockServer {
        configure_homeserver(
            MockServer::builder()
                .disable_request_recording()
                .start()
                .await,
        )
        .await
    }

    async fn configure_homeserver(server: MockServer) -> MockServer {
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

    async fn mock_login(server: &MockServer, status: u16, body: &'static str) {
        Mock::given(method("POST"))
            .and(path("/_matrix/client/v3/login"))
            .respond_with(ResponseTemplate::new(status).set_body_raw(body, "application/json"))
            .expect(1)
            .mount(server)
            .await;
    }

    async fn mock_whoami(server: &MockServer, status: u16, body: &'static str) {
        Mock::given(method("GET"))
            .and(path("/_matrix/client/v3/account/whoami"))
            .respond_with(ResponseTemplate::new(status).set_body_raw(body, "application/json"))
            .mount(server)
            .await;
    }

    async fn mock_logout(server: &MockServer, status: u16) {
        let body = if status == 200 {
            "{}"
        } else {
            r#"{"errcode":"M_UNKNOWN_TOKEN","error":"synthetic revoked session"}"#
        };
        Mock::given(method("POST"))
            .and(path("/_matrix/client/v3/logout"))
            .respond_with(ResponseTemplate::new(status).set_body_raw(body, "application/json"))
            .expect(1)
            .mount(server)
            .await;
    }

    fn successful_login() -> &'static str {
        r#"{"user_id":"@alice:example.org","access_token":"synthetic-access-token","home_server":"example.org","device_id":"TESTDEVICE"}"#
    }

    fn successful_whoami() -> &'static str {
        r#"{"user_id":"@alice:example.org","device_id":"TESTDEVICE","is_guest":false}"#
    }

    #[cfg(target_os = "macos")]
    fn isolated_keyring_identity() -> (String, String) {
        let mut suffix = zeroize::Zeroizing::new([0_u8; 8]);
        getrandom::fill(&mut *suffix).expect("generate isolated keychain account suffix");
        (
            "com.jelsmadevelopment.matrix-workspace-client.verification".into(),
            format!("process-restart-{}", hex::encode(*suffix)),
        )
    }

    #[cfg(target_os = "macos")]
    struct KeyringCleanup(keyring::Entry);

    #[cfg(target_os = "macos")]
    impl Drop for KeyringCleanup {
        fn drop(&mut self) {
            let _ = self.0.delete_credential();
        }
    }
}
