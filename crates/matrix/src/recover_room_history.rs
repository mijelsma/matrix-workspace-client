use matrix_sdk::{Client, encryption::secret_storage::SecretStorageError};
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
    if !backups
        .exists_on_server()
        .await
        .map_err(|_| HistoryRecoveryError::RequestFailed)?
    {
        return Err(HistoryRecoveryError::BackupUnavailable);
    }
    let store = encryption
        .secret_storage()
        .open_secret_store(key.trim())
        .await
        .map_err(secret_storage_error)?;
    drop(key);
    store.import_secrets().await.map_err(secret_storage_error)?;
    if !backups.are_enabled().await {
        return Err(HistoryRecoveryError::BackupUnavailable);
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
        SecretStorageError::SecretStorageKey(_) => HistoryRecoveryError::InvalidKey,
        SecretStorageError::MissingKeyInfo { .. }
        | SecretStorageError::InconsistentBackupDecryptionKey
        | SecretStorageError::MissingOrInvalidBackupDecryptionKey => {
            HistoryRecoveryError::BackupUnavailable
        }
        _ => HistoryRecoveryError::RequestFailed,
    }
}
