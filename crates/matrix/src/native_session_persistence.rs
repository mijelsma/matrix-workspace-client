use std::{path::PathBuf, sync::Arc};

use directories::ProjectDirs;
use futures_channel::oneshot;
use matrix_sdk::authentication::matrix::MatrixSession;
use serde::{Deserialize, Serialize};
use zeroize::{Zeroize as _, Zeroizing};

use crate::session_store_identity::{
    account_id, generate_store_material, is_sha256_id, is_store_id,
};

const RECORD_VERSION: u8 = 1;
const KEYRING_SERVICE: &str = "com.jelsmadevelopment.matrix-workspace-client";
const KEYRING_ACCOUNT: &str = "active-matrix-session";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum NativeSessionPersistenceError {
    Unavailable,
    Corrupt,
}

pub(crate) trait NativeSessionSecretStore: Send + Sync {
    fn load(&self) -> Result<Option<Vec<u8>>, NativeSessionPersistenceError>;
    fn save(&self, secret: &[u8]) -> Result<(), NativeSessionPersistenceError>;
    fn remove(&self) -> Result<(), NativeSessionPersistenceError>;
}

#[derive(Clone)]
pub(crate) struct NativeSessionPersistence {
    data_root: PathBuf,
    secret_store: Arc<dyn NativeSessionSecretStore>,
}

impl NativeSessionPersistence {
    pub(crate) fn system() -> Option<Self> {
        let project_dirs =
            ProjectDirs::from("com", "Jelsma Development", "Matrix Workspace Client")?;
        Some(Self::new(
            project_dirs.data_dir().to_owned(),
            Arc::new(KeyringSessionSecretStore::active()),
        ))
    }

    pub(crate) fn new(data_root: PathBuf, secret_store: Arc<dyn NativeSessionSecretStore>) -> Self {
        Self {
            data_root,
            secret_store,
        }
    }

    #[cfg(test)]
    pub(crate) fn with_keyring(data_root: PathBuf, service: String, account: String) -> Self {
        Self::new(
            data_root,
            Arc::new(KeyringSessionSecretStore { service, account }),
        )
    }

    pub(crate) async fn load(
        &self,
    ) -> Result<Option<NativeSessionRecord>, NativeSessionPersistenceError> {
        let secret_store = self.secret_store.clone();
        let bytes = run_blocking(move || secret_store.load()).await?;
        let Some(bytes) = bytes else {
            return Ok(None);
        };
        let bytes = Zeroizing::new(bytes);
        let record: NativeSessionRecord =
            serde_json::from_slice(&bytes).map_err(|_| NativeSessionPersistenceError::Corrupt)?;
        record.validate()?;
        Ok(Some(record))
    }

    pub(crate) async fn save(
        &self,
        record: &NativeSessionRecord,
    ) -> Result<(), NativeSessionPersistenceError> {
        let bytes = Zeroizing::new(
            serde_json::to_vec(record).map_err(|_| NativeSessionPersistenceError::Corrupt)?,
        );
        let secret_store = self.secret_store.clone();
        run_blocking(move || secret_store.save(&bytes)).await
    }

    pub(crate) async fn remove_credentials(&self) -> Result<(), NativeSessionPersistenceError> {
        let secret_store = self.secret_store.clone();
        run_blocking(move || secret_store.remove()).await
    }

    pub(crate) async fn record_for(
        &self,
        homeserver: String,
        session: MatrixSession,
        existing: Option<NativeSessionRecord>,
    ) -> Result<NativeSessionRecord, NativeSessionPersistenceError> {
        let account_id = account_id(&homeserver, session.meta.user_id.as_str());
        if let Some(mut existing) = existing.filter(|record| record.account_id == account_id) {
            existing.clear_session_tokens();
            existing.homeserver = homeserver;
            existing.session = session;
            return Ok(existing);
        }

        let (store_suffix, store_passphrase) = run_blocking(|| {
            generate_store_material().map_err(|_| NativeSessionPersistenceError::Unavailable)
        })
        .await?;
        Ok(NativeSessionRecord {
            version: RECORD_VERSION,
            account_id: account_id.clone(),
            homeserver,
            store_id: format!("{account_id}-{store_suffix}"),
            store_passphrase,
            session,
        })
    }

    pub(crate) fn store_path(
        &self,
        record: &NativeSessionRecord,
    ) -> Result<PathBuf, NativeSessionPersistenceError> {
        record.validate()?;
        Ok(self.data_root.join("matrix-sdk").join(&record.store_id))
    }
}

#[derive(Deserialize, Serialize)]
pub(crate) struct NativeSessionRecord {
    version: u8,
    account_id: String,
    homeserver: String,
    store_id: String,
    store_passphrase: String,
    session: MatrixSession,
}

impl NativeSessionRecord {
    pub(crate) fn homeserver(&self) -> &str {
        &self.homeserver
    }

    pub(crate) fn store_passphrase(&self) -> &str {
        &self.store_passphrase
    }

    pub(crate) fn session(&self) -> &MatrixSession {
        &self.session
    }

    fn validate(&self) -> Result<(), NativeSessionPersistenceError> {
        let expected_account = account_id(&self.homeserver, self.session.meta.user_id.as_str());
        let valid_account = is_sha256_id(&self.account_id) && self.account_id == expected_account;
        let valid_store = is_store_id(&self.store_id, &self.account_id);
        let valid_passphrase = self.store_passphrase.len() == 64
            && self
                .store_passphrase
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit());
        if self.version != RECORD_VERSION
            || !valid_account
            || !valid_store
            || !valid_passphrase
            || self.homeserver.trim().is_empty()
        {
            return Err(NativeSessionPersistenceError::Corrupt);
        }
        Ok(())
    }

    fn clear_session_tokens(&mut self) {
        self.session.tokens.access_token.zeroize();
        if let Some(refresh_token) = &mut self.session.tokens.refresh_token {
            refresh_token.zeroize();
        }
    }
}

impl Drop for NativeSessionRecord {
    fn drop(&mut self) {
        self.store_passphrase.zeroize();
        self.clear_session_tokens();
    }
}

struct KeyringSessionSecretStore {
    service: String,
    account: String,
}

impl KeyringSessionSecretStore {
    fn active() -> Self {
        Self {
            service: KEYRING_SERVICE.into(),
            account: KEYRING_ACCOUNT.into(),
        }
    }

    fn entry(&self) -> Result<keyring::Entry, NativeSessionPersistenceError> {
        keyring::Entry::new(&self.service, &self.account)
            .map_err(|_| NativeSessionPersistenceError::Unavailable)
    }
}

impl NativeSessionSecretStore for KeyringSessionSecretStore {
    fn load(&self) -> Result<Option<Vec<u8>>, NativeSessionPersistenceError> {
        let entry = self.entry()?;
        match entry.get_secret() {
            Ok(secret) => Ok(Some(secret)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(_) => Err(NativeSessionPersistenceError::Unavailable),
        }
    }

    fn save(&self, secret: &[u8]) -> Result<(), NativeSessionPersistenceError> {
        let entry = self.entry()?;
        entry
            .set_secret(secret)
            .map_err(|_| NativeSessionPersistenceError::Unavailable)
    }

    fn remove(&self) -> Result<(), NativeSessionPersistenceError> {
        let entry = self.entry()?;
        match entry.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(_) => Err(NativeSessionPersistenceError::Unavailable),
        }
    }
}

async fn run_blocking<T: Send + 'static>(
    operation: impl FnOnce() -> Result<T, NativeSessionPersistenceError> + Send + 'static,
) -> Result<T, NativeSessionPersistenceError> {
    let (sender, receiver) = oneshot::channel();
    std::thread::Builder::new()
        .name("matrix-session-storage".into())
        .spawn(move || {
            let _ = sender.send(operation());
        })
        .map_err(|_| NativeSessionPersistenceError::Unavailable)?;
    receiver
        .await
        .map_err(|_| NativeSessionPersistenceError::Unavailable)?
}

#[cfg(test)]
mod tests {
    use std::sync::Mutex;

    use matrix_sdk::{SessionMeta, SessionTokens};
    use tempfile::TempDir;

    use super::*;

    #[tokio::test]
    async fn reuses_one_accounts_store_and_separates_a_replacement_account() {
        let directory = TempDir::new().expect("create isolated app data");
        let persistence = NativeSessionPersistence::new(
            directory.path().into(),
            Arc::new(MemorySecretStore::default()),
        );
        let first = persistence
            .record_for(
                "https://matrix.example.org".into(),
                session("@alice:example.org", "ALICEDEVICE"),
                None,
            )
            .await
            .expect("create first account record");
        let first_path = persistence.store_path(&first).expect("valid first path");
        let updated = persistence
            .record_for(
                "https://matrix.example.org".into(),
                session("@alice:example.org", "ALICEDEVICE"),
                Some(first),
            )
            .await
            .expect("reuse first account record");
        assert_eq!(
            persistence.store_path(&updated).expect("valid reused path"),
            first_path,
        );

        let replacement = persistence
            .record_for(
                "https://matrix.example.org".into(),
                session("@bob:example.org", "BOBDEVICE"),
                Some(updated),
            )
            .await
            .expect("create isolated replacement record");
        assert_ne!(
            persistence
                .store_path(&replacement)
                .expect("valid replacement path"),
            first_path,
        );
    }

    #[tokio::test]
    async fn reports_an_unavailable_secure_store_without_exposing_details() {
        let directory = TempDir::new().expect("create isolated app data");
        let persistence = NativeSessionPersistence::new(
            directory.path().into(),
            Arc::new(UnavailableSecretStore),
        );

        assert!(matches!(
            persistence.load().await,
            Err(NativeSessionPersistenceError::Unavailable)
        ));
    }

    #[tokio::test]
    async fn rejects_a_store_identity_for_another_session() {
        let directory = TempDir::new().expect("create isolated app data");
        let persistence = NativeSessionPersistence::new(
            directory.path().into(),
            Arc::new(MemorySecretStore::default()),
        );
        let mut record = persistence
            .record_for(
                "https://matrix.example.org".into(),
                session("@alice:example.org", "ALICEDEVICE"),
                None,
            )
            .await
            .expect("create account record");
        record.session = session("@bob:example.org", "BOBDEVICE");

        assert!(matches!(
            persistence.store_path(&record),
            Err(NativeSessionPersistenceError::Corrupt)
        ));
    }

    #[derive(Default)]
    struct MemorySecretStore {
        saved: Mutex<Option<Vec<u8>>>,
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

    struct UnavailableSecretStore;

    impl NativeSessionSecretStore for UnavailableSecretStore {
        fn load(&self) -> Result<Option<Vec<u8>>, NativeSessionPersistenceError> {
            Err(NativeSessionPersistenceError::Unavailable)
        }

        fn save(&self, _: &[u8]) -> Result<(), NativeSessionPersistenceError> {
            Err(NativeSessionPersistenceError::Unavailable)
        }

        fn remove(&self) -> Result<(), NativeSessionPersistenceError> {
            Err(NativeSessionPersistenceError::Unavailable)
        }
    }

    fn session(user_id: &str, device_id: &str) -> MatrixSession {
        MatrixSession {
            meta: SessionMeta {
                user_id: user_id.try_into().expect("valid synthetic user id"),
                device_id: device_id.into(),
            },
            tokens: SessionTokens {
                access_token: "synthetic-access-token".into(),
                refresh_token: Some("synthetic-refresh-token".into()),
            },
        }
    }
}
