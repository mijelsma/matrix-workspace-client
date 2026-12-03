use std::collections::{HashMap, HashSet};

use crate::{Message, MessageEdit, RoomTimeline};

/// Loaded conversation rows and replacements whose original event has yet to arrive.
#[derive(Default)]
pub struct ConversationTimeline {
    messages: Vec<Message>,
    pending_edits: HashMap<String, Vec<MessageEdit>>,
    redacted_events: HashSet<String>,
    has_unavailable_encrypted_events: bool,
}

impl ConversationTimeline {
    pub fn messages(&self) -> &[Message] {
        &self.messages
    }

    pub fn has_unavailable_encrypted_events(&self) -> bool {
        self.has_unavailable_encrypted_events
    }

    pub fn append(&mut self, incoming: RoomTimeline) -> bool {
        let (messages, changed) = self.reconcile(incoming);
        let added = !messages.is_empty();
        self.messages.extend(messages);
        added || changed
    }

    pub fn prepend(&mut self, incoming: RoomTimeline) -> usize {
        let (mut messages, _) = self.reconcile(incoming);
        let added = messages.len();
        if added != 0 {
            messages.append(&mut self.messages);
            self.messages = messages;
        }
        added
    }

    pub fn apply_edit(&mut self, edit: MessageEdit) -> bool {
        if self.redacted_events.contains(&edit.target_id)
            || self.redacted_events.contains(&edit.event_id)
        {
            return false;
        }
        if let Some(message) = self
            .messages
            .iter_mut()
            .find(|message| message.id == edit.target_id)
        {
            return message.apply_edit(edit);
        }
        // The original establishes the author. Keep the candidate revisions
        // while it is unloaded so a later redaction can reveal the previous one.
        let edits = self
            .pending_edits
            .entry(edit.target_id.clone())
            .or_default();
        if !edits
            .iter()
            .any(|current| current.event_id == edit.event_id)
        {
            edits.push(edit);
        }
        false
    }

    pub fn apply_redaction(&mut self, target: String) -> bool {
        if !self.redacted_events.insert(target.clone()) {
            return false;
        }
        self.pending_edits.remove(&target);
        self.pending_edits.retain(|_, edits| {
            edits.retain(|edit| edit.event_id != target);
            !edits.is_empty()
        });
        if let Some(message) = self
            .messages
            .iter_mut()
            .find(|message| message.id == target)
        {
            return message.redact();
        }
        self.messages
            .iter_mut()
            .any(|message| message.redact_edit(&target))
    }

    fn reconcile(&mut self, incoming: RoomTimeline) -> (Vec<Message>, bool) {
        let mut changed =
            !self.has_unavailable_encrypted_events && incoming.has_unavailable_encrypted_events;
        self.has_unavailable_encrypted_events |= incoming.has_unavailable_encrypted_events;
        for target in incoming.redactions {
            changed |= self.apply_redaction(target);
        }
        for edit in incoming.edits {
            changed |= self.apply_edit(edit);
        }
        let mut messages = incoming.messages;
        if !messages.is_empty() {
            let existing_ids = self
                .messages
                .iter()
                .map(|message| message.id.as_str())
                .collect::<HashSet<_>>();
            let mut incoming_ids = HashSet::new();
            messages.retain(|message| {
                !existing_ids.contains(message.id.as_str())
                    && incoming_ids.insert(message.id.clone())
            });
        }
        for message in &mut messages {
            if self.redacted_events.contains(&message.id) {
                message.redact();
            } else if let Some(edits) = self.pending_edits.remove(&message.id) {
                for edit in edits {
                    message.apply_edit(edit);
                }
            }
        }
        (messages, changed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SENDER: &str = "@alice:example.org";

    fn original() -> Message {
        Message::new("$original", SENDER, "09:12", "Original fixture message")
    }

    fn revision(event_id: &str, sender: &str, origin_millis: u64) -> MessageEdit {
        MessageEdit {
            event_id: event_id.into(),
            target_id: "$original".into(),
            sender: sender.into(),
            origin_millis,
            body: format!("Revision {event_id}"),
            formatted: None,
        }
    }

    #[test]
    fn edits_apply_to_an_original_from_an_older_page_and_preserve_its_row() {
        let mut timeline = ConversationTimeline::default();
        let newer = Message::new("$later", SENDER, "09:15", "Another message");
        timeline.append(RoomTimeline {
            messages: vec![newer],
            edits: vec![
                revision("$abc", SENDER, 12),
                revision("$foreign", "@bob:example.org", 99),
                revision("$xyz", SENDER, 12),
                revision("$old", SENDER, 8),
            ],
            ..RoomTimeline::default()
        });
        assert_eq!(timeline.messages().len(), 1);
        assert_eq!(
            timeline.prepend(RoomTimeline {
                messages: vec![original()],
                ..RoomTimeline::default()
            }),
            1
        );
        let messages = timeline.messages();
        assert_eq!(messages[0].id, "$original");
        assert_eq!(messages[0].timestamp, "09:12");
        assert_eq!(messages[0].body(), "Revision $xyz");
        assert!(messages[0].is_edited());
        assert_eq!(messages[1].id, "$later");
        assert!(!timeline.apply_edit(revision("$foreign", "@bob:example.org", 120)));
        assert!(!timeline.apply_edit(revision("$xyz", SENDER, 12)));
        assert!(timeline.apply_edit(revision("$new", SENDER, 14)));
        assert_eq!(timeline.messages()[0].body(), "Revision $new");
    }

    #[test]
    fn a_redaction_before_the_original_prevents_older_pages_from_showing_removed_content() {
        let mut timeline = ConversationTimeline::default();
        let edit = revision("$later-edit", SENDER, 2);
        timeline.append(RoomTimeline {
            edits: vec![edit.clone()],
            redactions: vec!["$original".into()],
            ..RoomTimeline::default()
        });
        let formatted = original().with_formatted_body(crate::FormattedMessageBody::from_html(
            "<p>Formatted original</p>",
        ));
        assert_eq!(
            timeline.prepend(RoomTimeline {
                messages: vec![formatted],
                edits: vec![edit],
                ..RoomTimeline::default()
            }),
            1
        );
        let message = &timeline.messages()[0];
        assert!(message.is_redacted());
        assert!(!message.is_edited());
        assert!(message.body().is_empty());
        assert!(message.formatted_body().is_none());
        assert!(!timeline.apply_edit(revision("$newer", SENDER, 3)));
    }

    #[test]
    fn redacting_the_latest_edit_reveals_the_previous_valid_revision() {
        let mut timeline = ConversationTimeline::default();
        timeline.append(RoomTimeline {
            messages: vec![original()],
            edits: vec![
                revision("$first", SENDER, 2),
                revision("$second", SENDER, 3),
            ],
            ..RoomTimeline::default()
        });
        assert_eq!(timeline.messages()[0].body(), "Revision $second");
        assert!(timeline.apply_redaction("$second".into()));
        assert_eq!(timeline.messages()[0].body(), "Revision $first");
        assert!(!timeline.apply_edit(revision("$second", SENDER, 3)));
        assert!(timeline.apply_redaction("$first".into()));
        assert_eq!(timeline.messages()[0].body(), "Original fixture message");
        assert!(timeline.apply_redaction("$original".into()));
        assert!(timeline.messages()[0].is_redacted());
        assert_eq!(timeline.messages()[0].id, "$original");
    }
}
