use gpui_kit::{FontWeight, IntoElement, div, prelude::*, px, rgb};
use matrix_workspace_core::Message;

use crate::design::tokens::{color::Palette, dimension, space, typography};

pub(crate) struct ReplyContext {
    title: String,
    excerpt: Option<String>,
}

impl ReplyContext {
    pub(crate) fn from_message(message: Option<&Message>) -> Self {
        match message {
            Some(message) if message.is_redacted() => Self {
                title: "Original message deleted".into(),
                excerpt: None,
            },
            Some(message) => {
                let author = message
                    .sender
                    .strip_prefix('@')
                    .and_then(|id| id.split_once(':').map(|(localpart, _)| localpart))
                    .unwrap_or(&message.sender);
                Self {
                    title: format!("Reply to {author}"),
                    excerpt: Some(
                        message
                            .body()
                            .split_whitespace()
                            .flat_map(|word| word.chars().chain(std::iter::once(' ')))
                            .take(140)
                            .collect(),
                    ),
                }
            }
            None => Self {
                title: "Original message unavailable".into(),
                excerpt: None,
            },
        }
    }

    pub(crate) fn render(self, palette: Palette) -> impl IntoElement {
        div()
            .min_w(px(0.))
            .w_full()
            .h(px(dimension::MESSAGE_REPLY_CONTEXT))
            .border_l_2()
            .border_color(rgb(palette.border_strong))
            .pl(px(space::SM))
            .flex()
            .flex_col()
            .justify_center()
            .text_color(rgb(palette.text_muted))
            .text_size(px(typography::SECTION))
            .line_height(px(15.))
            .child(
                div()
                    .truncate()
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(self.title),
            )
            .children(self.excerpt.map(|excerpt| div().truncate().child(excerpt)))
    }
}
