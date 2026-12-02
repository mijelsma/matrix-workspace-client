#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Message {
    pub id: String,
    pub sender: String,
    pub timestamp: String,
    pub body: String,
}

impl Message {
    pub fn new(
        id: impl Into<String>,
        sender: impl Into<String>,
        timestamp: impl Into<String>,
        body: impl Into<String>,
    ) -> Self {
        Self {
            id: id.into(),
            sender: sender.into(),
            timestamp: timestamp.into(),
            body: body.into(),
        }
    }
}
