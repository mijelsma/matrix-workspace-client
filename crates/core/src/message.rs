use crate::{FormattedMessageBody, MessageEdit};

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Message {
    pub id: String,
    pub sender: String,
    pub timestamp: String,
    body: String,
    formatted: Option<FormattedMessageBody>,
    edits: Vec<MessageEdit>,
    redacted: bool,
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
            edits: Vec::new(),
            redacted: false,
        }
    }
    pub fn with_formatted_body(mut self, body: Option<FormattedMessageBody>) -> Self {
        self.formatted = body;
        self
    }

    pub fn body(&self) -> &str {
        self.edits
            .last()
            .map_or(self.body.as_str(), |edit| edit.body.as_str())
    }

    pub fn formatted_body(&self) -> Option<&FormattedMessageBody> {
        self.edits
            .last()
            .map_or(self.formatted.as_ref(), |edit| edit.formatted.as_ref())
    }

    pub fn is_edited(&self) -> bool {
        !self.edits.is_empty()
    }

    pub fn is_redacted(&self) -> bool {
        self.redacted
    }

    pub(crate) fn apply_edit(&mut self, edit: MessageEdit) -> bool {
        if self.redacted
            || self.id != edit.target_id
            || self.sender != edit.sender
            || self
                .edits
                .iter()
                .any(|current| current.event_id == edit.event_id)
        {
            return false;
        }
        let index = self
            .edits
            .partition_point(|current| edit.is_newer_than(current));
        let changed = index == self.edits.len();
        self.edits.insert(index, edit);
        changed
    }

    pub(crate) fn redact(&mut self) -> bool {
        if self.redacted {
            return false;
        }
        self.body.clear();
        self.formatted = None;
        self.edits.clear();
        self.redacted = true;
        true
    }

    pub(crate) fn redact_edit(&mut self, target: &str) -> bool {
        let Some(index) = self.edits.iter().position(|edit| edit.event_id == target) else {
            return false;
        };
        self.edits.remove(index);
        index == self.edits.len()
    }
}
