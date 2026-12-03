use std::{collections::BTreeMap, time::Duration};

use matrix_sdk::{
    Client, RoomState,
    config::SyncSettings,
    ruma::OwnedRoomId,
    ruma::api::client::{
        filter::{FilterDefinition, RoomEventFilter},
        sync::sync_events::v3::Filter,
    },
};
use matrix_workspace_core::{Room, RoomDirectory, RoomDirectoryError, RoomInvitation, RoomKind};

pub(crate) fn joined_room(client: &Client, room_id: &str) -> Option<matrix_sdk::Room> {
    let room_id = matrix_sdk::ruma::RoomId::parse(room_id).ok()?;
    client
        .get_room(&room_id)
        .filter(|room| room.state() == RoomState::Joined && !room.is_space())
}

pub(crate) async fn load_room_directory(
    client: Client,
) -> Result<RoomDirectory, RoomDirectoryError> {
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
        .map_err(|_| RoomDirectoryError::Unavailable)?;
    Ok(project_directory(&client).await)
}

pub(crate) async fn project_directory(client: &Client) -> RoomDirectory {
    let mut directory = RoomDirectory::default();
    for room in client
        .joined_rooms()
        .into_iter()
        .filter(|room| !room.is_space())
    {
        directory.joined.push(project_joined_room(&room).await);
    }
    directory.joined.sort_by(|left, right| {
        left.name
            .cmp(&right.name)
            .then_with(|| left.id.cmp(&right.id))
    });
    for room in client
        .invited_rooms()
        .into_iter()
        .filter(|room| !room.is_space())
    {
        directory.invitations.push(RoomInvitation {
            room_id: room.room_id().to_string(),
            name: room_name(&room).await,
            inviter: room
                .invite_details()
                .await
                .ok()
                .map(|details| details.inviter_id.to_string()),
        });
    }
    directory.invitations.sort_by(|left, right| {
        left.name
            .cmp(&right.name)
            .then_with(|| left.room_id.cmp(&right.room_id))
    });
    directory
}

pub(crate) fn visible_memberships(client: &Client) -> BTreeMap<OwnedRoomId, RoomState> {
    client
        .rooms()
        .into_iter()
        .filter_map(|room| {
            let state = room.state();
            (!room.is_space() && matches!(state, RoomState::Joined | RoomState::Invited))
                .then(|| (room.room_id().to_owned(), state))
        })
        .collect()
}

pub(crate) async fn project_joined_room(room: &matrix_sdk::Room) -> Room {
    let unread =
        u32::try_from(room.unread_notification_counts().notification_count).unwrap_or(u32::MAX);
    let kind = if room.active_members_count() <= 2 && room.is_direct().await.unwrap_or(false) {
        RoomKind::Direct
    } else {
        RoomKind::Channel
    };
    Room::new(
        room.room_id().to_string(),
        room_name(room).await,
        room.topic().unwrap_or_default(),
        unread,
        Vec::new(),
    )
    .with_kind(kind)
}

async fn room_name(room: &matrix_sdk::Room) -> String {
    room.display_name()
        .await
        .map_or_else(|_| room.room_id().to_string(), |name| name.to_string())
}
