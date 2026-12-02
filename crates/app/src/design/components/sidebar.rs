use std::rc::Rc;

use gpui_kit::{
    App, FontWeight, IntoElement, TestSupportExt as _, Window, base::Button, div, prelude::*, px,
    rgb,
};
use matrix_workspace_core::Room;

use crate::{
    DirectMessageItem,
    design::tokens::{color, dimension, radius, space, typography},
};

pub type SelectRoom = Rc<dyn Fn(String, &mut Window, &mut App)>;

pub fn conversation_sidebar(
    workspace_name: String,
    workspace_subtitle: Option<String>,
    rooms: Vec<Room>,
    selected_room_id: Option<String>,
    direct_messages: Vec<DirectMessageItem>,
    on_select: SelectRoom,
) -> impl IntoElement {
    let has_direct_messages = !direct_messages.is_empty();

    div()
        .id("conversation-sidebar")
        .test_support()
        .w(px(dimension::SIDEBAR))
        .h_full()
        .flex()
        .flex_col()
        .bg(rgb(color::NAV_SIDEBAR))
        .text_color(rgb(color::NAV_TEXT))
        .child(
            div()
                .h(px(dimension::HEADER))
                .px(px(space::LG))
                .flex()
                .items_center()
                .justify_between()
                .border_b_1()
                .border_color(rgb(color::NAV_HOVER))
                .child(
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
                                .text_color(rgb(color::NAV_MUTED))
                                .child(subtitle)
                        })),
                )
                .child(div().text_color(rgb(color::NAV_MUTED)).child("⌄")),
        )
        .child(
            div()
                .mx(px(space::MD))
                .mt(px(space::MD))
                .h(px(34.))
                .px(px(space::MD))
                .flex()
                .items_center()
                .gap(px(space::SM))
                .rounded(px(radius::SM))
                .bg(rgb(color::NAV_HOVER))
                .text_color(rgb(color::NAV_MUTED))
                .text_size(px(typography::META))
                .child("⌕")
                .child("Search workspace"),
        )
        .child(
            div()
                .px(px(space::LG))
                .pt(px(space::XL))
                .pb(px(space::SM))
                .flex()
                .items_center()
                .justify_between()
                .text_size(px(typography::SECTION))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(rgb(color::NAV_MUTED))
                .child("CHANNELS")
                .child("+"),
        )
        .children(rooms.into_iter().enumerate().map(|(index, room)| {
            let is_selected = selected_room_id.as_deref() == Some(room.id.as_str());
            let room_id = room.id.clone();
            let select = on_select.clone();
            Button::new(("room", index))
                .accessibility_label(format!("Open #{}", room.name))
                .mx(px(space::SM))
                .h(px(dimension::ROW))
                .px(px(space::SM))
                .flex()
                .items_center()
                .justify_between()
                .rounded(px(radius::SM))
                .cursor_pointer()
                .when(is_selected, |row| row.bg(rgb(color::NAV_ACTIVE)))
                .when(!is_selected, |row| {
                    row.hover(|style| style.bg(rgb(color::NAV_HOVER)))
                })
                .focus_visible(|style| style.border_2().border_color(rgb(color::FOCUS)))
                .on_click(move |_, window, cx| select(room_id.clone(), window, cx))
                .child(
                    div()
                        .min_w(px(0.))
                        .flex()
                        .items_center()
                        .gap(px(space::SM))
                        .font_weight(if room.unread_count > 0 {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::NORMAL
                        })
                        .child(div().text_color(rgb(color::NAV_MUTED)).child("#"))
                        .child(room.name),
                )
                .when(room.unread_count > 0, |row| {
                    row.child(
                        div()
                            .min_w(px(20.))
                            .h(px(20.))
                            .px(px(space::XS))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .bg(rgb(color::NAV_TEXT))
                            .text_color(rgb(color::NAV_SIDEBAR))
                            .text_size(px(typography::SECTION))
                            .child(room.unread_count.to_string()),
                    )
                })
        }))
        .when(has_direct_messages, |sidebar| {
            sidebar
                .child(
                    div()
                        .mt(px(space::XL))
                        .px(px(space::LG))
                        .pb(px(space::SM))
                        .text_size(px(typography::SECTION))
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(rgb(color::NAV_MUTED))
                        .child("DIRECT MESSAGES"),
                )
                .children(direct_messages.into_iter().map(direct_message))
        })
}

fn direct_message(item: DirectMessageItem) -> impl IntoElement {
    div()
        .mx(px(space::SM))
        .h(px(dimension::ROW))
        .px(px(space::SM))
        .flex()
        .items_center()
        .gap(px(space::SM))
        .rounded(px(radius::SM))
        .hover(|style| style.bg(rgb(color::NAV_HOVER)))
        .child(
            div()
                .relative()
                .size(px(22.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(radius::SM))
                .bg(rgb(color::ACCENT_SOFT))
                .text_color(rgb(color::ACCENT))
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
                            .border_color(rgb(color::NAV_SIDEBAR))
                            .bg(rgb(color::SUCCESS)),
                    )
                }),
        )
        .child(item.name)
}
