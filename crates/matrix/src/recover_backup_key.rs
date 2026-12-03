use std::io::Write;

use matrix_sdk::{
    Client, HttpError,
    ruma::{
        RoomId,
        api::{
            client::backup::{get_backup_keys_for_room, get_latest_backup_info},
            error::ErrorKind,
        },
        events::{
            EventContentFromType, GlobalAccountDataEventType,
            secret::request::SecretName,
            secret_storage::{
                key::{SecretStorageEncryptionAlgorithm, SecretStorageKeyEventContent},
                secret::SecretEventContent,
            },
        },
    },
};
use matrix_sdk_crypto::{
    encrypt_room_key_export,
    olm::ExportedRoomKey,
    secret_storage::{AesHmacSha2EncryptedData, DecodeError, SecretStorageKey},
    store::types::BackupDecryptionKey,
    types::RoomKeyBackupInfo,
};
use matrix_workspace_core::HistoryRecoveryError;
use tempfile::NamedTempFile;
use zeroize::Zeroizing;

/// The backup key and the secret-storage key have the same Base58 format.
/// Verify the recovered backup key against the current backup before use.
pub(crate) async fn recover_backup_key(
    client: &Client,
    room_id: &RoomId,
    input: &str,
) -> Result<bool, HistoryRecoveryError> {
    let latest = client
        .send(get_latest_backup_info::v3::Request::new())
        .await
        .map_err(|error| map_download_error(error, HistoryRecoveryError::BackupUnavailable))?;
    let info = latest
        .algorithm
        .deserialize_as()
        .map_err(|_| HistoryRecoveryError::BackupUnavailable)?;
    let key = match BackupDecryptionKey::from_base58(input) {
        Ok(key) if key.backup_key_matches(&info) => key,
        _ => {
            let Some(key) = find_wrapped_backup_key(client, input, &info).await? else {
                return Ok(false);
            };
            key
        }
    };

    let response = client
        .send(get_backup_keys_for_room::v3::Request::new(
            latest.version,
            room_id.to_owned(),
        ))
        .await
        .map_err(|error| map_download_error(error, HistoryRecoveryError::RoomKeysUnavailable))?;
    let room_id = room_id.to_owned();
    // The Rust SDK accepts room-key exports through a file import API. Keep
    // only ciphertext in the private temporary file and the one-time password
    // in memory. An in-memory backup import API can replace this translation.
    let (file, password) = tokio::task::spawn_blocking(move || {
        let keys: Vec<_> = response
            .sessions
            .into_iter()
            .filter_map(|(id, entry)| {
                let session_data = entry.deserialize().ok()?.session_data;
                let decrypted = key.decrypt_session_data(session_data).ok()?;
                Some(ExportedRoomKey::from_backed_up_room_key(
                    room_id.clone(),
                    id,
                    decrypted,
                ))
            })
            .collect();
        if keys.is_empty() {
            return Err(HistoryRecoveryError::RoomKeysUnavailable);
        }
        let mut random = Zeroizing::new([0u8; 32]);
        getrandom::fill(random.as_mut()).map_err(|_| HistoryRecoveryError::RequestFailed)?;
        let password = Zeroizing::new(hex::encode(random.as_ref()));
        let encrypted = encrypt_room_key_export(&keys, &password, 500_000)
            .map_err(|_| HistoryRecoveryError::RequestFailed)?;
        let mut file = NamedTempFile::new().map_err(|_| HistoryRecoveryError::RequestFailed)?;
        file.write_all(encrypted.as_bytes())
            .map_err(|_| HistoryRecoveryError::RequestFailed)?;
        Ok((file, password))
    })
    .await
    .map_err(|_| HistoryRecoveryError::RequestFailed)??;
    client
        .encryption()
        .import_room_keys(file.path().to_owned(), &password)
        .await
        .map_err(|_| HistoryRecoveryError::RequestFailed)?;
    Ok(true)
}

async fn find_wrapped_backup_key(
    client: &Client,
    input: &str,
    info: &RoomKeyBackupInfo,
) -> Result<Option<BackupDecryptionKey>, HistoryRecoveryError> {
    let secret_name = SecretName::RecoveryKey;
    let account = client.account();
    let content = account
        .fetch_account_data(secret_name.clone().into())
        .await
        .map_err(|_| HistoryRecoveryError::RequestFailed)?;
    let Some(secret) =
        content.and_then(|raw| raw.deserialize_as_unchecked::<SecretEventContent>().ok())
    else {
        return Ok(None);
    };

    // The default key only selects a key for new secrets. The existing backup
    // may still be wrapped by keys from before the default changed.
    let mut stale_key_found = false;
    for (key_id, encrypted) in secret.encrypted {
        let event_type = GlobalAccountDataEventType::SecretStorageKey(key_id);
        let metadata = account
            .fetch_account_data(event_type.clone())
            .await
            .map_err(|_| HistoryRecoveryError::RequestFailed)?;
        let Some(metadata) = metadata.and_then(|raw| {
            SecretStorageKeyEventContent::from_parts(&event_type.to_string(), raw.json()).ok()
        }) else {
            continue;
        };
        let Ok(payload) = encrypted.deserialize_as() else {
            continue;
        };
        let Some(backup_key) = decrypt_wrapped_backup_key(input, metadata, &payload) else {
            continue;
        };
        if backup_key.backup_key_matches(info) {
            return Ok(Some(backup_key));
        }
        stale_key_found = true;
    }
    if stale_key_found {
        return Err(HistoryRecoveryError::BackupKeyMismatch);
    }
    Ok(None)
}

fn decrypt_wrapped_backup_key(
    input: &str,
    mut metadata: SecretStorageKeyEventContent,
    payload: &AesHmacSha2EncryptedData,
) -> Option<BackupDecryptionKey> {
    let key = match SecretStorageKey::from_account_data(input, metadata.clone()) {
        Ok(key) => key,
        Err(DecodeError::Mac(_)) => {
            // A stale optional check can disagree with the actual backup secret.
            // Only try a valid raw key here. The SDK still authenticates the
            // ciphertext below and the caller verifies the current backup key.
            let SecretStorageEncryptionAlgorithm::V1AesHmacSha2(check) = &mut metadata.algorithm
            else {
                return None;
            };
            check.iv = None;
            check.mac = None;
            metadata.passphrase = None;
            SecretStorageKey::from_account_data(input, metadata).ok()?
        }
        Err(_) => return None,
    };
    let decoded = Zeroizing::new(key.decrypt(payload, &SecretName::RecoveryKey).ok()?);
    BackupDecryptionKey::from_base64(std::str::from_utf8(&decoded).ok()?).ok()
}

fn map_download_error(error: HttpError, absent: HistoryRecoveryError) -> HistoryRecoveryError {
    if matches!(error.client_api_error_kind(), Some(ErrorKind::NotFound)) {
        absent
    } else {
        HistoryRecoveryError::RequestFailed
    }
}
