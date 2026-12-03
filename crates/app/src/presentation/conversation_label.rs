use matrix_workspace_core::{Room, RoomKind};

pub(crate) fn conversation_label(room: &Room) -> String {
    match room.kind {
        RoomKind::Channel => format!("#{}", room.name),
        RoomKind::Direct => room.name.clone(),
    }
}

pub(crate) fn message_prompt(room: &Room) -> String {
    format!("Message {}", conversation_label(room))
}
