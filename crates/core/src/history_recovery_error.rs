#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HistoryRecoveryError {
    MissingKey,
    InvalidKey,
    BackupUnavailable,
    SessionChanged,
    RoomUnavailable,
    RoomKeysUnavailable,
    RequestFailed,
}
