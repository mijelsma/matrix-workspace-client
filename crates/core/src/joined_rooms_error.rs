#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum JoinedRoomsError {
    SessionChanged,
    Unavailable,
}
