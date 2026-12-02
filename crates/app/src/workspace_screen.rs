use std::rc::Rc;

use gpui_kit::{Context, IntoElement, Render, Window, div, prelude::*, px, rgb, size};
use matrix_workspace_core::{Message, WorkspaceSnapshot};

const SIDEBAR_BACKGROUND: u32 = 0x3f0e40;
const SIDEBAR_ACTIVE: u32 = 0x1264a3;
const SIDEBAR_TEXT: u32 = 0xf8f8f8;
const SIDEBAR_MUTED: u32 = 0xcbb7cb;
const SURFACE: u32 = 0xffffff;
const BORDER: u32 = 0xe2e2e2;
const PRIMARY_TEXT: u32 = 0x1d1c1d;
const SECONDARY_TEXT: u32 = 0x616061;

pub struct WorkspaceScreen {
    workspace: WorkspaceSnapshot,
    timeline_scroll: gpui_kit::base::VirtualListScrollHandle,
}

impl WorkspaceScreen {
    pub fn new(workspace: WorkspaceSnapshot) -> Self {
        Self {
            workspace,
            timeline_scroll: gpui_kit::base::VirtualListScrollHandle::new(),
        }
    }
}

impl Render for WorkspaceScreen {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let selected_room_id = self.workspace.selected_room().map(|room| room.id.clone());
        let selected_room = self.workspace.selected_room().cloned();

        div()
            .id("workspace-shell")
            .size_full()
            .flex()
            .bg(rgb(SURFACE))
            .text_color(rgb(PRIMARY_TEXT))
            .child(
                div()
                    .w(px(272.))
                    .h_full()
                    .flex()
                    .flex_col()
                    .bg(rgb(SIDEBAR_BACKGROUND))
                    .text_color(rgb(SIDEBAR_TEXT))
                    .child(
                        div()
                            .h(px(64.))
                            .px_4()
                            .flex()
                            .items_center()
                            .border_b_1()
                            .border_color(rgb(0x5d2c5e))
                            .text_size(px(17.))
                            .child(self.workspace.name.clone()),
                    )
                    .child(
                        div()
                            .px_4()
                            .pt_5()
                            .pb_2()
                            .text_size(px(12.))
                            .text_color(rgb(SIDEBAR_MUTED))
                            .child("CHANNELS"),
                    )
                    .children(
                        self.workspace
                            .rooms()
                            .iter()
                            .enumerate()
                            .map(|(index, room)| {
                                let is_selected =
                                    selected_room_id.as_deref() == Some(room.id.as_str());
                                div()
                                    .id(("room", index))
                                    .h(px(36.))
                                    .px_4()
                                    .flex()
                                    .items_center()
                                    .justify_between()
                                    .when(is_selected, |element| element.bg(rgb(SIDEBAR_ACTIVE)))
                                    .child(format!("#  {}", room.name))
                                    .when(room.unread_count > 0, |element| {
                                        element.child(
                                            div()
                                                .px_2()
                                                .py_0p5()
                                                .rounded_full()
                                                .bg(rgb(SIDEBAR_TEXT))
                                                .text_color(rgb(SIDEBAR_BACKGROUND))
                                                .text_size(px(11.))
                                                .child(room.unread_count.to_string()),
                                        )
                                    })
                            }),
                    ),
            )
            .child(
                div()
                    .min_w(px(0.))
                    .h_full()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .children(selected_room.map(|room| {
                        let messages = Rc::new(room.messages);
                        let row_sizes = Rc::new(vec![size(px(960.), px(76.)); messages.len()]);

                        div().size_full().flex().flex_col().children([
                            div()
                                .h(px(64.))
                                .px_5()
                                .flex()
                                .flex_col()
                                .justify_center()
                                .border_b_1()
                                .border_color(rgb(BORDER))
                                .child(div().text_size(px(16.)).child(format!("# {}", room.name)))
                                .child(
                                    div()
                                        .mt_1()
                                        .text_size(px(12.))
                                        .text_color(rgb(SECONDARY_TEXT))
                                        .child(room.topic),
                                ),
                            div().min_h(px(0.)).flex_1().child(
                                gpui_kit::base::v_virtual_list(
                                    cx.entity(),
                                    "timeline",
                                    row_sizes,
                                    move |_, range, _, _| {
                                        range
                                            .map(|index| {
                                                message_row(index, messages[index].clone())
                                            })
                                            .collect()
                                    },
                                )
                                .track_scroll(&self.timeline_scroll),
                            ),
                            div()
                                .mx_5()
                                .mb_5()
                                .h(px(72.))
                                .px_4()
                                .flex()
                                .items_center()
                                .rounded_lg()
                                .border_1()
                                .border_color(rgb(0x8d8d8d))
                                .text_color(rgb(SECONDARY_TEXT))
                                .child(format!("Message #{}", room.name)),
                        ])
                    })),
            )
    }
}

fn message_row(index: usize, message: Message) -> impl IntoElement {
    div()
        .id(("message", index))
        .h(px(76.))
        .px_5()
        .py_3()
        .flex()
        .gap_3()
        .child(
            div()
                .size(px(36.))
                .flex()
                .items_center()
                .justify_center()
                .rounded_md()
                .bg(rgb(0xe8f5fa))
                .text_color(rgb(0x1264a3))
                .child(initials(&message.sender)),
        )
        .child(
            div()
                .min_w(px(0.))
                .flex_1()
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(message.sender.clone())
                        .child(
                            div()
                                .text_size(px(11.))
                                .text_color(rgb(SECONDARY_TEXT))
                                .child(message.timestamp.clone()),
                        ),
                )
                .child(div().mt_1().text_size(px(14.)).child(message.body.clone())),
        )
}

fn initials(name: &str) -> String {
    name.split_whitespace()
        .filter_map(|part| part.chars().next())
        .take(2)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_initials_from_the_first_two_words() {
        assert_eq!(initials("Maya Chen"), "MC");
        assert_eq!(initials("Riley"), "R");
    }
}
