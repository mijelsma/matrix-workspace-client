use crate::{Message, RoomKind, RoomReadState};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Room {
    pub id: String,
    pub name: String,
    pub kind: RoomKind,
    pub topic: String,
    pub read_state: RoomReadState,
    pub messages: Vec<Message>,
}

impl Room {
    pub fn new(
        id: impl Into<String>,
        name: impl Into<String>,
        topic: impl Into<String>,
        unread_count: u32,
        messages: Vec<Message>,
    ) -> Self {
        Self {
            id: id.into(),
            name: name.into(),
            kind: RoomKind::Channel,
            topic: topic.into(),
            read_state: RoomReadState {
                unread_count,
                marker: None,
            },
            messages,
        }
    }

    pub fn with_kind(mut self, kind: RoomKind) -> Self {
        self.kind = kind;
        self
    }
}
