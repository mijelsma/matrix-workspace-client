use std::{cell::Cell, rc::Rc};

use gpui_kit::{
    App, ClickEvent, Context, Entity, FocusHandle, Focusable, IntoElement, Render, Role,
    Subscription, Task, TestSupportExt as _, WeakEntity, Window,
    assets::IconName,
    component::{
        ActiveTheme as _, Disableable as _, WindowExt as _,
        button::{Button, ButtonCustomVariant, ButtonVariants as _},
        input::{Input, InputEvent, InputState},
    },
    div,
    prelude::*,
    px, rgb,
};
use matrix_workspace_core::{AuthenticatedAccount, DirectChatError, Room, RoomAccess};

use super::WorkspaceScreen;
use crate::design::tokens::{color, space, typography};

struct DirectMessageDialog {
    account: AuthenticatedAccount,
    source: Rc<dyn RoomAccess>,
    workspace: WeakEntity<WorkspaceScreen>,
    peer: Entity<InputState>,
    _submit: Subscription,
    opening: Option<Task<()>>,
    error: Option<DirectChatError>,
}

impl WorkspaceScreen {
    pub(super) fn start_direct_message_button(
        &self,
        style: ButtonCustomVariant,
        cx: &mut Context<Self>,
    ) -> Option<Button> {
        let live = self.current_live_rooms(cx)?;
        Some(
            Button::new("new-direct-message")
                .compact()
                .custom(style)
                .icon(IconName::Plus)
                .disabled(!live.is_loaded())
                .accessibility_label("New direct message")
                .on_click(cx.listener(|screen, _: &ClickEvent, window, cx| {
                    screen.open_direct_message_dialog(window, cx);
                })),
        )
    }

    fn open_direct_message_dialog(&self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(account) = self.active_account(cx).cloned() else {
            return;
        };
        let Some(live) = self.current_live_rooms(cx).filter(|live| live.is_loaded()) else {
            return;
        };
        let source = live.source.clone();
        let workspace = cx.weak_entity();
        let form = cx.new(|cx| DirectMessageDialog::new(account, source, workspace, window, cx));
        let initial_focus = Cell::new(true);
        window.open_dialog(cx, move |dialog, window, cx| {
            if initial_focus.replace(false) {
                form.read(cx)
                    .peer
                    .read(cx)
                    .focus_handle(cx)
                    .focus(window, cx);
            }
            let cancel = form.clone();
            dialog
                .title("New direct message")
                .max_w(window.viewport_size().width - px(space::XL))
                .on_ok(|_, _, _| false)
                .on_close(move |_, _, cx| cancel.update(cx, |form, _| form.opening = None))
                .child(form.clone())
        });
    }
}

impl DirectMessageDialog {
    fn new(
        account: AuthenticatedAccount,
        source: Rc<dyn RoomAccess>,
        workspace: WeakEntity<WorkspaceScreen>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let peer = cx.new(|cx| InputState::new(window, cx).placeholder("@person:example.org"));
        let submit = cx.subscribe_in(&peer, window, |form, _, event, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                form.submit(window, cx);
            }
        });
        Self {
            account,
            source,
            workspace,
            peer,
            _submit: submit,
            opening: None,
            error: None,
        }
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.opening.is_some() {
            return;
        }
        let user_id = self.peer.read(cx).value().trim().to_owned();
        if user_id.is_empty() {
            self.error = Some(DirectChatError::InvalidUserId);
            cx.notify();
            return;
        }
        self.error = None;
        let operation = self.source.open_direct_chat(self.account.clone(), user_id);
        self.opening = Some(cx.spawn_in(window, async move |form, cx| {
            let result = operation.await;
            let _ = form.update_in(cx, |form, window, cx| {
                if form.opening.take().is_none() {
                    return;
                }
                match result {
                    Ok(room) => {
                        if let Some(focus) = form.open_conversation(room, window, cx) {
                            window.close_dialog(cx);
                            window.defer(cx, move |window, cx| focus.focus(window, cx));
                        } else {
                            form.error = Some(DirectChatError::SessionChanged);
                        }
                    }
                    Err(error) => form.error = Some(error),
                }
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn open_conversation(
        &self,
        room: Room,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<FocusHandle> {
        self.workspace
            .update(cx, |workspace, cx| {
                if workspace.active_account(cx) != Some(&self.account) {
                    return None;
                }
                let room_id = room.id.clone();
                workspace.workspace.upsert_room(room);
                workspace.select_room(room_id, window, cx);
                Some(workspace.composer.read(cx).focus_handle(cx))
            })
            .ok()
            .flatten()
    }
}

impl Render for DirectMessageDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = color::for_dark_mode(cx.theme().is_dark());
        let error = self.error.map(|error| match error {
            DirectChatError::InvalidUserId => "Enter a full Matrix user ID.",
            DirectChatError::OwnAccount => "Enter another person's Matrix user ID.",
            DirectChatError::SessionChanged => "The active Matrix account changed.",
            DirectChatError::PermissionDenied => "The homeserver denied the invitation.",
            DirectChatError::RequestFailed => "Could not open the conversation. Try again.",
        });
        div()
            .flex()
            .flex_col()
            .gap(px(space::MD))
            .child(
                Input::new(&self.peer)
                    .id("direct-message-user-id")
                    .aria_label("Matrix user ID")
                    .w_full(),
            )
            .children(error.map(|error| {
                div()
                    .id("open-direct-chat-error")
                    .test_support()
                    .role(Role::Status)
                    .aria_label(error)
                    .text_size(px(typography::META))
                    .text_color(rgb(palette.danger))
                    .child(error)
            }))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(space::SM))
                    .child(
                        Button::new("cancel-direct-chat")
                            .label("Cancel")
                            .on_click(cx.listener(|form, _, window, cx| {
                                form.opening = None;
                                window.close_dialog(cx);
                            })),
                    )
                    .child(
                        Button::new("open-direct-chat")
                            .primary()
                            .label(if self.opening.is_some() {
                                "Opening…"
                            } else {
                                "Open conversation"
                            })
                            .disabled(self.opening.is_some())
                            .on_click(cx.listener(|form, _, window, cx| form.submit(window, cx))),
                    ),
            )
    }
}
