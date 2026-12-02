use std::{collections::HashMap, rc::Rc};

use gpui_kit::component::input::TextareaState;
use gpui_kit::{Context, Entity, IntoElement, Render, Window, div, prelude::*, px, rgb, size};
use matrix_workspace_core::{Message, WorkspaceSnapshot};

use crate::{
    DirectMessageItem, MessageExtras, WorkspacePresentation, WorkspaceStatus,
    design::{
        components::{
            SelectRoom, composer, conversation_header, conversation_sidebar, message_row,
            status_banner, workspace_rail,
        },
        tokens::{breakpoint, color, radius, space, typography},
    },
};

pub struct WorkspaceScreen {
    workspace: WorkspaceSnapshot,
    workspace_subtitle: Option<String>,
    direct_messages: Vec<DirectMessageItem>,
    message_extras: Rc<HashMap<String, MessageExtras>>,
    room_member_counts: HashMap<String, u32>,
    status: Option<WorkspaceStatus>,
    timeline_scroll: gpui_kit::base::VirtualListScrollHandle,
    composer: Entity<TextareaState>,
}

impl WorkspaceScreen {
    pub fn new(
        presentation: WorkspacePresentation,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let WorkspacePresentation {
            workspace,
            workspace_subtitle,
            direct_messages,
            message_extras,
            room_member_counts,
            status,
        } = presentation;
        let placeholder = selected_room_placeholder(&workspace);
        let composer = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder(placeholder)
                .rows(2)
        });

        Self {
            workspace,
            workspace_subtitle,
            direct_messages,
            message_extras: Rc::new(message_extras),
            room_member_counts,
            status,
            timeline_scroll: gpui_kit::base::VirtualListScrollHandle::new(),
            composer,
        }
    }

    fn select_room(&mut self, room_id: String, window: &mut Window, cx: &mut Context<Self>) {
        if self.workspace.select_room(&room_id).is_err() {
            return;
        }

        let placeholder = selected_room_placeholder(&self.workspace);
        self.composer.update(cx, |state, cx| {
            state.set_placeholder(placeholder, window, cx)
        });
        cx.notify();
    }
}

impl Render for WorkspaceScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let width = window.viewport_size().width;
        let is_narrow = width < px(breakpoint::NARROW);
        let is_wide = width >= px(breakpoint::WIDE);
        let timeline_width = if is_wide {
            width
                - px(crate::design::tokens::dimension::WORKSPACE_RAIL)
                - px(crate::design::tokens::dimension::SIDEBAR)
        } else if is_narrow {
            width
        } else {
            width - px(crate::design::tokens::dimension::SIDEBAR)
        };
        let selected_room_id = self.workspace.selected_room().map(|room| room.id.clone());
        let selected_room = self.workspace.selected_room().cloned();
        let workspace_name = self.workspace.name.clone();
        let rooms = self.workspace.rooms().to_vec();
        let unread_count = self.workspace.total_unread_count();
        let entity = cx.entity();
        let on_select: SelectRoom = Rc::new(move |room_id, window, cx| {
            entity.update(cx, |screen, cx| screen.select_room(room_id, window, cx));
        });

        div()
            .id("workspace-shell")
            .size_full()
            .min_w(px(0.))
            .flex()
            .overflow_hidden()
            .bg(rgb(color::SURFACE))
            .text_color(rgb(color::TEXT))
            .when(is_wide, |shell| {
                shell.child(workspace_rail(workspace_name.clone(), unread_count))
            })
            .when(!is_narrow, |shell| {
                shell.child(conversation_sidebar(
                    workspace_name,
                    self.workspace_subtitle.clone(),
                    rooms,
                    selected_room_id,
                    self.direct_messages.clone(),
                    on_select,
                ))
            })
            .child(
                div()
                    .id("conversation-pane")
                    .min_w(px(0.))
                    .h_full()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .children(selected_room.map(|room| {
                        let room_name = room.name.clone();
                        let member_count = self.room_member_counts.get(&room.id).copied();
                        let messages = Rc::new(room.messages);
                        let message_extras = self.message_extras.clone();
                        let row_sizes = Rc::new(
                            messages
                                .iter()
                                .map(|message| {
                                    let has_accessories = message_extras
                                        .get(&message.id)
                                        .is_some_and(MessageExtras::has_accessories);
                                    size(
                                        timeline_width,
                                        px(timeline_row_height(
                                            message,
                                            is_narrow,
                                            timeline_width,
                                            has_accessories,
                                        )),
                                    )
                                })
                                .collect::<Vec<_>>(),
                        );

                        div()
                            .size_full()
                            .flex()
                            .flex_col()
                            .child(conversation_header(
                                room.name,
                                room.topic,
                                member_count,
                                is_narrow,
                            ))
                            .children(self.status.map(status_banner))
                            .child(if messages.is_empty() {
                                empty_conversation(room_name.clone()).into_any_element()
                            } else {
                                div()
                                    .id("timeline")
                                    .min_h(px(0.))
                                    .flex_1()
                                    .bg(rgb(color::SURFACE))
                                    .child(
                                        gpui_kit::base::v_virtual_list(
                                            cx.entity(),
                                            "timeline-list",
                                            row_sizes,
                                            move |_, range, _, _| {
                                                range
                                                    .map(|index| {
                                                        message_row(
                                                            index,
                                                            messages[index].clone(),
                                                            message_extras
                                                                .get(&messages[index].id)
                                                                .cloned()
                                                                .unwrap_or_default(),
                                                            is_narrow,
                                                            timeline_width,
                                                        )
                                                    })
                                                    .collect()
                                            },
                                        )
                                        .track_scroll(&self.timeline_scroll),
                                    )
                                    .into_any_element()
                            })
                            .child(composer(self.composer.clone(), room_name, is_narrow))
                    })),
            )
    }
}

fn selected_room_placeholder(workspace: &WorkspaceSnapshot) -> String {
    workspace
        .selected_room()
        .map(|room| format!("Message #{}", room.name))
        .unwrap_or_else(|| "Write a message".into())
}

fn timeline_row_height(
    message: &Message,
    narrow: bool,
    timeline_width: gpui_kit::Pixels,
    has_accessories: bool,
) -> f32 {
    let characters_per_line = if narrow {
        46
    } else if timeline_width < px(700.) {
        56
    } else {
        82
    };
    let lines = message
        .body
        .chars()
        .count()
        .div_ceil(characters_per_line)
        .max(1);
    let decoration = if has_accessories { 30. } else { 0. };
    (70. + (lines.saturating_sub(1) as f32 * 21.) + decoration).clamp(82., 166.)
}

fn empty_conversation(room_name: String) -> impl IntoElement {
    div()
        .id("empty-conversation")
        .min_h(px(0.))
        .flex_1()
        .flex()
        .items_center()
        .justify_center()
        .bg(rgb(color::SURFACE_SUBTLE))
        .child(
            div()
                .max_w(px(380.))
                .p(px(space::XXL))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(space::SM))
                .rounded(px(radius::LG))
                .border_1()
                .border_color(rgb(color::BORDER))
                .bg(rgb(color::SURFACE))
                .text_align(gpui_kit::TextAlign::Center)
                .child(
                    div()
                        .text_size(px(28.))
                        .text_color(rgb(color::ACCENT))
                        .child("#"),
                )
                .child(
                    div()
                        .text_size(px(typography::TITLE))
                        .child(format!("Start #{room_name}")),
                )
                .child(
                    div()
                        .text_size(px(typography::BODY))
                        .text_color(rgb(color::TEXT_MUTED))
                        .child("This channel is ready for its first message."),
                ),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn message_rows_grow_for_longer_content_and_narrow_widths() {
        let message = Message::new("id", "Maya Chen", "09:12", "a".repeat(150));

        assert!(
            timeline_row_height(&message, true, px(620.), false)
                > timeline_row_height(&message, false, px(868.), false)
        );
    }
}
