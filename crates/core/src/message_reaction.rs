use crate::display_label::is_visible_label_character;

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MessageReaction {
    pub event_id: String,
    pub target_id: String,
    pub sender: String,
    pub key: String,
}

impl MessageReaction {
    pub fn new(event_id: String, target_id: String, sender: String, key: String) -> Option<Self> {
        is_reaction_key(&key).then_some(Self {
            event_id,
            target_id,
            sender,
            key,
        })
    }
}

pub(crate) fn is_reaction_key(key: &str) -> bool {
    !key.is_empty()
        && key.chars().count() <= 16
        && !key
            .chars()
            .any(|character| character.is_whitespace() || !is_visible_label_character(character))
}
