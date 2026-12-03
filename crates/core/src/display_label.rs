pub(crate) fn is_visible_label_character(character: char) -> bool {
    !character.is_control()
        && !matches!(character, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}')
}

pub(crate) fn bounded_label(value: &str, max_characters: usize) -> Option<String> {
    let bounded: String = value
        .chars()
        .filter(|character| is_visible_label_character(*character))
        .take(max_characters)
        .collect();
    let trimmed = bounded.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_owned())
}
