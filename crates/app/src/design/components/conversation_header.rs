use gpui_kit::{AnyElement, FontWeight, IntoElement, div, prelude::*, px, rgb};

use crate::design::tokens::{color::Palette, dimension, radius, space, typography};

pub fn conversation_header(
    name: String,
    topic: String,
    member_count: Option<u32>,
    narrow: bool,
    appearance_control: Option<AnyElement>,
    palette: Palette,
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
        .gap(px(space::SM))
        .border_b_1()
        .border_color(rgb(palette.border))
        .bg(rgb(palette.surface))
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
                            .border_color(rgb(palette.border))
                            .text_color(rgb(palette.text_muted))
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
                                .truncate()
                                .child(format!("# {name}")),
                        )
                        .child(
                            div()
                                .text_size(px(typography::META))
                                .text_color(rgb(palette.text_muted))
                                .truncate()
                                .child(topic),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .flex_shrink_0()
                .items_center()
                .gap(px(space::SM))
                .children(member_action.map(|label| header_action(label, palette)))
                .child(header_action("⌕".into(), palette))
                .children(appearance_control),
        )
}

fn header_action(label: String, palette: Palette) -> impl IntoElement {
    div()
        .h(px(32.))
        .px(px(space::SM))
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(radius::SM))
        .border_1()
        .border_color(rgb(palette.border))
        .text_color(rgb(palette.text_muted))
        .text_size(px(typography::META))
        .hover(|style| style.bg(rgb(palette.surface_hover)))
        .child(label)
}
