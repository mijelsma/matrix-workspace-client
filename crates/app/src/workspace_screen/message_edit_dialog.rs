use std::{cell::Cell, rc::Rc};

use gpui_kit::{
    Anchor, AnyElement, Context, Entity, Focusable, IntoElement, Render, Role, SharedString,
    Subscription, Task, TestSupportExt as _, WeakEntity, Window,
    assets::IconName,
    component::{
        ActiveTheme as _, Disableable as _, WindowExt as _,
        button::{Button, ButtonVariants as _},
        input::{InputEvent, Textarea, TextareaState},
        menu::{DropdownMenu as _, PopupMenuItem},
    },
    div,
    prelude::*,
    px, rgb,
};
use matrix_workspace_core::{
    AuthenticatedAccount, EditMessageError, Message, OutgoingMessageEdit, RoomAccess,
};

use super::WorkspaceScreen;
use crate::design::tokens::{color, dimension, space, typography};

struct MessageEditDialog {
    account: AuthenticatedAccount,
    room_id: String,
    target_id: String,
    original: String,
    source: Rc<dyn RoomAccess>,
    editor: Entity<TextareaState>,
    workspace: WeakEntity<WorkspaceScreen>,
    workspace_updates: Option<Subscription>,
    _editor_updates: Subscription,
    pending: Option<Task<()>>,
    failed: Option<(OutgoingMessageEdit, EditMessageError)>,
}

impl WorkspaceScreen {
    pub(super) fn message_actions(
        &self,
        message: &Message,
        narrow: bool,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let account = self.active_account(cx)?;
        if account.user_id() != message.sender {
            return None;
        }
        let target = message.id.clone();
        let screen = cx.weak_entity();
        let label = "Message actions";
        let button = Button::new(SharedString::from(format!("message-actions-{target}")))
            .ghost()
            .icon(IconName::Ellipsis)
            .accessibility_label(label);
        let button = if narrow {
            button.size(px(dimension::MESSAGE_ACTION))
        } else {
            button.compact()
        };
        Some(
            button
                .dropdown_menu_with_anchor(Anchor::TopRight, move |menu, _, _| {
                    let target = target.clone();
                    let screen = screen.clone();
                    menu.item(
                        PopupMenuItem::new("Edit message").on_click(move |_, window, cx| {
                            let target = target.clone();
                            let screen = screen.clone();
                            window.defer(cx, move |window, cx| {
                                let _ = screen.update(cx, |screen, cx| {
                                    screen.open_message_edit(target, window, cx)
                                });
                            });
                        }),
                    )
                    .accessibility_label(label)
                })
                .into_any_element(),
        )
    }

    fn open_message_edit(&self, target_id: String, window: &mut Window, cx: &mut Context<Self>) {
        let Some(live) = self.current_live_rooms(cx) else {
            return;
        };
        let Some(account) = self.active_account(cx).cloned() else {
            return;
        };
        let Some(room) = self.workspace.selected_room() else {
            return;
        };
        let Some(message) = live
            .history
            .message(&target_id)
            .filter(|message| message.sender == account.user_id())
        else {
            return;
        };
        let source = live.source.clone();
        let room_id = room.id.clone();
        let original = message.body().to_owned();
        let workspace = cx.entity();
        let form = cx.new(|cx: &mut Context<MessageEditDialog>| {
            let editor = cx.new(|cx| {
                let mut state = TextareaState::new(window, cx);
                state.set_value(original.clone(), window, cx);
                state
            });
            let editor_updates = cx.subscribe_in(&editor, window, |_, _, event, _, cx| {
                if matches!(event, InputEvent::Change) {
                    cx.notify();
                }
            });
            let workspace_updates =
                cx.observe_in(&workspace, window, |form, screen, window, cx| {
                    // Closing a dialog can notify the workspace again. Detach first.
                    if !form.matches_workspace(screen.read(cx), cx)
                        && form.workspace_updates.is_some()
                    {
                        form.clear();
                        window.close_dialog(cx);
                    }
                });
            MessageEditDialog {
                account,
                room_id,
                target_id,
                original,
                source,
                editor,
                workspace: workspace.downgrade(),
                workspace_updates: Some(workspace_updates),
                _editor_updates: editor_updates,
                pending: None,
                failed: None,
            }
        });
        let initial_focus = Cell::new(true);
        window.open_dialog(cx, move |dialog, window, cx| {
            if initial_focus.replace(false) {
                form.read(cx)
                    .editor
                    .read(cx)
                    .focus_handle(cx)
                    .focus(window, cx);
            }
            let closing = form.clone();
            let cancelling = form.clone();
            dialog
                .title("Edit message")
                .max_w(window.viewport_size().width - px(space::XL))
                .on_ok(|_, _, _| false)
                .on_cancel(move |_, _, cx| cancelling.read(cx).pending.is_none())
                .on_close(move |_, _, cx| closing.update(cx, |form, _| form.clear()))
                .child(form.clone())
        });
    }
}

impl MessageEditDialog {
    fn clear(&mut self) {
        self.pending = None;
        self.workspace_updates = None;
    }

    fn matches_workspace(&self, screen: &WorkspaceScreen, cx: &gpui_kit::App) -> bool {
        screen.active_account(cx) == Some(&self.account)
            && screen
                .workspace
                .selected_room()
                .is_some_and(|room| room.id == self.room_id)
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let text = self.editor.read(cx).value().to_string();
        if self.pending.is_some() || text == self.original || text.trim().is_empty() {
            return;
        }
        let retry = self.failed.take().map(|(request, _)| request);
        let request = retry
            .filter(|request| request.text().body() == text)
            .or_else(|| {
                OutgoingMessageEdit::new(self.room_id.clone(), self.target_id.clone(), text)
            })
            .expect("the changed editor text was validated");
        let result = self
            .source
            .edit_message(self.account.clone(), request.clone());
        self.pending = Some(cx.spawn_in(window, async move |form, cx| {
            let result = result.await;
            let _ = form.update_in(cx, |form, window, cx| {
                if form.pending.take().is_none() {
                    return;
                }
                match result {
                    Ok(edit) => {
                        let _ = form.workspace.update(cx, |screen, cx| {
                            if form.matches_workspace(screen, cx)
                                && let Some(live) = &mut screen.live_rooms
                                && live.history.apply_edit(edit)
                            {
                                cx.notify();
                            }
                        });
                        form.clear();
                        window.close_dialog(cx);
                    }
                    Err(error) => {
                        form.failed = Some((request, error));
                        cx.notify();
                    }
                }
            });
        }));
        cx.notify();
    }
}

impl Render for MessageEditDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = color::for_dark_mode(cx.theme().is_dark());
        let saving = self.pending.is_some();
        let text = self.editor.read(cx).value();
        let error = self.failed.as_ref().map(|(_, error)| match error {
            EditMessageError::RoomUnavailable => "This conversation is unavailable.",
            EditMessageError::MessageUnavailable => "This message can no longer be edited.",
            EditMessageError::NotAuthor => "Only the author can edit this message.",
            EditMessageError::RequestFailed => "Couldn’t save the edit. Your text is still here.",
        });
        let can_save = !saving && text.as_str() != self.original && !text.trim().is_empty();
        div()
            .id("edit-message-dialog")
            .test_support()
            .flex()
            .flex_col()
            .gap(px(space::MD))
            .child(
                Textarea::new(&self.editor)
                    .aria_label("Edited message")
                    .disabled(saving)
                    .h(px(120.))
                    .w_full(),
            )
            .children(error.map(|error| {
                div()
                    .id("edit-message-error")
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
                        Button::new("cancel-message-edit")
                            .label("Cancel")
                            .disabled(saving)
                            .on_click(cx.listener(|form, _, window, cx| {
                                form.clear();
                                window.close_dialog(cx);
                            })),
                    )
                    .child(
                        Button::new("save-message-edit")
                            .primary()
                            .disabled(!can_save)
                            .label(if saving { "Saving…" } else { "Save changes" })
                            .on_click(cx.listener(|form, _, window, cx| form.submit(window, cx))),
                    ),
            )
    }
}
