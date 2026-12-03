use matrix_sdk::{Client, RoomMemberships};
use matrix_workspace_core::{RoomParticipant, RoomParticipantsError};

use crate::room_directory::joined_room;

pub(crate) async fn load_room_participants(
    client: Client,
    room_id: &str,
) -> Result<Vec<RoomParticipant>, RoomParticipantsError> {
    let room = joined_room(&client, room_id).ok_or(RoomParticipantsError::RoomUnavailable)?;
    let members = room
        .members(RoomMemberships::JOIN)
        .await
        .map_err(|_| RoomParticipantsError::RequestFailed)?;
    let mut participants: Vec<_> = members
        .into_iter()
        .filter(|member| member.user_id() != room.own_user_id())
        .map(|member| RoomParticipant::new(member.user_id().to_string(), member.display_name()))
        .collect();
    participants
        .sort_unstable_by(|a, b| a.label().cmp(b.label()).then(a.user_id().cmp(b.user_id())));
    Ok(participants)
}
