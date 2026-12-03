#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RoomDirectoryError {
    SessionChanged,
    SessionExpired,
    Unavailable,
}
