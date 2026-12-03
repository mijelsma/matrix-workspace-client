use std::sync::Arc;

use gpui_kit::{FontWeight, IntoElement, ObjectFit, RenderImage, div, img, prelude::*, px, rgb};

use crate::design::tokens::{color::Palette, dimension, radius, typography};

pub(super) fn initials(name: &str) -> String {
    name.trim_start_matches('@')
        .split_whitespace()
        .filter_map(|part| part.chars().next())
        .take(2)
        .flat_map(char::to_uppercase)
        .collect()
}

pub(super) fn sidebar_avatar(initials: String, online: bool, palette: Palette) -> impl IntoElement {
    div()
        .relative()
        .size(px(22.))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(radius::SM))
        .bg(rgb(palette.accent_soft))
        .text_color(rgb(palette.accent))
        .text_size(px(typography::SECTION))
        .font_weight(FontWeight::SEMIBOLD)
        .child(initials)
        .when(online, |avatar| {
            avatar.child(
                div()
                    .absolute()
                    .right(px(-2.))
                    .bottom(px(-2.))
                    .size(px(7.))
                    .rounded_full()
                    .border_1()
                    .border_color(rgb(palette.nav_sidebar))
                    .bg(rgb(palette.success)),
            )
        })
}

pub(crate) fn profile_avatar(
    label: &str,
    picture: Option<Arc<RenderImage>>,
    palette: Palette,
) -> impl IntoElement {
    div()
        .size(px(dimension::PROFILE_AVATAR))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .overflow_hidden()
        .rounded(px(radius::MD))
        .bg(rgb(palette.accent_soft))
        .text_color(rgb(palette.accent))
        .text_size(px(typography::TITLE))
        .font_weight(FontWeight::SEMIBOLD)
        .child(picture.map_or_else(
            || div().child(initials(label)).into_any_element(),
            |image| {
                img(image)
                    .size_full()
                    .rounded(px(radius::MD))
                    .object_fit(ObjectFit::Cover)
                    .into_any_element()
            },
        ))
}
