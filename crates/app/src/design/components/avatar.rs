use std::sync::Arc;

use gpui_kit::{
    Div, FontWeight, IntoElement, ObjectFit, RenderImage, TestSupportExt as _, div, img,
    prelude::*, px, rgb,
};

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
    avatar_face(initials, None, AvatarSize::Compact, palette)
        .relative()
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

pub(crate) enum AvatarSize {
    Compact,
    Profile,
}

pub(crate) fn profile_avatar(
    label: &str,
    picture: Option<Arc<RenderImage>>,
    size: AvatarSize,
    palette: Palette,
) -> impl IntoElement {
    avatar_face(initials(label), picture, size, palette)
}

fn avatar_face(
    initials: String,
    picture: Option<Arc<RenderImage>>,
    size: AvatarSize,
    palette: Palette,
) -> Div {
    let (size, corner, text) = match size {
        AvatarSize::Compact => (dimension::COMPACT_AVATAR, radius::SM, typography::SECTION),
        AvatarSize::Profile => (dimension::PROFILE_AVATAR, radius::MD, typography::TITLE),
    };
    div()
        .size(px(size))
        .flex_shrink_0()
        .flex()
        .items_center()
        .justify_center()
        .rounded(px(corner))
        .bg(rgb(palette.accent_soft))
        .text_color(rgb(palette.accent))
        .text_size(px(text))
        .font_weight(FontWeight::SEMIBOLD)
        .map(|avatar| match picture {
            None => avatar.child(initials),
            Some(image) => avatar.child(
                img(image)
                    .size_full()
                    .rounded(px(corner))
                    .object_fit(ObjectFit::Cover)
                    .id("avatar-photo")
                    .test_support(),
            ),
        })
}
