use crate::{Room, RoomInvitation};

#[derive(Debug, Default, Eq, PartialEq)]
pub struct RoomDirectory {
    pub joined: Vec<Room>,
    pub invitations: Vec<RoomInvitation>,
}
