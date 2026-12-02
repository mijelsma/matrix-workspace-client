use std::{future::Future, pin::Pin, rc::Rc};

use matrix_sdk::authentication::matrix::MatrixSession;
use serde::{Deserialize, Serialize};
use zeroize::{Zeroize as _, Zeroizing};

use crate::session_store_identity::{
    account_id, generate_store_material, is_sha256_id, is_store_id,
};

const RECORD_VERSION: u8 = 1;
const STORE_LOCATOR_VERSION: u8 = 1;
const SESSION_STORAGE_KEY: &str = "matrix-workspace-client.session.v1";
const STORE_LOCATOR_STORAGE_KEY: &str = "matrix-workspace-client.retained-store.v1";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum BrowserSessionPersistenceError {
    Unavailable,
    Corrupt,
}

trait BrowserSessionStorage {
    fn load(&self, key: &str) -> Result<Option<String>, BrowserSessionPersistenceError>;
    fn save(&self, key: &str, value: &str) -> Result<(), BrowserSessionPersistenceError>;
    fn remove(&self, key: &str) -> Result<(), BrowserSessionPersistenceError>;
}

type BrowserDatabaseDeletionFuture =
    Pin<Box<dyn Future<Output = Result<(), BrowserSessionPersistenceError>>>>;

trait BrowserDatabaseDeleter {
    fn delete(&self, name: String) -> BrowserDatabaseDeletionFuture;
}

#[derive(Clone)]
pub(crate) struct BrowserSessionPersistence {
    storage: Rc<dyn BrowserSessionStorage>,
    database_deleter: Rc<dyn BrowserDatabaseDeleter>,
}

impl BrowserSessionPersistence {
    #[cfg(target_family = "wasm")]
    pub(crate) fn system() -> Result<Self, BrowserSessionPersistenceError> {
        let window = web_sys::window().ok_or(BrowserSessionPersistenceError::Unavailable)?;
        let storage = window
            .local_storage()
            .map_err(|_| BrowserSessionPersistenceError::Unavailable)?
            .ok_or(BrowserSessionPersistenceError::Unavailable)?;
        let database_factory = window
            .indexed_db()
            .map_err(|_| BrowserSessionPersistenceError::Unavailable)?
            .ok_or(BrowserSessionPersistenceError::Unavailable)?;
        Ok(Self::new(
            Rc::new(OriginSessionStorage(storage)),
            Rc::new(OriginDatabaseDeleter(database_factory)),
        ))
    }

    fn new(
        storage: Rc<dyn BrowserSessionStorage>,
        database_deleter: Rc<dyn BrowserDatabaseDeleter>,
    ) -> Self {
        Self {
            storage,
            database_deleter,
        }
    }

    pub(crate) fn load(
        &self,
    ) -> Result<Option<BrowserSessionRecord>, BrowserSessionPersistenceError> {
        let Some(serialized) = self.storage.load(SESSION_STORAGE_KEY)? else {
            return Ok(None);
        };
        let serialized = Zeroizing::new(serialized);
        let record: BrowserSessionRecord = serde_json::from_str(&serialized)
            .map_err(|_| BrowserSessionPersistenceError::Corrupt)?;
        record.validate()?;
        Ok(Some(record))
    }

    pub(crate) fn save(
        &self,
        record: &BrowserSessionRecord,
    ) -> Result<(), BrowserSessionPersistenceError> {
        let serialized = Zeroizing::new(
            serde_json::to_string(record).map_err(|_| BrowserSessionPersistenceError::Corrupt)?,
        );
        self.storage.save(SESSION_STORAGE_KEY, &serialized)
    }

    pub(crate) fn remove_credentials(&self) -> Result<(), BrowserSessionPersistenceError> {
        self.storage.remove(SESSION_STORAGE_KEY)
    }

    pub(crate) fn retain_store(
        &self,
        record: &BrowserSessionRecord,
    ) -> Result<(), BrowserSessionPersistenceError> {
        record.validate()?;
        let serialized = serde_json::to_string(&BrowserStoreLocator::from(record))
            .map_err(|_| BrowserSessionPersistenceError::Corrupt)?;
        self.storage.save(STORE_LOCATOR_STORAGE_KEY, &serialized)
    }

    pub(crate) fn local_store_status(&self) -> Result<bool, BrowserSessionPersistenceError> {
        self.load_store_locator().map(|locator| locator.is_some())
    }

    pub(crate) async fn remove_local_store(&self) -> Result<(), BrowserSessionPersistenceError> {
        let Some(locator) = self.load_store_locator()? else {
            return Ok(());
        };
        for database_name in locator.database_names()? {
            self.database_deleter.delete(database_name).await?;
        }
        self.storage.remove(STORE_LOCATOR_STORAGE_KEY)
    }

    fn load_store_locator(
        &self,
    ) -> Result<Option<BrowserStoreLocator>, BrowserSessionPersistenceError> {
        let Some(serialized) = self.storage.load(STORE_LOCATOR_STORAGE_KEY)? else {
            return Ok(None);
        };
        let locator: BrowserStoreLocator = serde_json::from_str(&serialized)
            .map_err(|_| BrowserSessionPersistenceError::Corrupt)?;
        locator.validate()?;
        Ok(Some(locator))
    }

    pub(crate) fn record_for(
        &self,
        homeserver: String,
        session: MatrixSession,
        existing: Option<BrowserSessionRecord>,
    ) -> Result<BrowserSessionRecord, BrowserSessionPersistenceError> {
        let account_id = account_id(&homeserver, session.meta.user_id.as_str());
        if let Some(mut existing) = existing.filter(|record| record.account_id == account_id) {
            existing.clear_session_tokens();
            existing.homeserver = homeserver;
            existing.session = session;
            return Ok(existing);
        }

        let (store_suffix, store_passphrase) =
            generate_store_material().map_err(|_| BrowserSessionPersistenceError::Unavailable)?;
        Ok(BrowserSessionRecord {
            version: RECORD_VERSION,
            account_id: account_id.clone(),
            homeserver,
            store_id: format!("{account_id}-{store_suffix}"),
            store_passphrase,
            session,
        })
    }
}

#[derive(Deserialize, Serialize)]
pub(crate) struct BrowserSessionRecord {
    version: u8,
    account_id: String,
    homeserver: String,
    store_id: String,
    store_passphrase: String,
    session: MatrixSession,
}

impl BrowserSessionRecord {
    pub(crate) fn homeserver(&self) -> &str {
        &self.homeserver
    }

    pub(crate) fn store_id(&self) -> &str {
        &self.store_id
    }

    pub(crate) fn account_id(&self) -> &str {
        &self.account_id
    }

    pub(crate) fn store_passphrase(&self) -> &str {
        &self.store_passphrase
    }

    pub(crate) fn session(&self) -> &MatrixSession {
        &self.session
    }

    fn validate(&self) -> Result<(), BrowserSessionPersistenceError> {
        let expected_account = account_id(&self.homeserver, self.session.meta.user_id.as_str());
        let valid_passphrase = self.store_passphrase.len() == 64
            && self
                .store_passphrase
                .bytes()
                .all(|byte| byte.is_ascii_hexdigit());
        if self.version != RECORD_VERSION
            || !is_sha256_id(&self.account_id)
            || self.account_id != expected_account
            || !is_store_id(&self.store_id, &self.account_id)
            || !valid_passphrase
            || self.homeserver.trim().is_empty()
        {
            return Err(BrowserSessionPersistenceError::Corrupt);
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

impl Drop for BrowserSessionRecord {
    fn drop(&mut self) {
        self.store_passphrase.zeroize();
        self.clear_session_tokens();
    }
}

#[derive(Deserialize, Serialize)]
struct BrowserStoreLocator {
    version: u8,
    account_id: String,
    store_id: String,
}

impl BrowserStoreLocator {
    fn validate(&self) -> Result<(), BrowserSessionPersistenceError> {
        if self.version == STORE_LOCATOR_VERSION
            && is_sha256_id(&self.account_id)
            && is_store_id(&self.store_id, &self.account_id)
        {
            Ok(())
        } else {
            Err(BrowserSessionPersistenceError::Corrupt)
        }
    }

    fn database_names(&self) -> Result<[String; 6], BrowserSessionPersistenceError> {
        self.validate()?;
        // Matrix SDK 0.20 has no public production deletion API. Keep its exact
        // IndexedDB naming scheme centralized here and reverify it on SDK updates.
        Ok([
            self.store_id.clone(),
            format!("{}::matrix-sdk-state", self.store_id),
            format!("{}::matrix-sdk-crypto-meta", self.store_id),
            format!("{}::matrix-sdk-crypto", self.store_id),
            format!("{}::event_cache", self.store_id),
            format!("{}::media", self.store_id),
        ])
    }
}

impl From<&BrowserSessionRecord> for BrowserStoreLocator {
    fn from(record: &BrowserSessionRecord) -> Self {
        Self {
            version: STORE_LOCATOR_VERSION,
            account_id: record.account_id().into(),
            store_id: record.store_id().into(),
        }
    }
}

#[cfg(target_family = "wasm")]
struct OriginDatabaseDeleter(web_sys::IdbFactory);

#[cfg(target_family = "wasm")]
struct OriginDatabaseDeletionCallbacks {
    request: web_sys::IdbOpenDbRequest,
    _on_success: wasm_bindgen::closure::Closure<dyn FnMut()>,
    _on_error: wasm_bindgen::closure::Closure<dyn FnMut()>,
    _on_blocked: wasm_bindgen::closure::Closure<dyn FnMut()>,
}

#[cfg(target_family = "wasm")]
impl Drop for OriginDatabaseDeletionCallbacks {
    fn drop(&mut self) {
        // A GPUI task may be cancelled when its view closes. Detaching the JS
        // handlers before their Rust closures are dropped prevents a later
        // IndexedDB event from calling a released WASM closure.
        self.request.set_onsuccess(None);
        self.request.set_onerror(None);
        self.request.set_onblocked(None);
    }
}

#[cfg(target_family = "wasm")]
impl BrowserDatabaseDeleter for OriginDatabaseDeleter {
    fn delete(&self, name: String) -> BrowserDatabaseDeletionFuture {
        use std::{cell::RefCell, rc::Rc};

        use futures_channel::oneshot;
        use wasm_bindgen::{JsCast as _, closure::Closure};

        let factory = self.0.clone();
        Box::pin(async move {
            let request = factory
                .delete_database(&name)
                .map_err(|_| BrowserSessionPersistenceError::Unavailable)?;
            let (sender, receiver) = oneshot::channel();
            let sender = Rc::new(RefCell::new(Some(sender)));

            let success_sender = sender.clone();
            let on_success = Closure::<dyn FnMut()>::new(move || {
                if let Some(sender) = success_sender.borrow_mut().take() {
                    let _ = sender.send(Ok(()));
                }
            });
            let error_sender = sender;
            let on_error = Closure::<dyn FnMut()>::new(move || {
                if let Some(sender) = error_sender.borrow_mut().take() {
                    let _ = sender.send(Err(BrowserSessionPersistenceError::Unavailable));
                }
            });
            // A blocked request is still live and cannot be cancelled. Waiting
            // for its eventual success/error avoids reporting a false result or
            // starting a second deletion while another tab holds the database.
            let on_blocked = Closure::<dyn FnMut()>::new(|| {});

            request.set_onsuccess(Some(on_success.as_ref().unchecked_ref()));
            request.set_onerror(Some(on_error.as_ref().unchecked_ref()));
            request.set_onblocked(Some(on_blocked.as_ref().unchecked_ref()));
            let _callbacks = OriginDatabaseDeletionCallbacks {
                request,
                _on_success: on_success,
                _on_error: on_error,
                _on_blocked: on_blocked,
            };
            receiver
                .await
                .map_err(|_| BrowserSessionPersistenceError::Unavailable)?
        })
    }
}

#[cfg(target_family = "wasm")]
struct OriginSessionStorage(web_sys::Storage);

#[cfg(target_family = "wasm")]
impl BrowserSessionStorage for OriginSessionStorage {
    fn load(&self, key: &str) -> Result<Option<String>, BrowserSessionPersistenceError> {
        self.0
            .get_item(key)
            .map_err(|_| BrowserSessionPersistenceError::Unavailable)
    }

    fn save(&self, key: &str, value: &str) -> Result<(), BrowserSessionPersistenceError> {
        self.0
            .set_item(key, value)
            .map_err(|_| BrowserSessionPersistenceError::Unavailable)
    }

    fn remove(&self, key: &str) -> Result<(), BrowserSessionPersistenceError> {
        self.0
            .remove_item(key)
            .map_err(|_| BrowserSessionPersistenceError::Unavailable)
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, collections::HashMap, rc::Rc};

    use matrix_sdk::{SessionMeta, SessionTokens};

    use super::*;

    #[test]
    fn persists_and_reuses_one_accounts_store() {
        let storage = Rc::new(MemoryStorage::default());
        let persistence =
            BrowserSessionPersistence::new(storage, Rc::new(MemoryDatabaseDeleter::default()));
        let first = persistence
            .record_for(
                "https://matrix.example.org".into(),
                session("@alice:example.org", "ALICEDEVICE"),
                None,
            )
            .expect("create browser record");
        let first_store = first.store_id().to_owned();
        persistence.save(&first).expect("save browser record");
        let loaded = persistence
            .load()
            .expect("load browser record")
            .expect("saved browser record should exist");
        let updated = persistence
            .record_for(
                "https://matrix.example.org".into(),
                session("@alice:example.org", "ALICEDEVICE"),
                Some(loaded),
            )
            .expect("update browser record");

        assert_eq!(updated.store_id(), first_store);
        assert_eq!(updated.homeserver(), "https://matrix.example.org");
        assert_eq!(updated.store_passphrase().len(), 64);
        assert_eq!(
            updated.session().meta.user_id.as_str(),
            "@alice:example.org"
        );
        persistence
            .remove_credentials()
            .expect("remove browser credentials");
        assert!(
            persistence
                .load()
                .expect("storage remains available")
                .is_none()
        );
    }

    #[test]
    fn separates_a_replacement_account_store() {
        let persistence = BrowserSessionPersistence::new(
            Rc::new(MemoryStorage::default()),
            Rc::new(MemoryDatabaseDeleter::default()),
        );
        let first = persistence
            .record_for(
                "https://matrix.example.org".into(),
                session("@alice:example.org", "ALICEDEVICE"),
                None,
            )
            .expect("create first browser record");
        let first_store = first.store_id().to_owned();
        let replacement = persistence
            .record_for(
                "https://matrix.example.org".into(),
                session("@bob:example.org", "BOBDEVICE"),
                Some(first),
            )
            .expect("create replacement browser record");

        assert_ne!(replacement.store_id(), first_store);
    }

    #[test]
    fn reports_missing_corrupt_and_unavailable_storage_safely() {
        let storage = Rc::new(MemoryStorage::default());
        let persistence = BrowserSessionPersistence::new(
            storage.clone(),
            Rc::new(MemoryDatabaseDeleter::default()),
        );
        assert!(
            persistence
                .load()
                .expect("empty storage is available")
                .is_none()
        );

        storage
            .save(SESSION_STORAGE_KEY, "not a session record")
            .expect("write corrupt session record");
        assert!(matches!(
            persistence.load(),
            Err(BrowserSessionPersistenceError::Corrupt)
        ));

        let unavailable = BrowserSessionPersistence::new(
            Rc::new(UnavailableStorage),
            Rc::new(MemoryDatabaseDeleter::default()),
        );
        assert!(matches!(
            unavailable.load(),
            Err(BrowserSessionPersistenceError::Unavailable)
        ));
    }

    #[test]
    fn rejects_a_store_identity_for_another_session() {
        let storage = Rc::new(MemoryStorage::default());
        let persistence =
            BrowserSessionPersistence::new(storage, Rc::new(MemoryDatabaseDeleter::default()));
        let mut record = persistence
            .record_for(
                "https://matrix.example.org".into(),
                session("@alice:example.org", "ALICEDEVICE"),
                None,
            )
            .expect("create browser record");
        record.session = session("@bob:example.org", "BOBDEVICE");
        persistence.save(&record).expect("serialize corrupt record");

        assert!(matches!(
            persistence.load(),
            Err(BrowserSessionPersistenceError::Corrupt)
        ));
    }

    #[tokio::test]
    async fn removes_only_the_validated_sdk_database_names() {
        let storage = Rc::new(MemoryStorage::default());
        let database_deleter = Rc::new(MemoryDatabaseDeleter::default());
        let persistence = BrowserSessionPersistence::new(storage, database_deleter.clone());
        let record = persistence
            .record_for(
                "https://matrix.example.org".into(),
                session("@alice:example.org", "ALICEDEVICE"),
                None,
            )
            .expect("create browser record");
        let expected_names = BrowserStoreLocator::from(&record)
            .database_names()
            .expect("valid SDK database names");
        persistence
            .retain_store(&record)
            .expect("retain browser store locator");

        assert!(persistence.local_store_status().expect("read locator"));
        persistence
            .remove_local_store()
            .await
            .expect("delete validated browser databases");

        assert_eq!(&*database_deleter.deleted.borrow(), &expected_names);
        assert!(!persistence.local_store_status().expect("locator removed"));
    }

    #[tokio::test]
    async fn missing_browser_store_is_an_idempotent_success() {
        let database_deleter = Rc::new(MemoryDatabaseDeleter::default());
        let persistence = BrowserSessionPersistence::new(
            Rc::new(MemoryStorage::default()),
            database_deleter.clone(),
        );

        persistence
            .remove_local_store()
            .await
            .expect("missing locator should already be removed");

        assert!(database_deleter.deleted.borrow().is_empty());
    }

    #[tokio::test]
    async fn corrupt_browser_locator_never_selects_a_database() {
        let storage = Rc::new(MemoryStorage::default());
        storage
            .save(
                STORE_LOCATOR_STORAGE_KEY,
                r#"{"version":1,"account_id":"invalid","store_id":"other-database"}"#,
            )
            .expect("write corrupt locator");
        let database_deleter = Rc::new(MemoryDatabaseDeleter::default());
        let persistence = BrowserSessionPersistence::new(storage, database_deleter.clone());

        assert_eq!(
            persistence.remove_local_store().await,
            Err(BrowserSessionPersistenceError::Corrupt),
        );
        assert!(database_deleter.deleted.borrow().is_empty());
    }

    #[tokio::test]
    async fn retains_browser_locator_after_partial_failure_and_retries() {
        let storage = Rc::new(MemoryStorage::default());
        let database_deleter = Rc::new(MemoryDatabaseDeleter::default());
        let persistence = BrowserSessionPersistence::new(storage, database_deleter.clone());
        let record = persistence
            .record_for(
                "https://matrix.example.org".into(),
                session("@alice:example.org", "ALICEDEVICE"),
                None,
            )
            .expect("create browser record");
        let database_names = BrowserStoreLocator::from(&record)
            .database_names()
            .expect("valid SDK database names");
        database_deleter
            .fail_once_at
            .replace(Some(database_names[2].clone()));
        persistence
            .retain_store(&record)
            .expect("retain browser store locator");

        assert_eq!(
            persistence.remove_local_store().await,
            Err(BrowserSessionPersistenceError::Unavailable),
        );
        assert!(persistence.local_store_status().expect("locator retained"));
        persistence
            .remove_local_store()
            .await
            .expect("retry remaining browser databases");

        assert!(!persistence.local_store_status().expect("locator removed"));
        assert_eq!(
            database_deleter
                .deleted
                .borrow()
                .iter()
                .filter(|name| *name == &database_names[2])
                .count(),
            2,
        );
    }

    #[derive(Default)]
    struct MemoryStorage {
        values: RefCell<HashMap<String, String>>,
    }

    impl BrowserSessionStorage for MemoryStorage {
        fn load(&self, key: &str) -> Result<Option<String>, BrowserSessionPersistenceError> {
            Ok(self.values.borrow().get(key).cloned())
        }

        fn save(&self, key: &str, value: &str) -> Result<(), BrowserSessionPersistenceError> {
            self.values.borrow_mut().insert(key.into(), value.into());
            Ok(())
        }

        fn remove(&self, key: &str) -> Result<(), BrowserSessionPersistenceError> {
            self.values.borrow_mut().remove(key);
            Ok(())
        }
    }

    #[derive(Default)]
    struct MemoryDatabaseDeleter {
        deleted: RefCell<Vec<String>>,
        fail_once_at: RefCell<Option<String>>,
    }

    impl BrowserDatabaseDeleter for MemoryDatabaseDeleter {
        fn delete(&self, name: String) -> BrowserDatabaseDeletionFuture {
            self.deleted.borrow_mut().push(name.clone());
            let should_fail = self.fail_once_at.borrow().as_ref() == Some(&name);
            if should_fail {
                self.fail_once_at.take();
            }
            Box::pin(async move {
                if should_fail {
                    Err(BrowserSessionPersistenceError::Unavailable)
                } else {
                    Ok(())
                }
            })
        }
    }

    struct UnavailableStorage;

    impl BrowserSessionStorage for UnavailableStorage {
        fn load(&self, _: &str) -> Result<Option<String>, BrowserSessionPersistenceError> {
            Err(BrowserSessionPersistenceError::Unavailable)
        }

        fn save(&self, _: &str, _: &str) -> Result<(), BrowserSessionPersistenceError> {
            Err(BrowserSessionPersistenceError::Unavailable)
        }

        fn remove(&self, _: &str) -> Result<(), BrowserSessionPersistenceError> {
            Err(BrowserSessionPersistenceError::Unavailable)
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
