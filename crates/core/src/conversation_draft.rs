#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct ConversationDraft {
    pub text: String,
    pub reply_to: Option<String>,
}

impl ConversationDraft {
    pub fn new(text: String, reply_to: Option<String>) -> Self {
        Self { text, reply_to }
    }
}
