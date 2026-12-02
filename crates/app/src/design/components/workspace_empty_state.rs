use gpui_kit::{
    FontWeight, IntoElement, Role, TestSupportExt as _,
    assets::IconName,
    component::{Icon, Sizable as _},
    div,
    prelude::*,
    px, rgb,
};

use crate::design::tokens::{color::Palette, radius, space, typography};

pub(crate) enum WorkspaceEmptyState {
    Workspace,
    Unselected,
    Channel,
}

pub(crate) fn workspace_empty_state(
    state: WorkspaceEmptyState,
    palette: Palette,
) -> impl IntoElement {
    let (id, icon, title, detail) = match state {
        WorkspaceEmptyState::Workspace => (
            "workspace-without-channels",
            IconName::House,
            "No channels to show",
            None,
        ),
        WorkspaceEmptyState::Unselected => (
            "workspace-without-selection",
            IconName::Menu,
            "No channel selected",
            Some("Choose a channel to see its messages."),
        ),
        WorkspaceEmptyState::Channel => (
            "channel-without-messages",
            IconName::MessageSquare,
            "No messages yet",
            None,
        ),
    };

    div()
        .id(id)
        .test_support()
        .role(Role::Status)
        .aria_label(title)
        .min_h(px(0.))
        .flex_1()
        .flex()
        .items_center()
        .justify_center()
        .p(px(space::LG))
        .bg(rgb(palette.surface_subtle))
        .child(
            div()
                .max_w(px(380.))
                .p(px(space::XL))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(space::SM))
                .rounded(px(radius::LG))
                .border_1()
                .border_color(rgb(palette.border))
                .bg(rgb(palette.surface))
                .text_align(gpui_kit::TextAlign::Center)
                .child(Icon::new(icon).large().text_color(rgb(palette.accent)))
                .child(
                    div()
                        .text_size(px(typography::TITLE))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(title),
                )
                .children(detail.map(|detail| {
                    div()
                        .text_size(px(typography::BODY))
                        .text_color(rgb(palette.text_muted))
                        .child(detail)
                })),
        )
}
