use std::collections::HashMap;

/// Drafts for inactive conversations in one workspace session.
/// The active composer owns its text until the next conversation switch.
#[derive(Default)]
pub struct ConversationDrafts {
    inactive: HashMap<String, String>,
}

impl ConversationDrafts {
    pub fn switch(
        &mut self,
        previous_room: Option<String>,
        previous_text: String,
        next_room: &str,
    ) -> String {
        if let Some(room) = previous_room {
            self.remember(room, previous_text);
        }
        self.inactive.remove(next_room).unwrap_or_default()
    }

    pub fn remember(&mut self, room_id: String, text: String) {
        if text.is_empty() {
            self.inactive.remove(&room_id);
        } else {
            self.inactive.insert(room_id, text);
        }
    }

    pub fn clear_sent(&mut self, room_id: &str, body: &str) {
        if self
            .inactive
            .get(room_id)
            .is_some_and(|draft| draft == body)
        {
            self.inactive.remove(room_id);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_cleared_draft_does_not_return_after_switching_again() {
        let mut drafts = ConversationDrafts::default();
        assert_eq!(drafts.switch(Some("a".into()), " 📝\n".into(), "b"), "");
        assert_eq!(
            drafts.switch(Some("b".into()), "Second".into(), "a"),
            " 📝\n"
        );
        assert_eq!(
            drafts.switch(Some("a".into()), String::new(), "b"),
            "Second"
        );
        assert_eq!(drafts.switch(Some("b".into()), "Second".into(), "a"), "");
    }
}
