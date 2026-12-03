use crate::{MatrixSpace, Room, RoomInvitation};

#[derive(Debug, Default, Eq, PartialEq)]
pub struct RoomDirectory {
    pub joined: Vec<Room>,
    pub spaces: Vec<MatrixSpace>,
    pub invitations: Vec<RoomInvitation>,
}
