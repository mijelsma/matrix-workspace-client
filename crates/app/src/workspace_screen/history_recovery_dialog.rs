use std::{cell::Cell, rc::Rc};

use gpui_kit::{
    AnyElement, Context, Entity, Focusable, IntoElement, Render, Role, Subscription, Task,
    TestSupportExt as _, WeakEntity, Window,
    component::{
        ActiveTheme as _, Disableable as _, WindowExt as _,
        button::{Button, ButtonVariants as _},
        input::{Input, InputEvent, InputState},
    },
    div,
    prelude::*,
    px, rgb,
};
use matrix_workspace_core::{
    AuthenticatedAccount, EncryptionRecovery, HistoryRecoveryError, HistoryRecoveryRequest,
    RoomHistoryRequest,
};

use super::WorkspaceScreen;
use crate::{
    design::tokens::{color, space, typography},
    workspace_connection::WorkspaceConnection,
};

struct HistoryRecoveryDialog {
    account: AuthenticatedAccount,
    room_id: String,
    recovery: Rc<dyn EncryptionRecovery>,
    workspace: WeakEntity<WorkspaceScreen>,
    input: Entity<InputState>,
    _submit: Subscription,
    _account: Subscription,
    restoring: Option<Task<()>>,
    error: Option<HistoryRecoveryError>,
}

impl WorkspaceScreen {
    pub(super) fn history_recovery_action(&self, cx: &Context<Self>) -> Option<AnyElement> {
        self.current_live_rooms(cx)?.recovery.as_ref()?;
        Some(
            Button::new("recover-encrypted-history")
                .compact()
                .label("Recover history")
                .on_click(cx.listener(|screen, _, window, cx| {
                    screen.open_history_recovery(window, cx);
                }))
                .into_any_element(),
        )
    }

    fn open_history_recovery(&self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(recovery) = self
            .current_live_rooms(cx)
            .and_then(|live| live.recovery.clone())
        else {
            return;
        };
        let Some(connection) = &self.connection else {
            return;
        };
        let Some(account) = self.active_account(cx).cloned() else {
            return;
        };
        let Some(room) = self.workspace.selected_room() else {
            return;
        };
        let workspace = cx.weak_entity();
        let form = cx.new(|cx| {
            HistoryRecoveryDialog::new(
                account,
                room.id.clone(),
                recovery,
                workspace,
                connection,
                window,
                cx,
            )
        });
        let initial_focus = Cell::new(true);
        window.open_dialog(cx, move |dialog, window, cx| {
            if initial_focus.replace(false) {
                form.read(cx)
                    .input
                    .read(cx)
                    .focus_handle(cx)
                    .focus(window, cx);
            }
            let closing = form.clone();
            dialog
                .title("Recover encrypted history")
                .max_w(window.viewport_size().width - px(space::XL))
                .on_ok(|_, _, _| false)
                .on_close(move |_, window, cx| {
                    closing.update(cx, |form, cx| form.clear(window, cx));
                })
                .child(form.clone())
        });
    }
}

impl HistoryRecoveryDialog {
    fn new(
        account: AuthenticatedAccount,
        room_id: String,
        recovery: Rc<dyn EncryptionRecovery>,
        workspace: WeakEntity<WorkspaceScreen>,
        connection: &Entity<WorkspaceConnection>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Matrix recovery key")
                .masked(true)
        });
        let submit = cx.subscribe_in(&input, window, |form, _, event, window, cx| {
            if matches!(event, InputEvent::PressEnter { .. }) {
                form.submit(window, cx);
            }
        });
        let account_observer = cx.observe_in(connection, window, |form, connection, window, cx| {
            if connection.read(cx).authenticated_account() != Some(&form.account) {
                form.clear(window, cx);
                window.close_dialog(cx);
            }
        });
        Self {
            account,
            room_id,
            recovery,
            workspace,
            input,
            _submit: submit,
            _account: account_observer,
            restoring: None,
            error: None,
        }
    }

    fn clear(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.restoring = None;
        self.input
            .update(cx, |input, cx| input.set_value("", window, cx));
    }

    fn submit(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.restoring.is_some() {
            return;
        }
        let request = HistoryRecoveryRequest::new(
            self.room_id.clone(),
            self.input.read(cx).value().to_string(),
        );
        let request = match request {
            Ok(request) => request,
            Err(error) => {
                self.clear(window, cx);
                self.error = Some(error);
                cx.notify();
                return;
            }
        };
        self.restore(request, window, cx);
    }

    fn restore(
        &mut self,
        request: HistoryRecoveryRequest,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.restoring.is_some() {
            return;
        }
        self.clear(window, cx);
        self.error = None;
        let result = self
            .recovery
            .recover_room_history(self.account.clone(), request);
        self.restoring = Some(cx.spawn_in(window, async move |form, cx| {
            let result = result.await;
            let _ = form.update_in(cx, |form, window, cx| {
                if form.restoring.take().is_none() {
                    return;
                }
                if let Err(error) = result {
                    form.error = Some(error);
                    cx.notify();
                    return;
                }
                let _ = form.workspace.update(cx, |screen, cx| {
                    if screen.active_account(cx) == Some(&form.account)
                        && screen
                            .workspace
                            .selected_room()
                            .is_some_and(|room| room.id == form.room_id)
                    {
                        if let Some(live) = &mut screen.live_rooms {
                            live.history.clear_pending_encryption_warning(&form.room_id);
                        }
                        screen.load_room_history(RoomHistoryRequest::Refresh, window, cx);
                        cx.notify();
                    }
                });
                window.close_dialog(cx);
            });
        }));
        cx.notify();
    }
}

impl Render for HistoryRecoveryDialog {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = color::for_dark_mode(cx.theme().is_dark());
        let recovering = self.restoring.is_some();
        let error = self.error.map(|error| match error {
            HistoryRecoveryError::MissingKey => "Enter your Matrix recovery key.",
            HistoryRecoveryError::SavedKeyUnavailable => "This device has no saved backup key. Verify it from an existing device or enter your recovery key.",
            HistoryRecoveryError::MalformedKey => "This recovery key is incomplete or mistyped. Copy it again from the device where you saved it.",
            HistoryRecoveryError::KeyMismatch => "This key or passphrase could not unlock the active Matrix backup.",
            HistoryRecoveryError::BackupKeyMismatch => "The current message backup uses a different key from this account’s recovery settings.",
            HistoryRecoveryError::BackupUnavailable => "This account has no usable key backup. Use the device where you can still read these messages.",
            HistoryRecoveryError::SessionChanged => "The active Matrix account changed.",
            HistoryRecoveryError::RoomUnavailable => "This conversation is unavailable in the active account.",
            HistoryRecoveryError::RoomKeysUnavailable => "The backup has no keys for this conversation.",
            HistoryRecoveryError::RequestFailed => "Could not download the keys. Check your connection and try again.",
        });
        div()
            .flex()
            .flex_col()
            .gap(px(space::MD))
            .child(
                div()
                    .text_size(px(typography::META))
                    .text_color(rgb(palette.text_muted))
                    .child(format!(
                        "Enter the recovery key saved for {}. Spaces in a recovery key are optional.",
                        self.account.user_id(),
                    )),
            )
            .child(
                Input::new(&self.input)
                    .id("matrix-history-recovery-key")
                    .aria_label("Matrix recovery key")
                    .disabled(recovering)
                    .w_full(),
            )
            .children(error.map(|error| {
                div()
                    .id("history-recovery-error")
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
                    .flex_wrap()
                    .justify_end()
                    .gap(px(space::SM))
                    .child(
                        Button::new("use-saved-history-backup-key")
                            .ghost()
                            .label("Use saved key")
                            .disabled(recovering)
                            .on_click(cx.listener(|form, _, window, cx| {
                                let request = HistoryRecoveryRequest::using_saved_backup(form.room_id.clone());
                                form.restore(request, window, cx);
                            })),
                    )
                    .child(
                        Button::new("cancel-history-recovery")
                            .label("Cancel")
                            .on_click(cx.listener(|form, _, window, cx| {
                                form.clear(window, cx);
                                window.close_dialog(cx);
                            })),
                    )
                    .child(
                        Button::new("submit-history-recovery")
                            .primary()
                            .label(if recovering { "Recovering…" } else { "Recover history" })
                            .disabled(recovering)
                            .on_click(cx.listener(|form, _, window, cx| form.submit(window, cx))),
                    ),
            )
    }
}
