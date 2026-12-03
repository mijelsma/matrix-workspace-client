use std::rc::Rc;

use gpui_kit::{
    AnyElement, App, FontWeight, IntoElement, Pixels, ScrollHandle, TestSupportExt as _, Window,
    assets::IconName,
    component::{Icon, Sizable as _},
    div,
    prelude::*,
    px, rgb,
};
use matrix_workspace_core::Room;

use super::sidebar_room_row::SidebarRoomRow;
use crate::{
    DirectMessageItem,
    design::tokens::{color::Palette, dimension, radius, space, typography},
};

pub type SelectRoom = Rc<dyn Fn(String, &mut Window, &mut App)>;

pub(crate) struct SidebarLayout {
    pub(crate) back: Option<AnyElement>,
    pub(crate) workspace_control: Option<AnyElement>,
    pub(crate) palette: Palette,
    pub(crate) scroll: ScrollHandle,
}

pub(crate) fn conversation_sidebar(
    workspace_name: String,
    workspace_subtitle: Option<String>,
    rooms: Vec<Room>,
    selected_room_id: Option<String>,
    direct_messages: Vec<DirectMessageItem>,
    on_select: SelectRoom,
    layout: SidebarLayout,
) -> impl IntoElement {
    let SidebarLayout {
        back,
        workspace_control,
        palette,
        scroll,
    } = layout;
    let fills_window = back.is_some();
    let row_height = px(if fills_window {
        dimension::CONVERSATION_ROW_NARROW
    } else {
        dimension::CONVERSATION_ROW
    });
    let has_direct_messages = !direct_messages.is_empty();

    div()
        .id("conversation-sidebar")
        .test_support()
        .when(fills_window, |sidebar| sidebar.w_full())
        .when(!fills_window, |sidebar| sidebar.w(px(dimension::SIDEBAR)))
        .h_full()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .bg(rgb(palette.nav_sidebar))
        .text_color(rgb(palette.nav_text))
        .child(
            div()
                .h(px(dimension::HEADER))
                .px(px(space::LG))
                .flex()
                .flex_shrink_0()
                .items_center()
                .justify_between()
                .border_b_1()
                .border_color(rgb(palette.nav_hover))
                .child(workspace_control.unwrap_or_else(|| {
                    div()
                        .min_w(px(0.))
                        .flex()
                        .flex_col()
                        .gap(px(2.))
                        .child(
                            div()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_size(px(16.))
                                .child(workspace_name),
                        )
                        .children(workspace_subtitle.map(|subtitle| {
                            div()
                                .text_size(px(typography::SECTION))
                                .text_color(rgb(palette.nav_muted))
                                .child(subtitle)
                        }))
                        .into_any_element()
                }))
                .children(back),
        )
        .child(
            div()
                .mx(px(space::MD))
                .mt(px(space::MD))
                .h(px(34.))
                .flex_shrink_0()
                .px(px(space::MD))
                .flex()
                .items_center()
                .gap(px(space::SM))
                .rounded(px(radius::SM))
                .bg(rgb(palette.nav_hover))
                .text_color(rgb(palette.nav_muted))
                .text_size(px(typography::META))
                .child(Icon::new(IconName::Search).small())
                .child("Search workspace"),
        )
        .child(
            div()
                .px(px(space::LG))
                .pt(px(space::XL))
                .pb(px(space::SM))
                .flex()
                .flex_shrink_0()
                .items_center()
                .justify_between()
                .text_size(px(typography::SECTION))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(palette.nav_muted))
                .child("Channels")
                .child("+"),
        )
        .child(
            div()
                .id("conversation-sidebar-list")
                .test_support()
                .min_h(px(0.))
                .flex_1()
                .flex()
                .flex_col()
                .overflow_y_scroll()
                .track_scroll(&scroll)
                .children(
                    rooms
                        .into_iter()
                        .enumerate()
                        .map(|(index, room)| SidebarRoomRow {
                            index,
                            is_selected: selected_room_id.as_deref() == Some(room.id.as_str()),
                            room,
                            on_select: on_select.clone(),
                            palette,
                            scroll: scroll.clone(),
                            height: row_height,
                        }),
                )
                .when(has_direct_messages, |sidebar| {
                    sidebar
                        .child(
                            div()
                                .mt(px(space::XL))
                                .px(px(space::LG))
                                .pb(px(space::SM))
                                .text_size(px(typography::SECTION))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(rgb(palette.nav_muted))
                                .child("Direct messages"),
                        )
                        .children(
                            direct_messages
                                .into_iter()
                                .map(|item| direct_message(item, row_height, palette)),
                        )
                }),
        )
}

fn direct_message(item: DirectMessageItem, height: Pixels, palette: Palette) -> impl IntoElement {
    div()
        .mx(px(space::SM))
        .h(height)
        .flex_shrink_0()
        .px(px(space::SM))
        .flex()
        .items_center()
        .gap(px(space::SM))
        .rounded(px(radius::SM))
        .hover(|style| style.bg(rgb(palette.nav_hover)))
        .child(
            div()
                .relative()
                .size(px(22.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(radius::SM))
                .bg(rgb(palette.accent_soft))
                .text_color(rgb(palette.accent))
                .text_size(px(typography::SECTION))
                .font_weight(FontWeight::SEMIBOLD)
                .child(item.initial)
                .when(item.online, |avatar| {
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
                }),
        )
        .child(item.name)
}
