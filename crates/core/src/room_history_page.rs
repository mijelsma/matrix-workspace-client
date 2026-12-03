use crate::Message;

#[derive(Clone, Default, Eq, PartialEq)]
pub struct RoomHistoryPage {
    pub messages: Vec<Message>,
    pub has_unavailable_encrypted_events: bool,
}
