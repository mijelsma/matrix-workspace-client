use crate::Message;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Room {
    pub id: String,
    pub name: String,
    pub topic: String,
    pub unread_count: u32,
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
            topic: topic.into(),
            unread_count,
            messages,
        }
    }
}
