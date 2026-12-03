use std::future::Future;

use matrix_sdk::{
    Client,
    encryption::secret_storage::SecretStorageError,
    ruma::{
        OwnedRoomId,
        api::{client::backup::get_latest_backup_info, error::ErrorKind},
        events::secret::request::SecretName,
    },
};
use matrix_sdk_crypto::{
    secret_storage::DecodeError, store::types::BackupDecryptionKey, types::RoomKeyBackupInfo,
};
use matrix_workspace_core::{HistoryRecoveryError, HistoryRecoveryOutcome, HistoryRecoveryRequest};
use zeroize::Zeroizing;

pub(crate) async fn recover_account_history(
    client: Client,
    request: HistoryRecoveryRequest,
) -> Result<HistoryRecoveryOutcome, HistoryRecoveryError> {
    let key = request.into_key();
    let latest = client
        .send(get_latest_backup_info::v3::Request::new())
        .await
        .map_err(|error| {
            if matches!(error.client_api_error_kind(), Some(ErrorKind::NotFound)) {
                HistoryRecoveryError::BackupUnavailable
            } else {
                HistoryRecoveryError::RequestFailed
            }
        })?;
    let info: RoomKeyBackupInfo = latest
        .algorithm
        .deserialize_as()
        .map_err(|_| HistoryRecoveryError::BackupUnavailable)?;
    let encryption = client.encryption();
    let store = match encryption
        .secret_storage()
        .open_secret_store(key.trim())
        .await
    {
        Ok(store) => store,
        Err(error) => {
            #[cfg(not(target_family = "wasm"))]
            if matches!(
                error,
                SecretStorageError::SecretStorageKey(DecodeError::Mac(_))
                    | SecretStorageError::MissingKeyInfo { .. }
            ) && let Some(backup_key) =
                crate::recover_backup_key::resolve_backup_key(&client, key.trim(), &info).await?
            {
                drop(key);
                return restore_native_backup(&client, latest.version, backup_key).await;
            }
            return Err(secret_storage_error(error));
        }
    };
    drop(key);
    // A configured SDK backup can already be enabled. Check the key entered
    // for this attempt against the current backup before using that SDK state.
    let encoded = store
        .get_secret(SecretName::RecoveryKey)
        .await
        .map_err(secret_storage_error)?
        .map(Zeroizing::new)
        .ok_or(HistoryRecoveryError::BackupUnavailable)?;
    let backup_key = BackupDecryptionKey::from_base64(&encoded)
        .map_err(|_| HistoryRecoveryError::BackupUnavailable)?;
    if !backup_key.backup_key_matches(&info) {
        return Err(HistoryRecoveryError::BackupKeyMismatch);
    }
    drop(encoded);

    #[cfg(not(target_family = "wasm"))]
    return restore_native_backup(&client, latest.version, backup_key).await;

    // The pinned SDK only exposes its room-key file import on native targets.
    // Keep the existing browser secret-storage import while #127 adds parity.
    #[cfg(target_family = "wasm")]
    {
        store.import_secrets().await.map_err(secret_storage_error)?;
        let backups = encryption.backups();
        if !backups.are_enabled().await {
            return Err(HistoryRecoveryError::BackupUnavailable);
        }
        restore_joined_rooms(&client, move |room_id| {
            let backups = backups.clone();
            async move {
                backups
                    .download_room_keys_for_room(&room_id)
                    .await
                    .map_err(|error| {
                        if error
                            .as_client_api_error()
                            .is_some_and(|error| error.status_code.as_u16() == 404)
                        {
                            HistoryRecoveryError::RoomKeysUnavailable
                        } else {
                            HistoryRecoveryError::RequestFailed
                        }
                    })
            }
        })
        .await
    }
}

#[cfg(not(target_family = "wasm"))]
async fn restore_native_backup(
    client: &Client,
    version: String,
    key: BackupDecryptionKey,
) -> Result<HistoryRecoveryOutcome, HistoryRecoveryError> {
    restore_joined_rooms(client, |room_id| {
        let version = version.clone();
        let key = key.clone();
        let client = client.clone();
        async move {
            crate::recover_backup_key::import_backup_room(&client, &room_id, &version, key).await
        }
    })
    .await
}

async fn restore_joined_rooms<F>(
    client: &Client,
    mut restore: impl FnMut(OwnedRoomId) -> F,
) -> Result<HistoryRecoveryOutcome, HistoryRecoveryError>
where
    F: Future<Output = Result<(), HistoryRecoveryError>>,
{
    let mut restored = false;
    let mut missing = false;
    let mut failed = false;
    // The backup's all-rooms endpoint is unpaginated. Keep the download bounded
    // to one joined conversation at a time and preserve any successful imports.
    for room in client.joined_rooms().into_iter().filter(|room| {
        let encryption = room.encryption_state();
        !room.is_space() && (encryption.is_encrypted() || encryption.is_unknown())
    }) {
        match restore(room.room_id().to_owned()).await {
            Ok(()) => restored = true,
            Err(HistoryRecoveryError::RoomKeysUnavailable) => missing = true,
            Err(_) => failed = true,
        }
    }
    if restored {
        Ok(if missing || failed {
            HistoryRecoveryOutcome::Partial
        } else {
            HistoryRecoveryOutcome::Finished
        })
    } else if failed {
        Err(HistoryRecoveryError::RequestFailed)
    } else {
        Err(HistoryRecoveryError::RoomKeysUnavailable)
    }
}

fn secret_storage_error(error: SecretStorageError) -> HistoryRecoveryError {
    match error {
        SecretStorageError::SecretStorageKey(DecodeError::Mac(_)) => {
            HistoryRecoveryError::KeyMismatch
        }
        SecretStorageError::SecretStorageKey(
            DecodeError::Base58(_)
            | DecodeError::KeyLength(..)
            | DecodeError::Prefix(..)
            | DecodeError::Parity(..),
        ) => HistoryRecoveryError::MalformedKey,
        SecretStorageError::InconsistentBackupDecryptionKey => {
            HistoryRecoveryError::BackupKeyMismatch
        }
        SecretStorageError::MissingKeyInfo { .. }
        | SecretStorageError::MissingOrInvalidBackupDecryptionKey
        | SecretStorageError::SecretStorageKey(_)
        | SecretStorageError::Decryption(_)
        | SecretStorageError::Json(_) => HistoryRecoveryError::BackupUnavailable,
        _ => HistoryRecoveryError::RequestFailed,
    }
}

#[cfg(test)]
mod tests {
    use matrix_sdk_crypto::secret_storage::SecretStorageKey;
    use zeroize::Zeroizing;

    use super::*;

    #[test]
    fn separates_a_damaged_key_from_a_valid_key_for_another_account() {
        let saved = SecretStorageKey::new();
        let description = saved.event_content().clone();
        let other = Zeroizing::new(SecretStorageKey::new().to_base58());

        let malformed = SecretStorageKey::from_account_data("not Base58!", description.clone());
        assert_eq!(
            malformed
                .err()
                .map(|error| secret_storage_error(error.into())),
            Some(HistoryRecoveryError::MalformedKey)
        );
        let mismatch = SecretStorageKey::from_account_data(&other, description);
        assert_eq!(
            mismatch
                .err()
                .map(|error| secret_storage_error(error.into())),
            Some(HistoryRecoveryError::KeyMismatch)
        );
        assert_eq!(
            secret_storage_error(SecretStorageError::InconsistentBackupDecryptionKey),
            HistoryRecoveryError::BackupKeyMismatch
        );
    }

    #[test]
    fn the_same_recovery_key_matches_grouped_and_compact_inputs() {
        let saved = SecretStorageKey::new();
        let grouped = Zeroizing::new(saved.to_base58());
        let compact: Zeroizing<String> =
            Zeroizing::new(grouped.chars().filter(|ch| !ch.is_whitespace()).collect());
        for input in [&grouped, &compact] {
            assert!(
                SecretStorageKey::from_account_data(input, saved.event_content().clone()).is_ok()
            );
        }
    }
}
