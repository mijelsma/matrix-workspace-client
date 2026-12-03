use matrix_sdk::{
    Client,
    ruma::{
        api::client::room::create_room::v3::{Request, RoomPreset},
        events::{InitialStateEvent, room::encryption::RoomEncryptionEventContent},
    },
};
use matrix_workspace_core::{ChannelCreationError, Room};

use crate::room_directory::project_joined_room;

pub(crate) async fn create_channel(
    client: Client,
    name: String,
) -> Result<Room, ChannelCreationError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(ChannelCreationError::MissingName);
    }

    let mut request = Request::new();
    request.name = Some(name.to_owned());
    request.preset = Some(RoomPreset::PrivateChat);
    request.initial_state = vec![
        InitialStateEvent::with_empty_state_key(
            RoomEncryptionEventContent::with_recommended_defaults(),
        )
        .to_raw_any(),
    ];
    let room = client.create_room(request).await.map_err(|error| {
        if error
            .as_client_api_error()
            .is_some_and(|error| error.status_code.as_u16() == 403)
        {
            ChannelCreationError::PermissionDenied
        } else {
            ChannelCreationError::RequestFailed
        }
    })?;
    let mut channel = project_joined_room(&room, None).await;
    channel.name = name.to_owned();
    Ok(channel)
}
