use std::{future::Future, pin::Pin};

use crate::{AuthenticatedAccount, JoinedRoomsError, Room};

pub type JoinedRoomsFuture = Pin<Box<dyn Future<Output = Result<Vec<Room>, JoinedRoomsError>>>>;

/// Loads the joined room directory for the active account.
pub trait JoinedRooms {
    fn load_joined_rooms(&self, account: AuthenticatedAccount) -> JoinedRoomsFuture;
}
