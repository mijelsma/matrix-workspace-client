mod account_switcher;
mod devices_dialog;
mod incoming_verifications;
mod profile_dialog;
mod profile_picture_dialog;

use std::{future::Future, rc::Rc};

use gpui_kit::{
    Context, Entity, FocusHandle, IntoElement, Render, Subscription, Task, TestSupportExt as _,
    Window,
    component::{ActiveTheme as _, button::Button, input::InputState},
    div,
    prelude::*,
    px, rgb,
};
use matrix_workspace_core::{
    AccountDevices, AccountProfile, AuthenticatedAccount, DeviceVerifier, HomeserverDiscovery,
    LocalMatrixData, LocalMatrixDataError, LocalMatrixDataStatus, PasswordAuthenticator,
    PasswordSignInError, PasswordSignInRequest, SessionSignOut, SignInProvider, SsoAuthenticator,
    SsoSignInOutcome,
};

use crate::{
    AccountSessionServices,
    account_session_state::AccountSessionState,
    design::{
        components::{
            AccountSessionActions, AccountSessionPanelConfig, LocalDataAction,
            SubmitPasswordSignIn, SubmitSignOut, account_session_panel, homeserver_connection,
        },
        tokens::{breakpoint, color, space, typography},
    },
    homeserver_connection_state::HomeserverConnectionState,
    local_matrix_data_state::LocalMatrixDataState,
};
use account_switcher::AccountSwitcher;
use incoming_verifications::IncomingVerifications;

pub(crate) struct WorkspaceConnection {
    homeserver_discovery: Rc<dyn HomeserverDiscovery>,
    homeserver_input: Entity<InputState>,
    homeserver_state: HomeserverConnectionState,
    homeserver_request: Option<Task<()>>,
    homeserver_request_id: u64,
    password_authenticator: Rc<dyn PasswordAuthenticator>,
    sso_authenticator: Option<Rc<dyn SsoAuthenticator>>,
    username_input: Entity<InputState>,
    password_input: Entity<InputState>,
    account_session_state: AccountSessionState,
    // Retaining the task ties restore cancellation to the owning connection.
    _session_restore_request: Option<Task<()>>,
    session_sign_out: Rc<dyn SessionSignOut>,
    sign_out_request: Option<Task<()>>,
    local_matrix_data: Rc<dyn LocalMatrixData>,
    local_matrix_data_state: LocalMatrixDataState,
    local_data_removal_request: Option<Task<()>>,
    sign_in_request: Option<Task<()>>,
    sign_in_request_id: u64,
    account_switcher: Option<AccountSwitcher>,
    account_menu_focus: FocusHandle,
    profile: Option<Rc<dyn AccountProfile>>,
    devices: Option<Rc<dyn AccountDevices>>,
    device_verifier: Option<Rc<dyn DeviceVerifier>>,
    incoming_verifications: Option<IncomingVerifications>,
    _verification_scope: Option<Subscription>,
    suspended_account: Option<AuthenticatedAccount>,
}

impl WorkspaceConnection {
    pub(crate) fn new(
        homeserver_discovery: Rc<dyn HomeserverDiscovery>,
        account_session_services: AccountSessionServices,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let AccountSessionServices {
            password_authenticator,
            sso_authenticator,
            session_restorer,
            session_sign_out,
            local_matrix_data,
            account_directory,
            profile,
            devices,
            device_verifier,
            ..
        } = account_session_services;
        let homeserver_input = cx.new(|cx| {
            InputState::new(window, cx).placeholder("matrix.org or https://matrix.example.com")
        });
        let username_input =
            cx.new(|cx| InputState::new(window, cx).placeholder("@you:example.org or username"));
        let password_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Password")
                .masked(true)
        });
        let local_data_status = local_matrix_data.clone();
        let verification_scope = device_verifier
            .as_ref()
            .map(|_| cx.observe_self(|connection, cx| connection.track_verification_account(cx)));
        let session_restore_request = Some(cx.spawn(async move |connection, cx| {
            let result = session_restorer.restore().await;
            let local_data_result = local_data_status.status().await;
            let _ = connection.update(cx, |connection, cx| {
                connection.account_session_state = match result {
                    Ok(Some(account)) => AccountSessionState::Authenticated(account),
                    Ok(None) => AccountSessionState::Idle,
                    Err(error) => AccountSessionState::RestoreFailed(error),
                };
                connection.local_matrix_data_state = match local_data_result {
                    Ok(LocalMatrixDataStatus::Absent) => LocalMatrixDataState::Absent,
                    Ok(LocalMatrixDataStatus::Available) => LocalMatrixDataState::Available,
                    Err(error) => LocalMatrixDataState::RemovalFailed(error),
                };
                connection.refresh_saved_accounts(cx);
                cx.notify();
            });
        }));

        Self {
            homeserver_discovery,
            homeserver_input,
            homeserver_state: HomeserverConnectionState::Idle,
            homeserver_request: None,
            homeserver_request_id: 0,
            password_authenticator,
            sso_authenticator,
            username_input,
            password_input,
            account_session_state: AccountSessionState::Restoring,
            _session_restore_request: session_restore_request,
            session_sign_out,
            sign_out_request: None,
            local_matrix_data,
            local_matrix_data_state: LocalMatrixDataState::Checking,
            local_data_removal_request: None,
            sign_in_request: None,
            sign_in_request_id: 0,
            account_switcher: account_directory.map(AccountSwitcher::new),
            account_menu_focus: cx.focus_handle(),
            profile,
            devices,
            device_verifier,
            incoming_verifications: None,
            _verification_scope: verification_scope,
            suspended_account: None,
        }
    }

    pub(crate) fn authenticated_account(&self) -> Option<&AuthenticatedAccount> {
        match &self.account_session_state {
            AccountSessionState::Authenticated(account)
            | AccountSessionState::SignOutFailed(account, _) => Some(account),
            _ => self.suspended_account.as_ref(),
        }
    }

    fn managed_account(&self) -> Option<&AuthenticatedAccount> {
        if self.suspended_account.is_some()
            || self.sign_out_request.is_some()
            || self
                .account_switcher
                .as_ref()
                .is_some_and(AccountSwitcher::busy)
        {
            return None;
        }
        self.authenticated_account()
    }

    fn connect_homeserver(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.cancel_sign_in();
        self.username_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.password_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        let input = self.homeserver_input.read(cx).value().to_string();
        let discovery = self.homeserver_discovery.clone();
        self.homeserver_request_id = self.homeserver_request_id.wrapping_add(1);
        let request_id = self.homeserver_request_id;
        self.homeserver_state = HomeserverConnectionState::Checking;
        cx.notify();

        // Replacing the owned GPUI task cancels an older request. The request id
        // also rejects a result that completes while cancellation is observed.
        self.homeserver_request = Some(cx.spawn(async move |connection, cx| {
            let result = discovery.discover(input).await;
            let _ = connection.update(cx, |connection, cx| {
                if connection.homeserver_request_id != request_id {
                    return;
                }
                connection.homeserver_state = result.into();
                cx.notify();
            });
        }));
    }

    fn cancel_sign_in(&mut self) {
        self.sign_in_request_id = self.sign_in_request_id.wrapping_add(1);
        self.sign_in_request = None;
        self.account_session_state = AccountSessionState::Idle;
    }

    fn sign_in_with_password(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !self.can_start_sign_in() {
            return;
        }

        let Some(homeserver) = self.password_homeserver().map(str::to_owned) else {
            self.account_session_state =
                AccountSessionState::PasswordFailed(PasswordSignInError::UnsupportedServer);
            cx.notify();
            return;
        };
        let request = PasswordSignInRequest::new(
            homeserver,
            self.username_input.read(cx).value().to_string(),
            self.password_input.read(cx).value().to_string(),
        );
        let request = match request {
            Ok(request) => request,
            Err(error) => {
                self.account_session_state = AccountSessionState::PasswordFailed(error);
                cx.notify();
                return;
            }
        };

        // The adapter owns the request copy from here; clear the presentation
        // state immediately so a secret is not retained after submission.
        self.password_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        let authenticator = self.password_authenticator.clone();
        self.start_sign_in(
            AccountSessionState::SigningIn,
            async move {
                match authenticator.authenticate(request).await {
                    Ok(account) => AccountSessionState::Authenticated(account),
                    Err(error) => AccountSessionState::PasswordFailed(error),
                }
            },
            cx,
        );
    }

    fn sign_in_with_sso(
        &mut self,
        provider_id: Option<String>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if !self.can_start_sign_in() {
            return;
        }
        let Some((homeserver, providers)) = self.sso_methods() else {
            return;
        };
        let advertised = match provider_id.as_deref() {
            Some(id) => providers.iter().any(|provider| provider.id() == id),
            None => providers.is_empty(),
        };
        if !advertised {
            return;
        }
        let Some(authenticator) = self.sso_authenticator.clone() else {
            return;
        };
        let homeserver = homeserver.to_owned();
        self.password_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.start_sign_in(
            AccountSessionState::SigningInWithSso,
            async move {
                match authenticator
                    .authenticate_sso(homeserver, provider_id)
                    .await
                {
                    Ok(SsoSignInOutcome::Authenticated(account)) => {
                        AccountSessionState::Authenticated(account)
                    }
                    Ok(SsoSignInOutcome::Redirecting) => AccountSessionState::SigningInWithSso,
                    Err(error) => AccountSessionState::SsoFailed(error),
                }
            },
            cx,
        );
    }

    fn start_sign_in(
        &mut self,
        pending: AccountSessionState,
        operation: impl Future<Output = AccountSessionState> + 'static,
        cx: &mut Context<Self>,
    ) {
        self.sign_in_request_id = self.sign_in_request_id.wrapping_add(1);
        let request_id = self.sign_in_request_id;
        self.account_session_state = pending;
        cx.notify();
        self.sign_in_request = Some(cx.spawn(async move |connection, cx| {
            let result = operation.await;
            let _ = connection.update(cx, |connection, cx| {
                if connection.sign_in_request_id != request_id {
                    return;
                }
                connection.sign_in_request = None;
                if matches!(result, AccountSessionState::Authenticated(_)) {
                    connection.suspended_account = None;
                    connection.refresh_saved_accounts(cx);
                }
                connection.account_session_state = result;
                cx.notify();
            });
        }));
    }

    fn can_start_sign_in(&self) -> bool {
        !self
            .account_switcher
            .as_ref()
            .is_some_and(AccountSwitcher::busy)
            && matches!(
                self.account_session_state,
                AccountSessionState::Idle
                    | AccountSessionState::SignedOut(_)
                    | AccountSessionState::PasswordFailed(_)
                    | AccountSessionState::SsoFailed(_)
                    | AccountSessionState::RestoreFailed(_)
            )
    }

    fn sign_out(&mut self, cx: &mut Context<Self>) {
        if self.sign_out_request.is_some()
            || self
                .account_switcher
                .as_ref()
                .is_some_and(AccountSwitcher::busy)
        {
            return;
        }
        let account = match &self.account_session_state {
            AccountSessionState::Authenticated(account)
            | AccountSessionState::SignOutFailed(account, _) => account.clone(),
            _ => return,
        };
        self.account_session_state = AccountSessionState::SigningOut;
        cx.notify();
        let session_sign_out = self.session_sign_out.clone();
        let local_matrix_data = self.local_matrix_data.clone();
        self.sign_out_request = Some(cx.spawn(async move |connection, cx| {
            let result = session_sign_out.sign_out().await;
            let local_data_result = if result.is_ok() {
                Some(local_matrix_data.status().await)
            } else {
                None
            };
            let _ = connection.update(cx, |connection, cx| {
                connection.sign_out_request = None;
                connection.account_session_state = match result {
                    Ok(outcome) => {
                        connection.refresh_saved_accounts(cx);
                        connection.local_matrix_data_state = match local_data_result
                            .unwrap_or(Err(LocalMatrixDataError::StorageUnavailable))
                        {
                            Ok(LocalMatrixDataStatus::Absent) => LocalMatrixDataState::Absent,
                            Ok(LocalMatrixDataStatus::Available) => LocalMatrixDataState::Available,
                            Err(error) => LocalMatrixDataState::RemovalFailed(error),
                        };
                        AccountSessionState::SignedOut(outcome)
                    }
                    Err(error) => AccountSessionState::SignOutFailed(account, error),
                };
                cx.notify();
            });
        }));
    }

    fn request_local_data_removal(&mut self, cx: &mut Context<Self>) {
        if matches!(
            self.local_matrix_data_state,
            LocalMatrixDataState::Available | LocalMatrixDataState::RemovalFailed(_)
        ) {
            self.local_matrix_data_state = LocalMatrixDataState::ConfirmingRemoval;
            cx.notify();
        }
    }

    fn cancel_local_data_removal(&mut self, cx: &mut Context<Self>) {
        if self.local_matrix_data_state == LocalMatrixDataState::ConfirmingRemoval {
            self.local_matrix_data_state = LocalMatrixDataState::Available;
            cx.notify();
        }
    }

    fn remove_local_data(&mut self, cx: &mut Context<Self>) {
        if self.local_data_removal_request.is_some()
            || self.local_matrix_data_state != LocalMatrixDataState::ConfirmingRemoval
        {
            return;
        }
        self.local_matrix_data_state = LocalMatrixDataState::Removing;
        cx.notify();
        let local_matrix_data = self.local_matrix_data.clone();
        self.local_data_removal_request = Some(cx.spawn(async move |connection, cx| {
            let result = local_matrix_data.remove().await;
            let _ = connection.update(cx, |connection, cx| {
                connection.local_data_removal_request = None;
                connection.local_matrix_data_state = match result {
                    Ok(()) => LocalMatrixDataState::Removed,
                    Err(error) => LocalMatrixDataState::RemovalFailed(error),
                };
                cx.notify();
            });
        }));
    }

    fn password_homeserver(&self) -> Option<&str> {
        match &self.homeserver_state {
            HomeserverConnectionState::Available(result)
                if result
                    .sign_in_capabilities()
                    .is_some_and(|capabilities| capabilities.password_supported()) =>
            {
                Some(result.resolved_homeserver())
            }
            _ => None,
        }
    }

    fn sso_methods(&self) -> Option<(&str, &[SignInProvider])> {
        self.sso_authenticator.as_ref()?;
        let HomeserverConnectionState::Available(result) = &self.homeserver_state else {
            return None;
        };
        let capabilities = result.sign_in_capabilities()?;
        capabilities.sso_supported().then(|| {
            (
                result.resolved_homeserver(),
                capabilities.identity_providers(),
            )
        })
    }
}

impl Render for WorkspaceConnection {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let is_narrow = window.viewport_size().width < px(breakpoint::NARROW);
        let palette = color::for_dark_mode(cx.theme().is_dark());
        let password_sign_in_available = self.password_homeserver().is_some();
        let sso_methods = self.sso_methods().map(|(_, providers)| providers.to_vec());
        let session_restoring = self.account_session_state == AccountSessionState::Restoring;
        let session_account_active = matches!(
            self.account_session_state,
            AccountSessionState::Authenticated(_)
                | AccountSessionState::SigningOut
                | AccountSessionState::SignOutFailed(_, _)
        );
        let local_data_action_active = matches!(
            self.local_matrix_data_state,
            LocalMatrixDataState::ConfirmingRemoval | LocalMatrixDataState::Removing
        );
        let signed_in = matches!(
            self.account_session_state,
            AccountSessionState::Authenticated(_)
        );
        let show_account_session = !signed_in
            && (password_sign_in_available
                || sso_methods.is_some()
                || !matches!(self.account_session_state, AccountSessionState::Idle)
                || !matches!(
                    self.local_matrix_data_state,
                    LocalMatrixDataState::Checking | LocalMatrixDataState::Absent
                ));
        let entity = cx.entity();
        let on_sso_sign_in = Rc::new(
            move |provider_id, window: &mut Window, cx: &mut gpui_kit::App| {
                entity.update(cx, |connection, cx| {
                    connection.sign_in_with_sso(provider_id, window, cx)
                });
            },
        );
        let entity = cx.entity();
        let on_cancel_sso = Rc::new(move |_: &mut Window, cx: &mut gpui_kit::App| {
            entity.update(cx, |connection, cx| {
                if connection.account_session_state == AccountSessionState::SigningInWithSso {
                    connection.cancel_sign_in();
                    cx.notify();
                }
            });
        });
        let entity = cx.entity();
        let on_connect = Rc::new(move |window: &mut Window, cx: &mut gpui_kit::App| {
            entity.update(cx, |connection, cx| {
                connection.connect_homeserver(window, cx)
            });
        });
        let entity = cx.entity();
        let on_password_sign_in: SubmitPasswordSignIn =
            Rc::new(move |window: &mut Window, cx: &mut gpui_kit::App| {
                entity.update(cx, |connection, cx| {
                    connection.sign_in_with_password(window, cx)
                });
            });
        let entity = cx.entity();
        let on_sign_out: SubmitSignOut = Rc::new(move |_: &mut Window, cx: &mut gpui_kit::App| {
            entity.update(cx, |connection, cx| connection.sign_out(cx));
        });
        let entity = cx.entity();
        let on_request_local_data_removal: LocalDataAction =
            Rc::new(move |_: &mut Window, cx: &mut gpui_kit::App| {
                entity.update(cx, |connection, cx| {
                    connection.request_local_data_removal(cx)
                });
            });
        let entity = cx.entity();
        let on_cancel_local_data_removal: LocalDataAction =
            Rc::new(move |_: &mut Window, cx: &mut gpui_kit::App| {
                entity.update(cx, |connection, cx| {
                    connection.cancel_local_data_removal(cx)
                });
            });
        let entity = cx.entity();
        let on_confirm_local_data_removal: LocalDataAction =
            Rc::new(move |_: &mut Window, cx: &mut gpui_kit::App| {
                entity.update(cx, |connection, cx| connection.remove_local_data(cx));
            });

        div()
            .w_full()
            .flex()
            .flex_col()
            .flex_shrink_0()
            .when(
                self.account_switcher
                    .as_ref()
                    .is_some_and(|switcher| switcher.activation_failed),
                |pane| {
                    pane.child(
                        div()
                            .id("account-activation-failed")
                            .test_support()
                            .aria_label("Could not open that Matrix account")
                            .px(px(space::LG))
                            .py(px(space::SM))
                            .bg(rgb(palette.danger_soft))
                            .text_color(rgb(palette.danger))
                            .text_size(px(typography::META))
                            .child("Could not open that Matrix account"),
                    )
                },
            )
            .when(self.suspended_account.is_some(), |pane| {
                pane.child(
                    div()
                        .px(px(space::LG))
                        .py(px(space::SM))
                        .flex()
                        .justify_between()
                        .items_center()
                        .child("Sign in to another homeserver")
                        .child(
                            Button::new("cancel-add-account")
                                .compact()
                                .label("Cancel")
                                .on_click(cx.listener(|connection, _, window, cx| {
                                    connection.cancel_add_account(window, cx)
                                })),
                        ),
                )
            })
            .when(
                !session_restoring && !session_account_active && !local_data_action_active,
                |pane| {
                    pane.child(homeserver_connection(
                        self.homeserver_input.clone(),
                        self.homeserver_state.clone(),
                        is_narrow,
                        on_connect,
                        palette,
                    ))
                },
            )
            .children(show_account_session.then(|| {
                account_session_panel(
                    self.username_input.clone(),
                    self.password_input.clone(),
                    AccountSessionPanelConfig {
                        state: self.account_session_state.clone(),
                        local_data_state: self.local_matrix_data_state,
                        password_sign_in_available: password_sign_in_available
                            && !local_data_action_active,
                        sso_providers: sso_methods.filter(|_| !local_data_action_active),
                        narrow: is_narrow,
                        palette,
                    },
                    AccountSessionActions {
                        submit_password: on_password_sign_in,
                        submit_sso: on_sso_sign_in,
                        cancel_sso: on_cancel_sso,
                        sign_out: on_sign_out,
                        request_local_data_removal: on_request_local_data_removal,
                        cancel_local_data_removal: on_cancel_local_data_removal,
                        confirm_local_data_removal: on_confirm_local_data_removal,
                    },
                )
            }))
            .children(self.verification_notice(palette, cx))
    }
}
