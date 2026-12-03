use matrix_sdk::{
    Client, RoomState,
    ruma::{DirectUserIdentifier, UserId, events::direct::DirectEventContent},
};
use matrix_workspace_core::{DirectChatError, Room};

use crate::room_directory::project_joined_room;

pub(crate) async fn open_direct_chat(
    client: Client,
    peer: String,
) -> Result<Room, DirectChatError> {
    let peer = UserId::parse(peer.trim()).map_err(|_| DirectChatError::InvalidUserId)?;
    if client.user_id() == Some(peer.as_ref()) {
        return Err(DirectChatError::OwnAccount);
    }

    let existing = match client
        .get_dm_rooms(&peer)
        .find(|room| room.active_members_count() <= 2)
    {
        Some(room) => Some(room),
        None => direct_room_before_sync(&client, &peer).await?,
    };
    let room = if let Some(room) = existing {
        room
    } else {
        client.create_dm(&peer).await.map_err(|error| {
            if error
                .as_client_api_error()
                .is_some_and(|error| error.status_code.as_u16() == 403)
            {
                DirectChatError::PermissionDenied
            } else {
                DirectChatError::RequestFailed
            }
        })?
    };
    Ok(project_joined_room(&room, Some(peer.as_str())).await)
}

async fn direct_room_before_sync(
    client: &Client,
    peer: &UserId,
) -> Result<Option<matrix_sdk::Room>, DirectChatError> {
    // create_dm writes m.direct to the homeserver. A second request can
    // arrive before sync updates the SDK's local DM index.
    let Some(raw) = client
        .account()
        .fetch_account_data_static::<DirectEventContent>()
        .await
        .map_err(|_| DirectChatError::RequestFailed)?
    else {
        return Ok(None);
    };
    let direct = raw
        .deserialize()
        .map_err(|_| DirectChatError::RequestFailed)?;
    let target: &DirectUserIdentifier = peer.into();
    let Some(candidates) = direct.get(target) else {
        return Ok(None);
    };
    Ok(candidates.iter().find_map(|id| {
        let room = client.get_room(id)?;
        let unique_target = !direct
            .iter()
            .any(|(user, rooms)| user != target && rooms.contains(id));
        (unique_target && room.state() == RoomState::Joined && room.active_members_count() <= 2)
            .then_some(room)
    }))
}
