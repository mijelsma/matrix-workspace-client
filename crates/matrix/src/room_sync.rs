use std::time::Duration;

use matrix_sdk::{Client, Error, config::SyncSettings, ruma::serde::Raw, sync::State};
use matrix_workspace_core::{
    MatrixDataSource, RoomReadUpdate, RoomSyncBatch, RoomSyncError, RoomTimelineUpdate,
};

use crate::{
    message_authors::apply_message_authors,
    public_read_receipts::sync_receipts,
    room_directory::{project_directory, visible_memberships},
    room_history::{project_timeline, redaction_rules},
    room_read::project_room_read_state,
    room_typing::project_room_typing,
    session_refresh::session_was_rejected,
};

pub(crate) async fn sync_room_updates(client: Client) -> Result<RoomSyncBatch, RoomSyncError> {
    let before = visible_memberships(&client);
    // Reuse the SDK's since token, including the initial room-state sync.
    // The full response also advances device lists and key exchanges.
    let update = client
        .sync_once(SyncSettings::new().timeout(Duration::from_secs(25)))
        .await
        .map_err(|error| match error {
            Error::Http(error) if session_was_rejected(&error) => RoomSyncError::SessionExpired,
            _ => RoomSyncError::Unavailable,
        })?;
    let direct_rooms_changed = update.account_data.iter().any(|event| {
        event.get_field::<String>("type").ok().flatten().as_deref() == Some("m.direct")
    });
    // Creating or joining inserts a room into the SDK before its room state
    // arrives. Refresh the projection when that state catches up.
    let room_metadata_changed = update.rooms.joined.iter().any(|(room_id, room)| {
        let direct = client
            .get_room(room_id)
            .is_some_and(|room| !room.direct_targets().is_empty());
        match &room.state {
            State::Before(events) => {
                events
                    .iter()
                    .any(|event| updates_room_metadata(event, direct))
                    || room
                        .timeline
                        .events
                        .iter()
                        .any(|event| updates_room_metadata(event.raw(), direct))
            }
            State::After(events) => events
                .iter()
                .any(|event| updates_room_metadata(event, direct)),
        }
    });
    let directory = if !direct_rooms_changed
        && !room_metadata_changed
        && before == visible_memberships(&client)
    {
        None
    } else {
        Some(project_directory(&client, MatrixDataSource::Homeserver).await)
    };
    let mut timelines = Vec::new();
    let mut read_updates = Vec::new();
    let mut typing_updates = Vec::new();
    for (room_id, update) in update.rooms.joined {
        let Some(room) = client.get_room(&room_id) else {
            continue;
        };
        if !room.is_space() {
            read_updates.push(RoomReadUpdate {
                room_id: room_id.to_string(),
                state: project_room_read_state(&room).await,
            });
            typing_updates.extend(project_room_typing(&room, &update.ephemeral).await);
        }
        let mut timeline = project_timeline(update.timeline.events, &redaction_rules(&room));
        timeline.public_receipts = sync_receipts(&room, &update.ephemeral).await;
        if !timeline.messages.is_empty()
            || !timeline.edits.is_empty()
            || !timeline.reactions.is_empty()
            || !timeline.public_receipts.is_empty()
            || !timeline.redactions.is_empty()
            || timeline.has_unavailable_encrypted_events
        {
            apply_message_authors(&room, &mut timeline.messages).await;
            timelines.push(RoomTimelineUpdate {
                room_id: room_id.into(),
                timeline,
            });
        }
    }
    Ok(RoomSyncBatch {
        directory,
        timelines,
        read_updates,
        typing_updates,
    })
}

fn updates_room_metadata<T>(event: &Raw<T>, direct: bool) -> bool {
    let kind = event.get_field::<String>("type").ok().flatten();
    matches!(
        kind.as_deref(),
        Some(
            "m.room.create"
                | "m.room.name"
                | "m.room.canonical_alias"
                | "m.room.topic"
                | "m.room.redaction"
                | "m.space.child"
        )
    ) || (direct && kind.as_deref() == Some("m.room.member"))
}
