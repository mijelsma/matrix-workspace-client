use matrix_sdk::{Client, encryption::secret_storage::SecretStorageError};
use matrix_sdk_crypto::secret_storage::DecodeError;
use matrix_workspace_core::{HistoryRecoveryError, HistoryRecoveryRequest};

use crate::room_directory::joined_room;

pub(crate) async fn recover_room_history(
    client: Client,
    request: HistoryRecoveryRequest,
) -> Result<(), HistoryRecoveryError> {
    let (room_id, key) = request.into_parts();
    let room = joined_room(&client, &room_id).ok_or(HistoryRecoveryError::RoomUnavailable)?;
    let encryption = client.encryption();
    let backups = encryption.backups();
    if key.is_none() && !backups.are_enabled().await {
        return Err(HistoryRecoveryError::SavedKeyUnavailable);
    }
    if !backups
        .fetch_exists_on_server()
        .await
        .map_err(|_| HistoryRecoveryError::RequestFailed)?
    {
        return Err(HistoryRecoveryError::BackupUnavailable);
    }
    if let Some(key) = key {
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
                ) && crate::recover_backup_key::recover_backup_key(
                    &client,
                    room.room_id(),
                    key.trim(),
                )
                .await?
                {
                    return Ok(());
                }
                return Err(secret_storage_error(error));
            }
        };
        drop(key);
        store.import_secrets().await.map_err(secret_storage_error)?;
        if !backups.are_enabled().await {
            return Err(HistoryRecoveryError::BackupUnavailable);
        }
    }
    backups
        .download_room_keys_for_room(room.room_id())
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
