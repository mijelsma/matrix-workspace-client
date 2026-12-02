use std::collections::HashSet;

use matrix_sdk::{
    Client, RoomState,
    room::MessagesOptions,
    ruma::{
        RoomId,
        events::{
            AnySyncMessageLikeEvent, AnySyncTimelineEvent,
            room::message::{MessageType, Relation},
        },
    },
};
use matrix_workspace_core::{Message, RoomHistoryError, RoomHistoryPage};

const RECENT_EVENT_LIMIT: u32 = 30;

pub(crate) async fn load_recent_messages(
    client: Client,
    room_id: String,
) -> Result<RoomHistoryPage, RoomHistoryError> {
    let room_id = RoomId::parse(room_id).map_err(|_| RoomHistoryError::RoomUnavailable)?;
    let room = client
        .get_room(&room_id)
        .filter(|room| room.state() == RoomState::Joined && !room.is_space())
        .ok_or(RoomHistoryError::RoomUnavailable)?;
    let mut options = MessagesOptions::backward();
    options.limit = RECENT_EVENT_LIMIT.into();
    options.filter.types = Some(vec!["m.room.message".into(), "m.room.encrypted".into()]);
    let mut page = room
        .messages(options)
        .await
        .map_err(|_| RoomHistoryError::RequestFailed)?;

    page.chunk.truncate(RECENT_EVENT_LIMIT as usize);
    let has_unavailable_encrypted_events = page.chunk.iter().any(|event| event.kind.is_utd());
    let mut seen = HashSet::new();
    let messages = page
        .chunk
        .into_iter()
        .rev()
        .filter_map(|event| {
            let AnySyncTimelineEvent::MessageLike(AnySyncMessageLikeEvent::RoomMessage(message)) =
                event.raw().deserialize().ok()?
            else {
                return None;
            };
            let message = message.as_original()?;
            if matches!(message.content.relates_to, Some(Relation::Replacement(_))) {
                return None;
            }
            let MessageType::Text(text) = &message.content.msgtype else {
                return None;
            };
            if !seen.insert(message.event_id.clone()) {
                return None;
            }
            let timestamp = event
                .timestamp
                .and_then(|timestamp| {
                    chrono::DateTime::from_timestamp_millis(u64::from(timestamp.0).try_into().ok()?)
                })
                .map(|time| time.format("%Y-%m-%d %H:%M UTC").to_string())
                .unwrap_or_default();
            Some(Message::new(
                message.event_id.to_string(),
                message.sender.to_string(),
                timestamp,
                &text.body,
            ))
        })
        .collect();
    Ok(RoomHistoryPage {
        messages,
        has_unavailable_encrypted_events,
    })
}
