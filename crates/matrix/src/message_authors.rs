use std::collections::{HashMap, hash_map::Entry};

use matrix_sdk::{Room, ruma::UserId};
use matrix_workspace_core::Message;

pub(crate) async fn cached_member_display_name(room: &Room, sender: &str) -> Option<String> {
    let sender = UserId::parse(sender).ok()?;
    let member = room.get_member_no_sync(&sender).await.ok()??;
    member.display_name().map(str::to_owned)
}

pub(crate) async fn apply_message_authors(room: &Room, messages: &mut [Message]) {
    let mut resolved = HashMap::new();
    for message in messages {
        // A page can include many messages from one member. Resolve their display
        // name once through the SDK cache without making member-list requests.
        let name = match resolved.entry(message.sender.clone()) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => {
                entry.insert(cached_member_display_name(room, &message.sender).await)
            }
        };
        message.set_display_name(name.as_deref());
    }
}
