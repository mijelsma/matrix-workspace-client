use std::collections::HashSet;

use matrix_sdk::{
    Client,
    deserialized_responses::TimelineEvent,
    room::MessagesOptions,
    ruma::{
        MilliSecondsSinceUnixEpoch,
        events::{
            AnySyncMessageLikeEvent, AnySyncTimelineEvent,
            room::message::{MessageFormat, MessageType, Relation},
        },
    },
};
use matrix_workspace_core::{
    FormattedMessageBody, Message, RoomHistoryError, RoomHistoryPage, RoomTimeline,
};

use crate::room_directory::joined_room;

const HISTORY_PAGE_SIZE: u32 = 30;

pub(crate) async fn load_room_history(
    client: Client,
    room_id: String,
    before: Option<String>,
) -> Result<RoomHistoryPage, RoomHistoryError> {
    let room = joined_room(&client, &room_id).ok_or(RoomHistoryError::RoomUnavailable)?;
    let mut options = MessagesOptions::backward();
    options.limit = HISTORY_PAGE_SIZE.into();
    options.from = before;
    options.filter.types = Some(vec!["m.room.message".into(), "m.room.encrypted".into()]);
    let page = room
        .messages(options)
        .await
        .map_err(|_| RoomHistoryError::RequestFailed)?;

    Ok(RoomHistoryPage {
        timeline: project_timeline(page.chunk.into_iter().rev()),
        previous: page.end,
    })
}

pub(crate) fn project_timeline(events: impl IntoIterator<Item = TimelineEvent>) -> RoomTimeline {
    let mut has_unavailable_encrypted_events = false;
    let mut seen = HashSet::new();
    let messages = events
        .into_iter()
        .filter_map(|event| {
            has_unavailable_encrypted_events |= event.kind.is_utd();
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
            let timestamp = event.timestamp.map(message_timestamp).unwrap_or_default();
            let formatted = text
                .formatted
                .as_ref()
                .filter(|formatted| formatted.format == MessageFormat::Html)
                .and_then(|formatted| FormattedMessageBody::from_html(&formatted.body));
            Some(
                Message::new(
                    message.event_id.to_string(),
                    message.sender.to_string(),
                    timestamp,
                    &text.body,
                )
                .with_formatted_body(formatted),
            )
        })
        .collect();
    RoomTimeline {
        messages,
        has_unavailable_encrypted_events,
    }
}

pub(crate) fn message_timestamp(timestamp: MilliSecondsSinceUnixEpoch) -> String {
    let millis = u64::from(timestamp.0);
    i64::try_from(millis)
        .ok()
        .and_then(chrono::DateTime::from_timestamp_millis)
        .map(|time| time.format("%Y-%m-%d %H:%M UTC").to_string())
        .unwrap_or_default()
}
