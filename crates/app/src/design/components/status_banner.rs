use gpui_kit::{FontWeight, IntoElement, TestSupportExt as _, div, prelude::*, px, rgb};

use crate::{
    WorkspaceStatus,
    design::tokens::{color, space, typography},
};

pub fn status_banner(kind: WorkspaceStatus) -> impl IntoElement {
    let (background, foreground, symbol, label) = match kind {
        WorkspaceStatus::Preview => (
            color::ACCENT_SOFT,
            color::ACCENT,
            "◇",
            "Preview mode · realistic synthetic conversation data",
        ),
        WorkspaceStatus::Offline => (
            color::WARNING_SOFT,
            color::WARNING,
            "↻",
            "You're offline · drafts remain available while we reconnect",
        ),
        WorkspaceStatus::Error => (
            color::DANGER_SOFT,
            color::DANGER,
            "!",
            "Messages could not refresh · Retry",
        ),
    };

    div()
        .id(("status-banner", kind as usize))
        .test_support()
        .h(px(32.))
        .px(px(space::LG))
        .flex()
        .items_center()
        .justify_center()
        .gap(px(space::SM))
        .bg(rgb(background))
        .text_color(rgb(foreground))
        .text_size(px(typography::META))
        .font_weight(FontWeight::MEDIUM)
        .child(symbol)
        .child(label)
}
