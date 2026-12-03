use std::hash::{DefaultHasher, Hash, Hasher};

use gpui_kit::component::{
    button::{Button, ButtonVariants as _},
    menu::{DropdownMenu as _, PopupMenuItem},
    text::TextView,
};
use gpui_kit::{
    Anchor, AnyElement, App, FontWeight, IntoElement, Pixels, TestSupportExt as _, div, prelude::*,
    px, rgb,
};
use matrix_workspace_core::{Message, is_message_link};

use super::{attachment_card, avatar::initials};

use crate::{
    MessageExtras,
    design::tokens::{color::Palette, dimension, radius, space, typography},
};

pub(crate) const MESSAGE_ROW_HOVER_GROUP: &str = "message-row";

pub(crate) enum MessageBodyFormat {
    Matrix,
    PreviewMarkdown,
}

pub(crate) struct MessageRowStyle {
    pub(crate) narrow: bool,
    pub(crate) width: Pixels,
    pub(crate) palette: Palette,
    pub(crate) format: MessageBodyFormat,
}

#[derive(Default)]
pub(crate) struct MessageRowAccessories {
    pub(crate) action: Option<AnyElement>,
    pub(crate) reply: Option<AnyElement>,
    pub(crate) reaction_chips: Vec<AnyElement>,
    pub(crate) attachment: Option<AnyElement>,
}

pub(crate) fn message_row(
    index: usize,
    message: Message,
    extras: MessageExtras,
    style: MessageRowStyle,
    accessories: MessageRowAccessories,
) -> impl IntoElement {
    let MessageRowStyle {
        narrow,
        width: row_width,
        palette,
        format,
    } = style;
    let MessageRowAccessories {
        action,
        reply,
        reaction_chips,
        attachment,
    } = accessories;
    let edited = message.is_edited();
    let redacted = message.is_redacted();
    let (avatar_background, avatar_text) = avatar_colors(&message.sender, palette);
    let sender_initials = initials(message.author_label());
    let available_body_width = available_body_width(narrow, row_width);
    let body_width = message_body_width(narrow, row_width);
    let body = if let Some(attachment) = attachment {
        attachment
    } else if let Some(file) = message.attachment() {
        attachment_card(file, palette).into_any_element()
    } else {
        let body = match (redacted, format) {
            (true, _) => TextView::html("message-body", "<p>Message deleted</p>"),
            (false, MessageBodyFormat::Matrix) => {
                let html = message.formatted_body().map_or_else(
                    || plain_text_document(message.body()),
                    |formatted| formatted.html().to_owned(),
                );
                TextView::html("message-body", html)
            }
            (false, MessageBodyFormat::PreviewMarkdown) => {
                TextView::markdown("message-body", message.body().to_owned())
            }
        };
        body.link(|link, _| is_message_link(link.url.as_str()).then(|| link.clone()))
            .on_link_click(|url, _, _, cx| {
                if is_message_link(url.as_str()) {
                    open_message_link(url.as_str(), cx);
                }
            })
            .selectable(true)
            .scrollable(false)
            .w(body_width)
            .max_w(body_width)
            .min_w(px(0.))
            .whitespace_normal()
            .text_size(px(typography::BODY))
            .when(redacted, |text| text.text_color(rgb(palette.text_muted)))
            .line_height(px(dimension::MESSAGE_LINE))
            .into_any_element()
    };
    let mut content = div()
        .id(("message-content", index))
        .test_support()
        .w(available_body_width)
        .max_w(available_body_width)
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(space::XS))
        .child(
            div()
                .when(action.is_some(), |header| {
                    header.pr(px(dimension::MESSAGE_ACTION))
                })
                .flex()
                .items_center()
                .gap(px(space::SM))
                .child(
                    div()
                        .min_w(px(0.))
                        .truncate()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_size(px(typography::BODY))
                        .child(message.author_label().to_owned()),
                )
                .child(message_details(&message, palette))
                .children(edited.then(|| {
                    div()
                        .flex_shrink_0()
                        .text_size(px(typography::SECTION))
                        .text_color(rgb(palette.text_muted))
                        .child("Edited")
                })),
        )
        .children(reply)
        .child(body);

    let reactions = if reaction_chips.is_empty() {
        extras
            .reactions
            .into_iter()
            .map(|label| reaction_pill(label, palette, false).into_any_element())
            .collect()
    } else {
        reaction_chips
    };
    if !reactions.is_empty() {
        content = content.child(
            div()
                .id("message-reactions")
                .h(px(26.))
                .mt(px(space::XS))
                .flex()
                .gap(px(space::SM))
                .overflow_x_scroll()
                .restrict_scroll_to_axis()
                .children(reactions),
        );
    }

    if let Some(summary) = extras.thread_summary {
        content = content.child(
            div()
                .mt(px(space::XS))
                .text_color(rgb(palette.accent))
                .text_size(px(typography::META))
                .font_weight(FontWeight::SEMIBOLD)
                .child(summary),
        );
    }

    div()
        .id(gpui_kit::SharedString::from(message.id))
        .group(MESSAGE_ROW_HOVER_GROUP)
        .relative()
        .h_full()
        .min_w(px(0.))
        .px(px(if narrow { space::LG } else { space::XXL }))
        .py(px(space::SM))
        .flex()
        .gap(px(space::MD))
        .hover(|style| style.bg(rgb(palette.surface_hover)))
        .child(
            div()
                .size(px(dimension::AVATAR))
                .flex_shrink_0()
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(radius::MD))
                .bg(rgb(avatar_background))
                .text_color(rgb(avatar_text))
                .text_size(px(typography::BODY))
                .font_weight(FontWeight::SEMIBOLD)
                .child(sender_initials),
        )
        .child(content)
        .children(action.map(|action| {
            div()
                .absolute()
                .right(px(space::SM))
                .top(px(space::XS))
                .child(action)
        }))
}

fn message_details(message: &Message, palette: Palette) -> AnyElement {
    let full = message.timestamp.full();
    let compact = message.timestamp.compact();
    if full == compact {
        return div()
            .flex_shrink_0()
            .text_size(px(typography::META))
            .text_color(rgb(palette.text_muted))
            .child(full.to_owned())
            .into_any_element();
    }
    let full = full.to_owned();
    let sender = message.sender.clone();
    Button::new("message-details")
        .ghost()
        .compact()
        .flex_shrink_0()
        .h(px(space::XL))
        .px(px(space::XS))
        .text_size(px(typography::META))
        .text_color(rgb(palette.text_muted))
        .label(compact.to_owned())
        .accessibility_label(format!("Message details · {full}"))
        .tooltip(format!("{full} · {sender}"))
        .dropdown_menu_with_anchor(Anchor::TopLeft, move |menu, _, _| {
            menu.accessibility_label("Message details")
                .item(PopupMenuItem::label(full.clone()))
                .item(PopupMenuItem::label(sender.clone()))
        })
        .into_any_element()
}

pub(crate) fn message_body_width(narrow: bool, row_width: Pixels) -> Pixels {
    available_body_width(narrow, row_width).min(px(760.))
}

fn available_body_width(narrow: bool, row_width: Pixels) -> Pixels {
    let horizontal_padding = if narrow { space::LG } else { space::XXL } * 2.;
    (row_width - px(horizontal_padding + dimension::AVATAR + space::MD)).max(px(1.))
}

#[cfg(not(target_family = "wasm"))]
fn open_message_link(url: &str, cx: &mut App) {
    cx.open_url(url);
}

#[cfg(target_family = "wasm")]
fn open_message_link(url: &str, _: &mut App) {
    if let Some(window) = web_sys::window() {
        let _ = window.open_with_url_and_target_and_features(url, "_blank", "noopener,noreferrer");
    }
}

fn plain_text_document(text: &str) -> String {
    // TextView has selectable Markdown and HTML modes. Escape the remote text
    // before putting it inside a text node to keep markup and images inert.
    let escaped = text
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    format!("<p>{}</p>", escaped.replace('\n', "<br>"))
}

fn avatar_colors(sender: &str, palette: Palette) -> (u32, u32) {
    let colors = [
        (palette.avatar_blue, palette.avatar_blue_text),
        (palette.avatar_gold, palette.avatar_gold_text),
        (palette.avatar_green, palette.avatar_green_text),
        (palette.avatar_lilac, palette.avatar_lilac_text),
    ];
    let mut hash = DefaultHasher::new();
    sender.hash(&mut hash);
    colors[(hash.finish() % colors.len() as u64) as usize]
}

pub(crate) fn reaction_pill(label: String, palette: Palette, selected: bool) -> impl IntoElement {
    div()
        .flex_shrink_0()
        .h(px(24.))
        .px(px(space::SM))
        .flex()
        .items_center()
        .rounded_full()
        .border_1()
        .border_color(rgb(if selected {
            palette.accent
        } else {
            palette.border
        }))
        .bg(rgb(if selected {
            palette.accent_soft
        } else {
            palette.surface_subtle
        }))
        .text_size(px(typography::META))
        .child(label)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_initials_from_the_first_two_words() {
        assert_eq!(initials("Maya Chen"), "MC");
        assert_eq!(initials("Riley"), "R");
        assert_eq!(initials("@alice:example.org"), "A");
    }

    #[test]
    fn remote_message_markup_remains_literal() {
        assert_eq!(
            plain_text_document("<img src=\"url\"> & **text**\nnext"),
            "<p>&lt;img src=\"url\"&gt; &amp; **text**<br>next</p>",
        );
    }
}
