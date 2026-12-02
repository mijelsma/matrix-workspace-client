use gpui_kit::{FontWeight, IntoElement, div, prelude::*, px, rgb};

use crate::design::tokens::{color, dimension, radius, space, typography};

pub fn conversation_header(
    name: String,
    topic: String,
    member_count: Option<u32>,
    narrow: bool,
) -> impl IntoElement {
    let member_action = (!narrow)
        .then(|| member_count.map(|count| format!("◉  {count} members")))
        .flatten();

    div()
        .id("conversation-header")
        .h(px(dimension::HEADER))
        .px(px(if narrow { space::LG } else { space::XXL }))
        .flex()
        .items_center()
        .justify_between()
        .border_b_1()
        .border_color(rgb(color::BORDER))
        .bg(rgb(color::SURFACE))
        .child(
            div()
                .min_w(px(0.))
                .flex()
                .items_center()
                .gap(px(space::MD))
                .when(narrow, |header| {
                    header.child(
                        div()
                            .size(px(34.))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded(px(radius::SM))
                            .border_1()
                            .border_color(rgb(color::BORDER))
                            .text_color(rgb(color::TEXT_MUTED))
                            .child("☰"),
                    )
                })
                .child(
                    div()
                        .min_w(px(0.))
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(
                            div()
                                .text_size(px(typography::TITLE))
                                .font_weight(FontWeight::SEMIBOLD)
                                .child(format!("# {name}")),
                        )
                        .child(
                            div()
                                .text_size(px(typography::META))
                                .text_color(rgb(color::TEXT_MUTED))
                                .child(topic),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .items_center()
                .gap(px(space::SM))
                .children(member_action.map(header_action))
                .child(header_action("⌕".into()))
                .child(header_action("⋯".into())),
        )
}

fn header_action(label: String) -> impl IntoElement {
    div()
        .h(px(32.))
        .px(px(space::SM))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(radius::SM))
        .border_1()
        .border_color(rgb(color::BORDER))
        .text_color(rgb(color::TEXT_MUTED))
        .text_size(px(typography::META))
        .hover(|style| style.bg(rgb(color::SURFACE_HOVER)))
        .child(label)
}
