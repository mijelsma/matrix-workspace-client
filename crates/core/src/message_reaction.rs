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
        && !key.chars().any(|character| {
            character.is_whitespace()
                || character.is_control()
                || matches!(character, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
        })
}
