/// A text submission whose transaction stays stable across delivery retries.
#[derive(Clone)]
pub struct OutgoingText {
    room_id: String,
    body: String,
    transaction_id: String,
}

impl OutgoingText {
    pub fn new(room_id: String, body: String) -> Option<Self> {
        if body.trim().is_empty() {
            return None;
        }
        Some(Self {
            room_id,
            body,
            transaction_id: uuid::Uuid::new_v4().simple().to_string(),
        })
    }

    pub fn room_id(&self) -> &str {
        &self.room_id
    }
    pub fn body(&self) -> &str {
        &self.body
    }
    pub fn transaction_id(&self) -> &str {
        &self.transaction_id
    }
    pub fn into_body(self) -> String {
        self.body
    }
}
