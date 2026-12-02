use std::rc::Rc;

use matrix_sdk::authentication::matrix::MatrixSession;
use serde::{Deserialize, Serialize};
use zeroize::{Zeroize as _, Zeroizing};

use crate::session_store_identity::{
    account_id, generate_store_material, is_sha256_id, is_store_id,
};

const RECORD_VERSION: u8 = 1;
#[cfg(target_family = "wasm")]
const STORAGE_KEY: &str = "matrix-workspace-client.session.v1";

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum BrowserSessionPersistenceError {
    Unavailable,
    Corrupt,
}

trait BrowserSessionStorage {
    fn load(&self) -> Result<Option<String>, BrowserSessionPersistenceError>;
    fn save(&self, value: &str) -> Result<(), BrowserSessionPersistenceError>;
    fn remove(&self) -> Result<(), BrowserSessionPersistenceError>;
}

#[derive(Clone)]
pub(crate) struct BrowserSessionPersistence {
    storage: Rc<dyn BrowserSessionStorage>,
}

impl BrowserSessionPersistence {
    #[cfg(target_family = "wasm")]
    pub(crate) fn system() -> Result<Self, BrowserSessionPersistenceError> {
        let window = web_sys::window().ok_or(BrowserSessionPersistenceError::Unavailable)?;
        let storage = window
            .local_storage()
            .map_err(|_| BrowserSessionPersistenceError::Unavailable)?
            .ok_or(BrowserSessionPersistenceError::Unavailable)?;
        Ok(Self::new(Rc::new(OriginSessionStorage(storage))))
    }

    fn new(storage: Rc<dyn BrowserSessionStorage>) -> Self {
        Self { storage }
    }

    pub(crate) fn load(
        &self,
    ) -> Result<Option<BrowserSessionRecord>, BrowserSessionPersistenceError> {
        let Some(serialized) = self.storage.load()? else {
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
        self.storage.save(&serialized)
    }

    pub(crate) fn remove_credentials(&self) -> Result<(), BrowserSessionPersistenceError> {
        self.storage.remove()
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

#[cfg(target_family = "wasm")]
struct OriginSessionStorage(web_sys::Storage);

#[cfg(target_family = "wasm")]
impl BrowserSessionStorage for OriginSessionStorage {
    fn load(&self) -> Result<Option<String>, BrowserSessionPersistenceError> {
        self.0
            .get_item(STORAGE_KEY)
            .map_err(|_| BrowserSessionPersistenceError::Unavailable)
    }

    fn save(&self, value: &str) -> Result<(), BrowserSessionPersistenceError> {
        self.0
            .set_item(STORAGE_KEY, value)
            .map_err(|_| BrowserSessionPersistenceError::Unavailable)
    }

    fn remove(&self) -> Result<(), BrowserSessionPersistenceError> {
        self.0
            .remove_item(STORAGE_KEY)
            .map_err(|_| BrowserSessionPersistenceError::Unavailable)
    }
}

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, rc::Rc};

    use matrix_sdk::{SessionMeta, SessionTokens};

    use super::*;

    #[test]
    fn persists_and_reuses_one_accounts_store() {
        let storage = Rc::new(MemoryStorage::default());
        let persistence = BrowserSessionPersistence::new(storage);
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
        let persistence = BrowserSessionPersistence::new(Rc::new(MemoryStorage::default()));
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
        let persistence = BrowserSessionPersistence::new(storage.clone());
        assert!(
            persistence
                .load()
                .expect("empty storage is available")
                .is_none()
        );

        storage.value.replace(Some("not a session record".into()));
        assert!(matches!(
            persistence.load(),
            Err(BrowserSessionPersistenceError::Corrupt)
        ));

        let unavailable = BrowserSessionPersistence::new(Rc::new(UnavailableStorage));
        assert!(matches!(
            unavailable.load(),
            Err(BrowserSessionPersistenceError::Unavailable)
        ));
    }

    #[test]
    fn rejects_a_store_identity_for_another_session() {
        let storage = Rc::new(MemoryStorage::default());
        let persistence = BrowserSessionPersistence::new(storage);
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

    #[derive(Default)]
    struct MemoryStorage {
        value: RefCell<Option<String>>,
    }

    impl BrowserSessionStorage for MemoryStorage {
        fn load(&self) -> Result<Option<String>, BrowserSessionPersistenceError> {
            Ok(self.value.borrow().clone())
        }

        fn save(&self, value: &str) -> Result<(), BrowserSessionPersistenceError> {
            self.value.replace(Some(value.into()));
            Ok(())
        }

        fn remove(&self) -> Result<(), BrowserSessionPersistenceError> {
            self.value.replace(None);
            Ok(())
        }
    }

    struct UnavailableStorage;

    impl BrowserSessionStorage for UnavailableStorage {
        fn load(&self) -> Result<Option<String>, BrowserSessionPersistenceError> {
            Err(BrowserSessionPersistenceError::Unavailable)
        }

        fn save(&self, _: &str) -> Result<(), BrowserSessionPersistenceError> {
            Err(BrowserSessionPersistenceError::Unavailable)
        }

        fn remove(&self) -> Result<(), BrowserSessionPersistenceError> {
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
