use crate::{Message, MessageEdit, MessageReaction};

#[derive(Clone, Default, Eq, PartialEq)]
pub struct RoomTimeline {
    pub messages: Vec<Message>,
    pub edits: Vec<MessageEdit>,
    pub reactions: Vec<MessageReaction>,
    /// Event IDs whose content the Matrix server removed, including revisions.
    pub redactions: Vec<String>,
    pub has_unavailable_encrypted_events: bool,
}
