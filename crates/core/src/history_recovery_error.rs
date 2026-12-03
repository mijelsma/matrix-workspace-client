#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HistoryRecoveryError {
    MissingKey,
    SavedKeyUnavailable,
    MalformedKey,
    KeyMismatch,
    BackupKeyMismatch,
    BackupUnavailable,
    SessionChanged,
    RoomUnavailable,
    RoomKeysUnavailable,
    RequestFailed,
}
