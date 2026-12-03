use std::rc::Rc;

use gpui_kit::{
    Context, FocusHandle, IntoElement, Render, Role, Task, TestSupportExt as _, Window,
    component::{
        ActiveTheme as _, Disableable as _, WindowExt as _,
        button::{Button, ButtonVariants as _},
    },
    div,
    prelude::*,
    px, rgb,
};
use matrix_workspace_core::{LocalMatrixData, LocalMatrixDataError, RetainedMatrixAccount};

use super::WorkspaceConnection;
use crate::design::tokens::{color, space, typography};

struct RetainedDataDialog {
    service: Rc<dyn LocalMatrixData>,
    accounts: Vec<RetainedMatrixAccount>,
    selected: Option<RetainedMatrixAccount>,
    pending: Option<Task<()>>,
    error: Option<LocalMatrixDataError>,
    cancel_focus: FocusHandle,
    done_focus: FocusHandle,
}

impl WorkspaceConnection {
    pub(super) fn open_retained_data(&self, window: &mut Window, cx: &mut Context<Self>) {
        let form = cx.new(|cx| RetainedDataDialog {
            service: self.local_matrix_data.clone(),
            accounts: Vec::new(),
            selected: None,
            pending: None,
            error: None,
            cancel_focus: cx.focus_handle().tab_stop(true),
            done_focus: cx.focus_handle().tab_stop(true),
        });
        form.update(cx, |form, cx| form.load(window, cx));
        window.open_dialog(cx, move |dialog, window, _| {
            let cancelling = form.clone();
            let closing = form.clone();
            dialog
                .title("Local Matrix data")
                .max_w(window.viewport_size().width - px(space::XL))
                .on_ok(|_, _, _| false)
                .on_cancel(move |_, window, cx| {
                    if cancelling.read(cx).selected.is_some() {
                        cancelling.update(cx, |form, cx| form.cancel_selection(window, cx));
                        false
                    } else {
                        true
                    }
                })
                .on_close(move |_, _, cx| closing.update(cx, |form, _| form.pending = None))
                .child(form.clone())
        });
    }
}

impl RetainedDataDialog {
    fn load(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.error = None;
        let request = self.service.retained_accounts();
        self.pending = Some(cx.spawn_in(window, async move |form, cx| {
            let result = request.await;
            let _ = form.update(cx, |form, cx| {
                form.pending = None;
                match result {
                    Ok(accounts) => form.accounts = accounts,
                    Err(error) => form.error = Some(error),
                }
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn cancel_selection(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.pending.is_none() {
            self.selected = None;
            self.error = None;
            self.done_focus.focus(window, cx);
            cx.notify();
        }
    }

    fn remove(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(account) = self.selected.clone() else {
            return;
        };
        if self.pending.is_some() {
            return;
        }
        self.error = None;
        let request = self.service.remove(account.clone());
        self.pending = Some(cx.spawn_in(window, async move |form, cx| {
            let result = request.await;
            let _ = form.update_in(cx, |form, window, cx| {
                form.pending = None;
                match result {
                    Ok(()) => {
                        form.accounts.retain(|entry| entry.key() != account.key());
                        form.cancel_selection(window, cx);
                    }
                    Err(error) => {
                        form.error = Some(error);
                        form.cancel_focus.focus(window, cx);
                        cx.notify();
                    }
                }
            });
        }));
        cx.notify();
    }
}

impl Render for RetainedDataDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = color::for_dark_mode(cx.theme().is_dark());
        let pending = self.pending.is_some();
        let status = match (self.selected.is_some(), pending, self.error) {
            (_, _, Some(LocalMatrixDataError::ActiveSession)) => {
                Some("Sign out of that session before removing its local data.")
            }
            (_, _, Some(LocalMatrixDataError::CorruptRecord)) => {
                Some("The local data record is invalid.")
            }
            (true, _, Some(LocalMatrixDataError::StorageUnavailable)) => {
                Some("Couldn’t remove the local data. Try again.")
            }
            (false, _, Some(LocalMatrixDataError::StorageUnavailable)) => {
                Some("Couldn’t load the local data. Try again.")
            }
            (true, true, None) => Some("Removing local Matrix data…"),
            (false, true, None) => Some("Loading local Matrix data…"),
            (false, false, None) if self.accounts.is_empty() => {
                Some("There’s no local data from signed-out accounts.")
            }
            _ => None,
        };
        div()
            .id("retained-matrix-data")
            .test_support()
            .flex()
            .flex_col()
            .gap(px(space::MD))
            .children(self.selected.as_ref().map(|account| {
                div()
                    .id("matrix-local-data-confirmation")
                    .test_support()
                    .flex()
                    .flex_col()
                    .gap(px(space::SM))
                    .child(account_identity(account, palette))
                    .child("Permanently remove this account’s saved messages, encryption keys and drafts from this device?")
            }))
            .when(self.selected.is_none() && !self.accounts.is_empty(), |dialog| {
                dialog.child(
                    div()
                        .id("retained-account-list")
                        .role(Role::List)
                        .overflow_y_scroll()
                        .max_h(window.viewport_size().height * 0.55)
                        .border_1()
                        .border_color(rgb(palette.border))
                        .children(self.accounts.iter().enumerate().map(|(index, account)| {
                            let selected = account.clone();
                            let scope = account.identity().map_or_else(
                                || account_label(account).to_owned(),
                                |identity| format!("{} · {}", identity.user_id(), identity.homeserver()),
                            );
                            div()
                                .id(("retained-account", index))
                                .test_support()
                                .role(Role::ListItem)
                                .aria_label(scope.clone())
                                .flex()
                                .items_center()
                                .justify_between()
                                .gap(px(space::SM))
                                .p(px(space::MD))
                                .when(index > 0, |row| row.border_t_1().border_color(rgb(palette.border)))
                                .child(account_identity(account, palette))
                                .child(Button::new(("remove-retained-account", index))
                                    .compact()
                                    .label("Remove…")
                                    .accessibility_label(format!("Remove local data for {scope}"))
                                    .tooltip(scope)
                                    .flex_shrink_0()
                                    .on_click(cx.listener(move |form, _, window, cx| {
                                        form.selected = Some(selected.clone());
                                        form.error = None;
                                        form.cancel_focus.focus(window, cx);
                                        cx.notify();
                                    })))
                        })),
                )
            })
            .children(status.map(|message| {
                div().id("retained-account-status").test_support().role(Role::Status)
                    .aria_label(message)
                    .text_size(px(typography::META))
                    .text_color(rgb(if self.error.is_some() { palette.danger } else { palette.text_muted }))
                    .child(message)
            }))
            .child(div().flex().justify_end().gap(px(space::SM))
                .when(self.selected.is_some(), |footer| {
                    footer
                        .child(Button::new("matrix-cancel-local-data-removal").label("Cancel")
                            .track_focus(&self.cancel_focus).disabled(pending)
                            .on_click(cx.listener(|form, _, window, cx| form.cancel_selection(window, cx))))
                        .child(Button::new("matrix-confirm-local-data-removal").label("Remove data")
                            .danger().disabled(pending)
                            .on_click(cx.listener(|form, _, window, cx| form.remove(window, cx))))
                })
                .when(self.selected.is_none(), |footer| {
                    footer
                        .children(self.error.is_some().then(|| Button::new("matrix-retry-local-data-load")
                            .label("Retry").on_click(cx.listener(|form, _, window, cx| form.load(window, cx)))))
                        .child(Button::new("close-retained-matrix-data").label("Done")
                            .primary().track_focus(&self.done_focus)
                            .on_click(cx.listener(|form, _, window, cx| {
                                form.pending = None;
                                window.close_dialog(cx);
                            })))
                }))
    }
}

fn account_label(account: &RetainedMatrixAccount) -> &str {
    account
        .identity()
        .map_or("Previously signed-out account", |identity| {
            identity.user_id()
        })
}

fn account_identity(account: &RetainedMatrixAccount, palette: color::Palette) -> impl IntoElement {
    div()
        .min_w(px(0.))
        .flex()
        .flex_col()
        .gap(px(space::XS))
        .child(div().truncate().child(account_label(account).to_owned()))
        .children(account.identity().map(|identity| {
            div()
                .truncate()
                .text_size(px(typography::META))
                .text_color(rgb(palette.text_muted))
                .child(identity.homeserver().to_owned())
        }))
}
