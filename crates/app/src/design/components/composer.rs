use gpui_kit::component::{
    Disableable as _,
    button::{Button, ButtonVariants as _},
    input::{Textarea, TextareaState},
};
use gpui_kit::{Entity, IntoElement, TestSupportExt as _, div, prelude::*, px, rgb};

use crate::design::tokens::{color::Palette, dimension, radius, space, typography};

pub fn composer(
    state: Entity<TextareaState>,
    room_name: String,
    narrow: bool,
    palette: Palette,
) -> impl IntoElement {
    div()
        .id("composer-region")
        .min_h(px(dimension::COMPOSER_MIN))
        .px(px(if narrow { space::LG } else { space::XXL }))
        .pt(px(space::SM))
        .pb(px(if narrow { space::MD } else { space::XL }))
        .bg(rgb(palette.surface))
        .child(
            div()
                .id("message-composer")
                .test_support()
                .overflow_hidden()
                .rounded(px(radius::MD))
                .border_1()
                .border_color(rgb(palette.border_strong))
                .bg(rgb(palette.surface))
                .child(
                    Textarea::new(&state)
                        .appearance(false)
                        .bordered(false)
                        .aria_label(format!("Message #{room_name}"))
                        .w_full()
                        .h(px(48.)),
                )
                .child(
                    div()
                        .h(px(40.))
                        .px(px(space::SM))
                        .flex()
                        .items_center()
                        .justify_between()
                        .border_t_1()
                        .border_color(rgb(palette.border))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(space::XS))
                                .child(Button::new("composer-add").compact().label("+"))
                                .child(Button::new("composer-format").compact().label("Aa"))
                                .child(Button::new("composer-emoji").compact().label("☺")),
                        )
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(space::SM))
                                .child(
                                    div()
                                        .text_size(px(typography::SECTION))
                                        .text_color(rgb(palette.text_muted))
                                        .child("Shift+Enter for new line"),
                                )
                                .child(
                                    Button::new("composer-send")
                                        .primary()
                                        .compact()
                                        .disabled(true)
                                        .label("Send"),
                                ),
                        ),
                ),
        )
}
