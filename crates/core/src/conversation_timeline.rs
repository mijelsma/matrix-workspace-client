use std::collections::{HashMap, HashSet, hash_map::Entry};

use crate::{Message, MessageEdit, RoomTimeline};

/// Loaded conversation rows and replacements whose original event has yet to arrive.
#[derive(Default)]
pub struct ConversationTimeline {
    messages: Vec<Message>,
    pending_edits: HashMap<String, HashMap<String, MessageEdit>>,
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
        if let Some(message) = self
            .messages
            .iter_mut()
            .find(|message| message.id == edit.target_id)
        {
            return message.apply_edit(edit);
        }
        // Until the target arrives, keep each sender separate. A later event from
        // another user cannot hide an earlier valid revision of an unloaded row.
        let senders = self
            .pending_edits
            .entry(edit.target_id.clone())
            .or_default();
        match senders.entry(edit.sender.clone()) {
            Entry::Vacant(slot) => {
                slot.insert(edit);
            }
            Entry::Occupied(mut slot) if edit.is_newer_than(slot.get()) => {
                slot.insert(edit);
            }
            _ => {}
        }
        false
    }

    fn reconcile(&mut self, incoming: RoomTimeline) -> (Vec<Message>, bool) {
        let mut changed =
            !self.has_unavailable_encrypted_events && incoming.has_unavailable_encrypted_events;
        self.has_unavailable_encrypted_events |= incoming.has_unavailable_encrypted_events;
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
            if let Some(mut senders) = self.pending_edits.remove(&message.id)
                && let Some(edit) = senders.remove(&message.sender)
            {
                message.apply_edit(edit);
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
}
