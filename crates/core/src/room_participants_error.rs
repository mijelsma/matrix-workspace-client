#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum RoomParticipantsError {
    RoomUnavailable,
    RequestFailed,
}
