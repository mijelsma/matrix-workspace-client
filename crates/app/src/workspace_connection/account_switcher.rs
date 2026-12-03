use std::rc::Rc;

use gpui_kit::{
    Anchor, AnyElement, App, Context, Entity, FocusHandle, Focusable, IntoElement, Task, Window,
    component::{
        ActiveTheme as _, Disableable as _,
        button::{Button, ButtonCustomVariant, ButtonVariants as _},
        menu::{DropdownMenu as _, PopupMenuItem},
    },
    div,
    prelude::*,
    px,
};
use matrix_workspace_core::{AccountDirectory, AuthenticatedAccount, SessionRestoreError};

use super::{AccountSessionState, WorkspaceConnection};
use crate::{
    design::tokens::{space, typography},
    homeserver_connection_state::HomeserverConnectionState,
};

type OpenAccountSignIn = Rc<dyn Fn(&mut Window, &mut App)>;

pub(super) struct AccountSwitcher {
    directory: Rc<dyn AccountDirectory>,
    choices: Option<Result<Vec<AuthenticatedAccount>, SessionRestoreError>>,
    loading: Option<Task<()>>,
    switching: Option<Task<()>>,
    return_focus: Option<FocusHandle>,
    pub(super) activation_failed: bool,
}

impl AccountSwitcher {
    pub(super) fn new(directory: Rc<dyn AccountDirectory>) -> Self {
        Self {
            directory,
            choices: None,
            loading: None,
            switching: None,
            return_focus: None,
            activation_failed: false,
        }
    }

    pub(super) fn busy(&self) -> bool {
        self.switching.is_some()
    }
}

impl WorkspaceConnection {
    pub(crate) fn account_menu(
        &self,
        connection: Entity<Self>,
        label: String,
        add_account: OpenAccountSignIn,
        nav_button: ButtonCustomVariant,
    ) -> Option<AnyElement> {
        let switcher = self.account_switcher.as_ref();
        let active = self.authenticated_account().cloned();
        if active.is_none() && switcher.is_none() {
            return None;
        }
        let has_directory = switcher.is_some();
        let choices = switcher.and_then(|switcher| switcher.choices.clone());
        let manages_account = self.managed_account().is_some();
        let has_profile = manages_account && self.profile.is_some();
        let has_devices = manages_account && self.devices.is_some();
        let has_message_alerts = manages_account && self.message_alerts.is_some();
        let switching = switcher.is_some_and(AccountSwitcher::busy);
        let activation_failed = switcher.is_some_and(|switcher| switcher.activation_failed);
        let menu_focus = self.account_menu_focus.clone();
        let busy = switching
            || self.sign_in_request.is_some()
            || self.sign_out_request.is_some()
            || self.account_session_state == AccountSessionState::Restoring;
        Some(
            Button::new("workspace-account-menu")
                .compact()
                .custom(nav_button)
                .track_focus(&self.account_menu_focus)
                .label(if switching {
                    "Switching account…".into()
                } else if activation_failed {
                    "Could not switch account".into()
                } else {
                    format!("{label} ▾")
                })
                .accessibility_label(if activation_failed {
                    "Matrix accounts. Could not open that Matrix account"
                } else {
                    "Matrix accounts"
                })
                .disabled(busy)
                .dropdown_menu_with_anchor(Anchor::TopLeft, move |menu, window, _| {
                    let mut menu = menu
                        .accessibility_label("Matrix accounts")
                        .action_context(menu_focus.clone())
                        .max_w(window.viewport_size().width - px(space::XL + space::LG));
                    if let Some(account) = &active
                        && !matches!(&choices, Some(Ok(accounts)) if accounts.contains(account))
                    {
                        menu = menu.item(account_choice(account).checked(true)).separator();
                    }
                    match &choices {
                        Some(Ok(accounts)) => {
                            for account in accounts {
                                let selected = active.as_ref() == Some(account);
                                let item = account_choice(account).checked(selected);
                                let account = account.clone();
                                let connection = connection.clone();
                                menu = menu.item(item.on_click(move |_, _, cx| {
                                    connection.update(cx, |view, cx| {
                                        view.activate_saved_account(account.clone(), cx)
                                    });
                                }));
                            }
                            if !accounts.is_empty() {
                                menu = menu.separator();
                            }
                        }
                        Some(Err(_)) => {
                            let connection = connection.clone();
                            menu = menu.item(
                                PopupMenuItem::new("Retry loading saved accounts").on_click(
                                    move |_, _, cx| {
                                        connection
                                            .update(cx, |view, cx| view.refresh_saved_accounts(cx));
                                    },
                                ),
                            );
                        }
                        None if has_directory => {
                            menu = menu
                                .item(PopupMenuItem::new("Loading saved accounts").disabled(true));
                        }
                        None => {}
                    }
                    if has_profile {
                        menu = menu.item(account_dialog_item(
                            "Edit profile",
                            &connection,
                            Self::open_profile,
                        ));
                        menu = menu.item(account_dialog_item(
                            "Profile picture",
                            &connection,
                            Self::open_profile_picture,
                        ));
                    }
                    if has_devices {
                        menu = menu.item(account_dialog_item(
                            "Devices",
                            &connection,
                            Self::open_devices,
                        ));
                    }
                    if has_message_alerts {
                        menu = menu.item(account_dialog_item(
                            "Notifications",
                            &connection,
                            Self::open_message_alerts,
                        ));
                    }
                    if has_directory {
                        let add_account = add_account.clone();
                        menu = menu.item(
                            PopupMenuItem::new("Sign in to another homeserver").on_click(
                                move |_, window: &mut Window, cx: &mut App| add_account(window, cx),
                            ),
                        );
                    }
                    if manages_account {
                        let connection = connection.clone();
                        menu =
                            menu.item(PopupMenuItem::new("Sign out").on_click(move |_, _, cx| {
                                connection.update(cx, |view, cx| view.sign_out(cx));
                            }));
                    }
                    menu.item(account_dialog_item(
                        "Local Matrix data…",
                        &connection,
                        Self::open_retained_data,
                    ))
                })
                .into_any_element(),
        )
    }

    pub(super) fn refresh_saved_accounts(&mut self, cx: &mut Context<Self>) {
        let Some(switcher) = &mut self.account_switcher else {
            return;
        };
        let get_accounts = switcher.directory.saved_accounts();
        switcher.loading = Some(cx.spawn(async move |connection, cx| {
            let result = get_accounts.await;
            let _ = connection.update(cx, |connection, cx| {
                if let Some(switcher) = &mut connection.account_switcher {
                    switcher.choices = Some(result);
                    switcher.loading = None;
                    cx.notify();
                }
            });
        }));
    }

    fn activate_saved_account(&mut self, account: AuthenticatedAccount, cx: &mut Context<Self>) {
        if self.authenticated_account() == Some(&account) {
            return;
        }
        let Some(switcher) = &mut self.account_switcher else {
            return;
        };
        if switcher.busy() || self.sign_in_request.is_some() || self.sign_out_request.is_some() {
            return;
        }
        switcher.activation_failed = false;
        let activate = switcher.directory.activate_account(account);
        switcher.switching = Some(cx.spawn(async move |connection, cx| {
            let result = activate.await;
            let _ = connection.update(cx, |connection, cx| {
                if let Some(switcher) = &mut connection.account_switcher {
                    switcher.switching = None;
                    switcher.activation_failed = result.is_err();
                }
                if let Ok(account) = result {
                    connection.cancel_sign_in();
                    connection.suspended_account = None;
                    connection.account_session_state = AccountSessionState::Authenticated(account);
                }
                cx.notify();
            });
        }));
        cx.notify();
    }

    pub(crate) fn begin_add_account(
        &mut self,
        return_focus: Option<FocusHandle>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self
            .account_switcher
            .as_ref()
            .is_none_or(AccountSwitcher::busy)
            || self.sign_in_request.is_some()
            || self.sign_out_request.is_some()
            || self.account_session_state == AccountSessionState::Restoring
        {
            return;
        }
        if self.suspended_account.is_none()
            && let Some(account) = self.authenticated_account().cloned()
        {
            self.suspended_account = Some(account);
            self.cancel_sign_in();
            self.homeserver_state = HomeserverConnectionState::Idle;
            self.homeserver_input
                .update(cx, |input, cx| input.set_value("", window, cx));
        }
        if let Some(switcher) = &mut self.account_switcher {
            switcher.return_focus = return_focus.or_else(|| Some(self.account_menu_focus.clone()));
            switcher.activation_failed = false;
        }
        let input_focus = self.homeserver_input.read(cx).focus_handle(cx);
        window.defer(cx, move |window, cx| input_focus.focus(window, cx));
        cx.notify();
    }

    pub(super) fn cancel_add_account(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(account) = self.suspended_account.take() else {
            return;
        };
        self.cancel_sign_in();
        self.homeserver_request = None;
        self.homeserver_request_id = self.homeserver_request_id.wrapping_add(1);
        self.homeserver_state = HomeserverConnectionState::Idle;
        self.password_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.account_session_state = AccountSessionState::Authenticated(account);
        if let Some(return_focus) = self
            .account_switcher
            .as_mut()
            .and_then(|switcher| switcher.return_focus.take())
        {
            return_focus.focus(window, cx);
        }
        cx.notify();
    }
}

fn account_dialog_item(
    label: &'static str,
    connection: &Entity<WorkspaceConnection>,
    open: fn(&WorkspaceConnection, &mut Window, &mut Context<WorkspaceConnection>),
) -> PopupMenuItem {
    let connection = connection.clone();
    PopupMenuItem::new(label).on_click(move |_, window: &mut Window, cx: &mut App| {
        let connection = connection.clone();
        // The menu restores its own focus on dismissal before the dialog takes focus.
        window.defer(cx, move |window, cx| {
            connection.update(cx, |view, cx| open(view, window, cx));
        });
    })
}

fn account_choice(account: &AuthenticatedAccount) -> PopupMenuItem {
    let user_id = account.user_id().to_owned();
    let homeserver = account.homeserver().to_owned();
    let label = format!("{user_id} · {homeserver}");
    PopupMenuItem::element(move |_, cx| {
        div()
            .flex_1()
            .min_w(px(0.))
            .flex()
            .flex_col()
            .py(px(space::XS))
            .child(div().truncate().child(user_id.clone()))
            .child(
                div()
                    .truncate()
                    .text_size(px(typography::SECTION))
                    .text_color(cx.theme().muted_foreground)
                    .child(homeserver.clone()),
            )
    })
    .accessibility_label(label)
}
