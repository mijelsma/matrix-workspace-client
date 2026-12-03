use std::time::Duration;

use matrix_sdk::{
    Client, RoomState,
    config::SyncSettings,
    ruma::api::client::{
        filter::{FilterDefinition, RoomEventFilter},
        sync::sync_events::v3::Filter,
    },
};
use matrix_workspace_core::{JoinedRoomsError, Room, RoomKind};

pub(crate) fn joined_room(client: &Client, room_id: &str) -> Option<matrix_sdk::Room> {
    let room_id = matrix_sdk::ruma::RoomId::parse(room_id).ok()?;
    client
        .get_room(&room_id)
        .filter(|room| room.state() == RoomState::Joined && !room.is_space())
}

pub(crate) async fn load_joined_rooms(client: Client) -> Result<Vec<Room>, JoinedRoomsError> {
    let mut filter = FilterDefinition::default();
    // Keep room state available to the SDK without requesting message history.
    filter.room.timeline = RoomEventFilter::ignore_all();
    client
        .sync_once(
            SyncSettings::new()
                .timeout(Duration::ZERO)
                .filter(Filter::FilterDefinition(filter)),
        )
        .await
        .map_err(|_| JoinedRoomsError::Unavailable)?;

    let mut rooms = Vec::new();
    for room in client
        .joined_rooms()
        .into_iter()
        .filter(|room| !room.is_space())
    {
        let id = room.room_id().to_string();
        let name = room
            .display_name()
            .await
            .map_or_else(|_| id.clone(), |name| name.to_string());
        let unread =
            u32::try_from(room.unread_notification_counts().notification_count).unwrap_or(u32::MAX);
        let kind = if room.active_members_count() <= 2 && room.is_direct().await.unwrap_or(false) {
            RoomKind::Direct
        } else {
            RoomKind::Channel
        };
        rooms.push(
            Room::new(
                id,
                name,
                room.topic().unwrap_or_default(),
                unread,
                Vec::new(),
            )
            .with_kind(kind),
        );
    }
    rooms.sort_by(|left, right| {
        left.name
            .cmp(&right.name)
            .then_with(|| left.id.cmp(&right.id))
    });
    Ok(rooms)
}
