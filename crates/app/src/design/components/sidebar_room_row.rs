use gpui_kit::{
    App, FocusHandle, FontWeight, IntoElement, Pixels, RenderOnce, ScrollHandle, Subscription,
    Window,
    assets::IconName,
    base::Button,
    component::{Icon, Sizable as _},
    div,
    prelude::*,
    px, rgb,
};
use matrix_workspace_core::{Room, RoomKind};

use super::{
    avatar::{initials, sidebar_avatar},
    sidebar::SelectRoom,
};
use crate::{
    design::tokens::{color::Palette, radius, space, typography},
    presentation::conversation_label,
};

#[derive(IntoElement)]
pub(super) struct SidebarRoomRow {
    pub(super) index: usize,
    pub(super) scroll_index: usize,
    pub(super) room: Room,
    pub(super) is_selected: bool,
    pub(super) on_select: SelectRoom,
    pub(super) palette: Palette,
    pub(super) scroll: ScrollHandle,
    pub(super) height: Pixels,
}

struct RowFocus {
    handle: FocusHandle,
    _reveal: Subscription,
}

impl RenderOnce for SidebarRoomRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            index,
            scroll_index,
            room,
            is_selected,
            on_select,
            palette,
            scroll,
            height,
        } = self;
        let focus = window.use_keyed_state(("sidebar-room-focus", index), cx, |window, cx| {
            let handle = cx.focus_handle();
            let reveal = window.on_focus_in(&handle, cx, move |window, cx| {
                scroll.scroll_to_item(scroll_index);
                // Focus listeners run during drawing. Schedule the reveal
                // after this frame so the scroll range can be recomputed.
                window.defer(cx, |window, _| window.refresh());
            });
            RowFocus {
                handle,
                _reveal: reveal,
            }
        });
        let focus = &focus.read(cx).handle;
        Button::new(("room", index))
            .track_focus(focus)
            .accessibility_label(format!("Open {}", conversation_label(&room)))
            .mx(px(space::SM))
            .h(height)
            .flex_shrink_0()
            .px(px(space::SM))
            .flex()
            .items_center()
            .justify_between()
            .rounded(px(radius::SM))
            .cursor_pointer()
            .when(is_selected, |row| row.bg(rgb(palette.nav_active)))
            .when(!is_selected, |row| {
                row.hover(|style| style.bg(rgb(palette.nav_hover)))
            })
            .focus_visible(|style| style.border_2().border_color(rgb(palette.focus)))
            .on_click(move |_, window, cx| on_select(room.id.clone(), window, cx))
            .child(
                div()
                    .min_w(px(0.))
                    .flex()
                    .items_center()
                    .gap(px(space::SM))
                    .font_weight(if room.read_state.unread_count > 0 {
                        FontWeight::SEMIBOLD
                    } else {
                        FontWeight::NORMAL
                    })
                    .child(match room.kind {
                        RoomKind::Channel => div()
                            .flex_shrink_0()
                            .text_color(rgb(palette.nav_muted))
                            .child("#")
                            .into_any_element(),
                        RoomKind::Direct => {
                            sidebar_avatar(initials(&room.name), false, palette).into_any_element()
                        }
                        RoomKind::Group => Icon::new(IconName::Users)
                            .small()
                            .text_color(rgb(palette.nav_muted))
                            .into_any_element(),
                    })
                    .child(div().min_w(px(0.)).truncate().child(room.name)),
            )
            .when(room.read_state.unread_count > 0, |row| {
                row.child(
                    div()
                        .min_w(px(20.))
                        .flex_shrink_0()
                        .h(px(20.))
                        .px(px(space::XS))
                        .flex()
                        .items_center()
                        .justify_center()
                        .rounded_full()
                        .bg(rgb(palette.nav_text))
                        .text_color(rgb(palette.nav_sidebar))
                        .text_size(px(typography::SECTION))
                        .child(room.read_state.unread_count.to_string()),
                )
            })
    }
}
