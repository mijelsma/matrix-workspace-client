use std::ops::Range;

use percent_encoding::percent_decode_str;
use pulldown_cmark::{Event, LinkType, Options, Parser, Tag, TagEnd};

use crate::RoomParticipant;

const MATRIX_USER_LINK: &str = "https://matrix.to/#/";
// Match the extensions enabled by Ruma's Matrix Markdown renderer.
const MARKDOWN_OPTIONS: Options = Options::ENABLE_TABLES.union(Options::ENABLE_STRIKETHROUGH);

/// An explicit Matrix user link in the composer source. The Markdown text is
/// durable, while the editor may display its byte range as an inline mention.
#[derive(Debug, Eq, PartialEq)]
pub struct UserMention {
    pub range: Range<usize>,
    pub user_id: String,
    pub label: String,
}

impl UserMention {
    pub fn markdown(participant: &RoomParticipant) -> String {
        let label = participant.label();
        let mut source = String::from("[@");
        for character in label.chars().map(|character| match character {
            '\u{2028}' | '\u{2029}' => ' ',
            character => character,
        }) {
            // Markdown punctuation in a Matrix display name is still literal text.
            if character.is_ascii_punctuation() {
                source.push('\\');
            }
            source.push(character);
        }
        source.push_str("](");
        source.push_str(MATRIX_USER_LINK);
        source.extend(url::form_urlencoded::byte_serialize(
            participant.user_id().as_bytes(),
        ));
        source.push(')');
        source
    }

    pub fn in_markdown(source: &str) -> Vec<Self> {
        let mut mentions = Vec::new();
        let mut candidate = None;
        let mut quoted = 0;
        // A selected mention has a visible @ label and an explicit Matrix user
        // link. Plain IDs, auto-links, copied block quotes and code cannot alert anyone.
        for (event, range) in Parser::new_ext(source, MARKDOWN_OPTIONS).into_offset_iter() {
            match event {
                Event::Start(Tag::BlockQuote(_)) => quoted += 1,
                Event::End(TagEnd::BlockQuote(_)) => quoted -= 1,
                Event::Start(Tag::Link {
                    link_type: LinkType::Inline,
                    dest_url,
                    ..
                }) if quoted == 0 => {
                    candidate = decode_user_link(&dest_url).map(|user_id| Self {
                        user_id,
                        label: String::new(),
                        range,
                    });
                }
                Event::Text(text) => {
                    if let Some(mention) = &mut candidate {
                        mention.label.push_str(&text);
                    }
                }
                Event::End(TagEnd::Link) => {
                    if let Some(mention) = candidate.take()
                        && mention.label.starts_with('@')
                        && mention.label.len() > 1
                    {
                        mentions.push(mention);
                    }
                }
                _ => candidate = None,
            }
        }
        mentions
    }
}

fn decode_user_link(link: &str) -> Option<String> {
    let encoded = link.strip_prefix(MATRIX_USER_LINK)?;
    if encoded.contains(['/', '#', '?']) {
        return None;
    }
    let id = percent_decode_str(encoded).decode_utf8().ok()?;
    id.starts_with('@').then(|| id.into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn connects_safe_markdown_tokens_to_the_original_byte_range() {
        let member = RoomParticipant::new("@peer:example.org".into(), Some("Peer [review] <b> 😊"));
        let link = UserMention::markdown(&member);
        let source = format!("🌿 Hello {link}!");
        let [mention] = UserMention::in_markdown(&source).try_into().unwrap();
        assert_eq!(&source[mention.range], link);
        assert_eq!(mention.label, "@Peer [review] <b> 😊");
        assert_eq!(mention.user_id, "@peer:example.org");
    }

    #[test]
    fn keeps_ordinary_text_links_quoted_and_code_examples_quiet() {
        let link = "[@Peer](https://matrix.to/#/@peer:example.org)";
        let source = format!(
            "@peer:example.org https://matrix.to/#/@peer:example.org\n\n> {link}\n\n`{link}`\n\n```text\n{link}\n```\n\n[reference](https://matrix.to/#/@peer:example.org)"
        );
        assert!(UserMention::in_markdown(&source).is_empty());
    }
}
