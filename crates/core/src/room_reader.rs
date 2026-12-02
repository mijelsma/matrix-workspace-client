use std::{future::Future, pin::Pin};

use crate::{AuthenticatedAccount, JoinedRoomsError, Room, RoomHistoryError, RoomHistoryPage};

pub type JoinedRoomsFuture = Pin<Box<dyn Future<Output = Result<Vec<Room>, JoinedRoomsError>>>>;
pub type RoomHistoryFuture =
    Pin<Box<dyn Future<Output = Result<RoomHistoryPage, RoomHistoryError>>>>;

/// Reads joined rooms and recent history for the active account.
pub trait RoomReader {
    fn load_joined_rooms(&self, account: AuthenticatedAccount) -> JoinedRoomsFuture;

    fn load_recent_messages(
        &self,
        account: AuthenticatedAccount,
        room_id: String,
    ) -> RoomHistoryFuture;
}
