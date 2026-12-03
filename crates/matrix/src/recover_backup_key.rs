use std::io::Write;

use matrix_sdk::{
    Client, HttpError,
    ruma::{
        RoomId,
        api::{
            client::backup::{get_backup_keys_for_room, get_latest_backup_info},
            error::ErrorKind,
        },
    },
};
use matrix_sdk_crypto::{
    encrypt_room_key_export, olm::ExportedRoomKey, store::types::BackupDecryptionKey,
};
use matrix_workspace_core::HistoryRecoveryError;
use tempfile::NamedTempFile;
use zeroize::Zeroizing;

/// The backup key and the secret-storage key have the same Base58 format.
/// Accept a direct backup key only if it matches the current backup version.
pub(crate) async fn recover_backup_key(
    client: &Client,
    room_id: &RoomId,
    input: &str,
) -> Result<bool, HistoryRecoveryError> {
    let Ok(key) = BackupDecryptionKey::from_base58(input) else {
        return Ok(false);
    };
    let latest = client
        .send(get_latest_backup_info::v3::Request::new())
        .await
        .map_err(|error| map_download_error(error, HistoryRecoveryError::BackupUnavailable))?;
    let info = latest
        .algorithm
        .deserialize_as()
        .map_err(|_| HistoryRecoveryError::BackupUnavailable)?;
    if !key.backup_key_matches(&info) {
        return Ok(false);
    }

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

fn map_download_error(error: HttpError, absent: HistoryRecoveryError) -> HistoryRecoveryError {
    if matches!(error.client_api_error_kind(), Some(ErrorKind::NotFound)) {
        absent
    } else {
        HistoryRecoveryError::RequestFailed
    }
}
