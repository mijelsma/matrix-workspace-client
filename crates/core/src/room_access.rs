use std::{future::Future, pin::Pin};

use crate::{
    AuthenticatedAccount, JoinedRoomsError, Message, OutgoingText, Room, RoomHistoryError,
    RoomHistoryPage, RoomSyncError, RoomTimelineUpdate, SendTextError,
};

pub type JoinedRoomsFuture = Pin<Box<dyn Future<Output = Result<Vec<Room>, JoinedRoomsError>>>>;
pub type RoomHistoryFuture =
    Pin<Box<dyn Future<Output = Result<RoomHistoryPage, RoomHistoryError>>>>;

pub type SendTextFuture = Pin<Box<dyn Future<Output = Result<Message, SendTextError>>>>;
pub type RoomSyncFuture =
    Pin<Box<dyn Future<Output = Result<Vec<RoomTimelineUpdate>, RoomSyncError>>>>;

/// Provides conversation operations under the active account.
pub trait RoomAccess {
    fn load_joined_rooms(&self, account: AuthenticatedAccount) -> JoinedRoomsFuture;

    fn load_recent_messages(
        &self,
        account: AuthenticatedAccount,
        room_id: String,
    ) -> RoomHistoryFuture;

    fn send_text(&self, account: AuthenticatedAccount, request: OutgoingText) -> SendTextFuture;

    fn sync_room_updates(&self, account: AuthenticatedAccount) -> RoomSyncFuture;
}
