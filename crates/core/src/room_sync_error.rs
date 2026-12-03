#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RoomSyncError {
    SessionChanged,
    SessionExpired,
    Unavailable,
}
