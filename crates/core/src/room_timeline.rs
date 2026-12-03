use crate::{Message, MessageEdit};

#[derive(Clone, Default, Eq, PartialEq)]
pub struct RoomTimeline {
    pub messages: Vec<Message>,
    pub edits: Vec<MessageEdit>,
    pub has_unavailable_encrypted_events: bool,
}
