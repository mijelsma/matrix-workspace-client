use crate::{FormattedMessageBody, MessageEdit};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Message {
    pub id: String,
    pub sender: String,
    pub timestamp: String,
    body: String,
    formatted: Option<FormattedMessageBody>,
    edit: Option<MessageEdit>,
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
            formatted: None,
            edit: None,
        }
    }
    pub fn with_formatted_body(mut self, body: Option<FormattedMessageBody>) -> Self {
        self.formatted = body;
        self
    }

    pub fn body(&self) -> &str {
        self.edit
            .as_ref()
            .map_or(self.body.as_str(), |edit| edit.body.as_str())
    }

    pub fn formatted_body(&self) -> Option<&FormattedMessageBody> {
        self.edit
            .as_ref()
            .map_or(self.formatted.as_ref(), |edit| edit.formatted.as_ref())
    }

    pub fn is_edited(&self) -> bool {
        self.edit.is_some()
    }

    pub(crate) fn apply_edit(&mut self, edit: MessageEdit) -> bool {
        if self.id != edit.target_id
            || self.sender != edit.sender
            || self
                .edit
                .as_ref()
                .is_some_and(|current| !edit.is_newer_than(current))
        {
            return false;
        }
        self.edit = Some(edit);
        true
    }
}
