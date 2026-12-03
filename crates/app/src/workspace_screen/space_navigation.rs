use std::collections::HashMap;

use gpui_kit::{
    Anchor, App, Context, FocusHandle, IntoElement, Window,
    assets::IconName,
    component::{
        button::{Button, ButtonCustomVariant, ButtonVariants as _},
        menu::{DropdownMenu as _, PopupMenuItem},
    },
    div, point,
    prelude::*,
    px,
};
use matrix_workspace_core::{MatrixSpace, Room, RoomKind};

use super::WorkspaceScreen;
use crate::design::{
    components::{SidebarSpaceChild, SidebarSpaceScope},
    tokens::space,
};

pub(super) struct SpaceNavigation {
    joined: Vec<MatrixSpace>,
    current_id: Option<String>,
    focus: FocusHandle,
}

impl SpaceNavigation {
    pub(super) fn new(cx: &App) -> Self {
        Self {
            joined: Vec::new(),
            current_id: None,
            focus: cx.focus_handle(),
        }
    }

    pub(super) fn reconcile(&mut self, joined: Vec<MatrixSpace>) {
        self.joined = joined;
        if self.current().is_none() {
            self.current_id = None;
        }
    }

    fn current(&self) -> Option<&MatrixSpace> {
        self.space(self.current_id.as_deref()?)
    }

    fn space(&self, id: &str) -> Option<&MatrixSpace> {
        self.joined.iter().find(|space| space.id == id)
    }

    pub(super) fn reveal_room(&mut self, room: &Room) {
        if room.kind == RoomKind::Channel
            && self
                .current()
                .is_some_and(|space| !space.child_ids.contains(&room.id))
        {
            self.current_id = None;
        }
    }
}

impl WorkspaceScreen {
    pub(super) fn space_controls(
        &self,
        style: ButtonCustomVariant,
        cx: &mut Context<Self>,
    ) -> Option<SidebarSpaceScope> {
        let navigation = &self.current_live_rooms(cx)?.spaces;
        if navigation.joined.is_empty() {
            return None;
        }

        let active = navigation.current();
        let label = active.map_or("All channels", |space| &space.name);
        let screen = cx.weak_entity();
        let choices: Vec<_> = navigation
            .joined
            .iter()
            .map(|space| (space.id.clone(), space.name.clone()))
            .collect();
        let selected = navigation.current_id.clone();
        let picker = Button::new("workspace-space-picker")
            .compact()
            .custom(style)
            .icon(IconName::Folder)
            .max_w_full()
            .label(label.to_owned())
            .dropdown_caret(true)
            .accessibility_label(format!("Matrix Spaces. Showing {label}"))
            .track_focus(&navigation.focus)
            .dropdown_menu_with_anchor(Anchor::TopLeft, move |menu, window, _| {
                let show_all = screen.clone();
                let mut menu = menu
                    .accessibility_label("Matrix Spaces")
                    .max_w(window.viewport_size().width - px(space::XL + space::LG))
                    .item(
                        PopupMenuItem::new("All channels")
                            .checked(selected.is_none())
                            .on_click(move |_, window, cx| {
                                let _ = show_all
                                    .update(cx, |screen, cx| screen.select_space(None, window, cx));
                            }),
                    )
                    .separator();
                for (space_id, name) in &choices {
                    let screen = screen.clone();
                    let id = space_id.clone();
                    menu = menu.item(
                        PopupMenuItem::new(name.clone())
                            .checked(selected.as_ref() == Some(&id))
                            .on_click(move |_, window, cx| {
                                let _ = screen.update(cx, |screen, cx| {
                                    screen.select_space(Some(id.clone()), window, cx)
                                });
                            }),
                    );
                }
                menu
            })
            .into_any_element();
        let children = active.map(|space| {
            let channels: HashMap<_, _> = self
                .workspace
                .rooms()
                .iter()
                .filter(|room| room.kind == RoomKind::Channel)
                .map(|room| (room.id.as_str(), room))
                .collect();
            space
                .child_ids
                .iter()
                .filter_map(|id| {
                    if let Some(subspace) = navigation.space(id) {
                        let child_id = subspace.id.clone();
                        let row = Button::new(format!("matrix-subspace:{child_id}"))
                            .compact()
                            .custom(style)
                            .icon(IconName::Folder)
                            .label(subspace.name.clone())
                            .accessibility_label(format!("Browse Space {}", subspace.name))
                            .on_click(cx.listener(move |screen, _, window, cx| {
                                screen.select_space(Some(child_id.clone()), window, cx);
                            }));
                        Some(SidebarSpaceChild::Space(
                            div()
                                .mx(px(space::SM))
                                .flex()
                                .flex_shrink_0()
                                .child(row.max_w_full())
                                .into_any_element(),
                        ))
                    } else {
                        channels
                            .get(id.as_str())
                            .map(|room| SidebarSpaceChild::Channel((*room).clone()))
                    }
                })
                .collect()
        });
        Some(SidebarSpaceScope { picker, children })
    }

    fn select_space(&mut self, id: Option<String>, window: &mut Window, cx: &mut Context<Self>) {
        if self.current_live_rooms(cx).is_none() {
            return;
        }
        let Some(live) = self.live_rooms.as_mut() else {
            return;
        };
        if id
            .as_deref()
            .is_none_or(|id| live.spaces.space(id).is_some())
        {
            live.spaces.current_id = id;
            self.sidebar_scroll.set_offset(point(px(0.), px(0.)));
            live.spaces.focus.focus(window, cx);
            cx.notify();
        }
    }
}
