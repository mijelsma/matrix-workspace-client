use std::{
    fs,
    io::ErrorKind,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

use directories::ProjectDirs;
use futures_channel::oneshot;
use matrix_sdk::authentication::matrix::MatrixSession;
use serde::{Deserialize, Serialize};
use zeroize::Zeroizing;

use crate::{
    session_record::SessionRecord,
    session_store_identity::{is_sha256_id, is_store_id},
};

const STORE_LOCATOR_VERSION: u8 = 1;
const STORE_LOCATOR_FILE: &str = "retained-matrix-store.json";
const STORE_LOCATOR_TEMP_FILE: &str = ".retained-matrix-store.tmp";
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
    credential_access: Arc<Mutex<()>>,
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
            credential_access: Arc::default(),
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
    ) -> Result<Option<SessionRecord>, NativeSessionPersistenceError> {
        let persistence = self.clone();
        run_blocking(move || persistence.load_credentials()).await
    }

    pub(crate) fn load_credentials(
        &self,
    ) -> Result<Option<SessionRecord>, NativeSessionPersistenceError> {
        let bytes = self.secret_store.load()?;
        let Some(bytes) = bytes else {
            return Ok(None);
        };
        let bytes = Zeroizing::new(bytes);
        let record: SessionRecord =
            serde_json::from_slice(&bytes).map_err(|_| NativeSessionPersistenceError::Corrupt)?;
        if !record.is_valid() {
            return Err(NativeSessionPersistenceError::Corrupt);
        }
        Ok(Some(record))
    }

    pub(crate) async fn save(
        &self,
        record: &SessionRecord,
    ) -> Result<(), NativeSessionPersistenceError> {
        let persistence = self.clone();
        let bytes = serialize(record)?;
        run_blocking(move || {
            let _guard = persistence
                .credential_access
                .lock()
                .map_err(|_| NativeSessionPersistenceError::Unavailable)?;
            persistence.secret_store.save(&bytes)
        })
        .await
    }

    pub(crate) fn update_credentials(
        &self,
        update: impl FnOnce(&mut SessionRecord) -> bool,
    ) -> Result<bool, NativeSessionPersistenceError> {
        let _guard = self
            .credential_access
            .lock()
            .map_err(|_| NativeSessionPersistenceError::Unavailable)?;
        let Some(mut record) = self.load_credentials()? else {
            return Ok(false);
        };
        if !update(&mut record) {
            return Ok(false);
        }
        self.secret_store.save(&serialize(&record)?)?;
        Ok(true)
    }

    pub(crate) async fn remove_credentials(&self) -> Result<(), NativeSessionPersistenceError> {
        let persistence = self.clone();
        run_blocking(move || {
            let _guard = persistence
                .credential_access
                .lock()
                .map_err(|_| NativeSessionPersistenceError::Unavailable)?;
            persistence.secret_store.remove()
        })
        .await
    }

    pub(crate) async fn retain_store(
        &self,
        record: &SessionRecord,
    ) -> Result<(), NativeSessionPersistenceError> {
        if !record.is_valid() {
            return Err(NativeSessionPersistenceError::Corrupt);
        }
        let locator = NativeStoreLocator::from(record);
        let data_root = self.data_root.clone();
        run_blocking(move || save_store_locator(&data_root, &locator)).await
    }

    pub(crate) async fn local_store_status(&self) -> Result<bool, NativeSessionPersistenceError> {
        let data_root = self.data_root.clone();
        run_blocking(move || load_store_locator(&data_root).map(|locator| locator.is_some())).await
    }

    pub(crate) async fn remove_local_store(&self) -> Result<(), NativeSessionPersistenceError> {
        let data_root = self.data_root.clone();
        run_blocking(move || remove_retained_store(&data_root)).await
    }

    pub(crate) async fn record_for(
        &self,
        homeserver: String,
        session: MatrixSession,
        existing: Option<SessionRecord>,
    ) -> Result<SessionRecord, NativeSessionPersistenceError> {
        run_blocking(move || {
            SessionRecord::for_account(homeserver, session, existing)
                .map_err(|_| NativeSessionPersistenceError::Unavailable)
        })
        .await
    }

    pub(crate) fn store_path(
        &self,
        record: &SessionRecord,
    ) -> Result<PathBuf, NativeSessionPersistenceError> {
        if !record.is_valid() {
            return Err(NativeSessionPersistenceError::Corrupt);
        }
        Ok(self.data_root.join("matrix-sdk").join(record.store_id()))
    }
}

fn serialize(record: &SessionRecord) -> Result<Zeroizing<Vec<u8>>, NativeSessionPersistenceError> {
    serde_json::to_vec(record)
        .map(Zeroizing::new)
        .map_err(|_| NativeSessionPersistenceError::Corrupt)
}

#[derive(Debug, Deserialize, Eq, PartialEq, Serialize)]
struct NativeStoreLocator {
    version: u8,
    account_id: String,
    store_id: String,
}

impl NativeStoreLocator {
    fn validate(&self) -> Result<(), NativeSessionPersistenceError> {
        if self.version == STORE_LOCATOR_VERSION
            && is_sha256_id(&self.account_id)
            && is_store_id(&self.store_id, &self.account_id)
        {
            Ok(())
        } else {
            Err(NativeSessionPersistenceError::Corrupt)
        }
    }
}

impl From<&SessionRecord> for NativeStoreLocator {
    fn from(record: &SessionRecord) -> Self {
        Self {
            version: STORE_LOCATOR_VERSION,
            account_id: record.account_id().into(),
            store_id: record.store_id().into(),
        }
    }
}

fn store_locator_path(data_root: &Path) -> PathBuf {
    data_root.join(STORE_LOCATOR_FILE)
}

fn load_store_locator(
    data_root: &Path,
) -> Result<Option<NativeStoreLocator>, NativeSessionPersistenceError> {
    let bytes = match fs::read(store_locator_path(data_root)) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(None),
        Err(_) => return Err(NativeSessionPersistenceError::Unavailable),
    };
    let locator: NativeStoreLocator =
        serde_json::from_slice(&bytes).map_err(|_| NativeSessionPersistenceError::Corrupt)?;
    locator.validate()?;
    Ok(Some(locator))
}

fn save_store_locator(
    data_root: &Path,
    locator: &NativeStoreLocator,
) -> Result<(), NativeSessionPersistenceError> {
    locator.validate()?;
    fs::create_dir_all(data_root).map_err(|_| NativeSessionPersistenceError::Unavailable)?;
    let bytes = serde_json::to_vec(locator).map_err(|_| NativeSessionPersistenceError::Corrupt)?;
    let temporary_path = data_root.join(STORE_LOCATOR_TEMP_FILE);
    fs::write(&temporary_path, bytes).map_err(|_| NativeSessionPersistenceError::Unavailable)?;
    let destination = store_locator_path(data_root);
    if destination.exists() {
        fs::remove_file(&destination).map_err(|_| NativeSessionPersistenceError::Unavailable)?;
    }
    fs::rename(&temporary_path, destination).map_err(|_| NativeSessionPersistenceError::Unavailable)
}

fn remove_retained_store(data_root: &Path) -> Result<(), NativeSessionPersistenceError> {
    let Some(locator) = load_store_locator(data_root)? else {
        return Ok(());
    };
    let store_path = data_root.join("matrix-sdk").join(&locator.store_id);
    match fs::symlink_metadata(&store_path) {
        Ok(metadata) if metadata.file_type().is_symlink() || !metadata.is_dir() => {
            return Err(NativeSessionPersistenceError::Corrupt);
        }
        Ok(_) => fs::remove_dir_all(&store_path)
            .map_err(|_| NativeSessionPersistenceError::Unavailable)?,
        Err(error) if error.kind() == ErrorKind::NotFound => {}
        Err(_) => return Err(NativeSessionPersistenceError::Unavailable),
    }
    match fs::remove_file(store_locator_path(data_root)) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == ErrorKind::NotFound => Ok(()),
        Err(_) => Err(NativeSessionPersistenceError::Unavailable),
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
        record.replace_session(session("@bob:example.org", "BOBDEVICE"));

        assert!(matches!(
            persistence.store_path(&record),
            Err(NativeSessionPersistenceError::Corrupt)
        ));
    }

    #[tokio::test]
    async fn removes_only_the_retained_accounts_store() {
        let directory = TempDir::new().expect("create isolated app data");
        let persistence = NativeSessionPersistence::new(
            directory.path().into(),
            Arc::new(MemorySecretStore::default()),
        );
        let record = persistence
            .record_for(
                "https://matrix.example.org".into(),
                session("@alice:example.org", "ALICEDEVICE"),
                None,
            )
            .await
            .expect("create account record");
        let retained_path = persistence
            .store_path(&record)
            .expect("valid retained path");
        let other_path = directory.path().join("matrix-sdk").join("unrelated-store");
        fs::create_dir_all(&retained_path).expect("create retained store");
        fs::create_dir_all(&other_path).expect("create unrelated store");
        persistence
            .retain_store(&record)
            .await
            .expect("retain validated locator");

        assert!(
            persistence
                .local_store_status()
                .await
                .expect("read locator")
        );
        persistence
            .remove_local_store()
            .await
            .expect("remove retained store");

        assert!(!retained_path.exists());
        assert!(other_path.exists(), "unrelated stores must be untouched");
        assert!(
            !persistence
                .local_store_status()
                .await
                .expect("read locator")
        );
    }

    #[tokio::test]
    async fn missing_retained_store_is_an_idempotent_success() {
        let directory = TempDir::new().expect("create isolated app data");
        let persistence = NativeSessionPersistence::new(
            directory.path().into(),
            Arc::new(MemorySecretStore::default()),
        );
        let record = persistence
            .record_for(
                "https://matrix.example.org".into(),
                session("@alice:example.org", "ALICEDEVICE"),
                None,
            )
            .await
            .expect("create account record");
        persistence
            .retain_store(&record)
            .await
            .expect("retain validated locator");

        persistence
            .remove_local_store()
            .await
            .expect("remove a locator whose store is already absent");

        assert!(
            !persistence
                .local_store_status()
                .await
                .expect("read locator")
        );
    }

    #[tokio::test]
    async fn corrupt_locator_never_removes_a_store() {
        let directory = TempDir::new().expect("create isolated app data");
        let persistence = NativeSessionPersistence::new(
            directory.path().into(),
            Arc::new(MemorySecretStore::default()),
        );
        let protected_path = directory.path().join("matrix-sdk").join("protected");
        fs::create_dir_all(&protected_path).expect("create protected directory");
        fs::write(
            store_locator_path(directory.path()),
            br#"{"version":1,"account_id":"invalid","store_id":"protected"}"#,
        )
        .expect("write corrupt locator");

        assert_eq!(
            persistence.remove_local_store().await,
            Err(NativeSessionPersistenceError::Corrupt),
        );
        assert!(protected_path.exists());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn retains_the_locator_after_partial_failure_and_retries_safely() {
        use std::os::unix::fs::PermissionsExt as _;

        let directory = TempDir::new().expect("create isolated app data");
        let persistence = NativeSessionPersistence::new(
            directory.path().into(),
            Arc::new(MemorySecretStore::default()),
        );
        let record = persistence
            .record_for(
                "https://matrix.example.org".into(),
                session("@alice:example.org", "ALICEDEVICE"),
                None,
            )
            .await
            .expect("create account record");
        let retained_path = persistence
            .store_path(&record)
            .expect("valid retained path");
        fs::create_dir_all(&retained_path).expect("create retained store");
        persistence
            .retain_store(&record)
            .await
            .expect("retain validated locator");
        fs::set_permissions(directory.path(), fs::Permissions::from_mode(0o555))
            .expect("make locator parent read-only");

        let first = persistence.remove_local_store().await;
        fs::set_permissions(directory.path(), fs::Permissions::from_mode(0o755))
            .expect("restore locator parent permissions");

        assert_eq!(first, Err(NativeSessionPersistenceError::Unavailable));
        assert!(!retained_path.exists(), "store deletion completed first");
        assert!(
            persistence
                .local_store_status()
                .await
                .expect("locator remains")
        );
        persistence
            .remove_local_store()
            .await
            .expect("retry removes the remaining locator");
        assert!(
            !persistence
                .local_store_status()
                .await
                .expect("locator removed")
        );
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
