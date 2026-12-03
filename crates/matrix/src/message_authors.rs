use std::collections::{HashMap, hash_map::Entry};

use matrix_sdk::{Room, ruma::UserId};
use matrix_workspace_core::RoomTimeline;

pub(crate) async fn cached_member_display_name(room: &Room, sender: &str) -> Option<String> {
    let sender = UserId::parse(sender).ok()?;
    let member = room.get_member_no_sync(&sender).await.ok()??;
    member.display_name().map(str::to_owned)
}

pub(crate) async fn apply_timeline_authors(room: &Room, timeline: &mut RoomTimeline) {
    let mut resolved = HashMap::new();
    // Messages and reactions can share authors. Resolve each member once from
    // the SDK store without requesting a member list or a profile from Matrix.
    for sender in timeline
        .messages
        .iter()
        .map(|message| &message.sender)
        .chain(timeline.reactions.iter().map(|reaction| &reaction.sender))
    {
        if let Entry::Vacant(entry) = resolved.entry(sender.clone()) {
            entry.insert(cached_member_display_name(room, sender).await);
        }
    }
    for message in &mut timeline.messages {
        message.set_display_name(resolved[&message.sender].as_deref());
    }
    for reaction in &mut timeline.reactions {
        reaction.set_display_name(resolved[&reaction.sender].as_deref());
    }
}
