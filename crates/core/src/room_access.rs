use std::{future::Future, pin::Pin};

use crate::{
    AuthenticatedAccount, JoinedRoomsError, Message, OutgoingText, Room, RoomHistoryError,
    RoomHistoryPage, SendTextError,
};

pub type JoinedRoomsFuture = Pin<Box<dyn Future<Output = Result<Vec<Room>, JoinedRoomsError>>>>;
pub type RoomHistoryFuture =
    Pin<Box<dyn Future<Output = Result<RoomHistoryPage, RoomHistoryError>>>>;

pub type SendTextFuture = Pin<Box<dyn Future<Output = Result<Message, SendTextError>>>>;

/// Provides conversation operations under the active account.
pub trait RoomAccess {
    fn load_joined_rooms(&self, account: AuthenticatedAccount) -> JoinedRoomsFuture;

    fn load_recent_messages(
        &self,
        account: AuthenticatedAccount,
        room_id: String,
    ) -> RoomHistoryFuture;

    fn send_text(&self, account: AuthenticatedAccount, request: OutgoingText) -> SendTextFuture;
}
