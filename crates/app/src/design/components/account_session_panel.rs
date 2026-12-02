use std::rc::Rc;

use gpui_kit::component::{
    Disableable as _,
    button::{Button, ButtonVariants as _},
    input::{Input, InputContentType, InputState},
};
use gpui_kit::{
    App, Entity, FontWeight, IntoElement, Role, TestSupportExt as _, Window, div, prelude::*, px,
    rgb,
};
use matrix_workspace_core::{
    LocalMatrixDataError, PasswordSignInError, RemoteSignOutStatus, SessionRestoreError,
    SignOutError,
};

use crate::{
    account_session_state::AccountSessionState,
    design::tokens::{color::Palette, radius, space, typography},
    local_matrix_data_state::LocalMatrixDataState,
};

pub type SubmitPasswordSignIn = Rc<dyn Fn(&mut Window, &mut App)>;
pub type SubmitSignOut = Rc<dyn Fn(&mut Window, &mut App)>;
pub type LocalDataAction = Rc<dyn Fn(&mut Window, &mut App)>;

pub(crate) struct AccountSessionActions {
    pub(crate) submit_password: SubmitPasswordSignIn,
    pub(crate) sign_out: SubmitSignOut,
    pub(crate) request_local_data_removal: LocalDataAction,
    pub(crate) cancel_local_data_removal: LocalDataAction,
    pub(crate) confirm_local_data_removal: LocalDataAction,
}

pub(crate) struct AccountSessionPanelConfig {
    pub(crate) state: AccountSessionState,
    pub(crate) local_data_state: LocalMatrixDataState,
    pub(crate) password_sign_in_available: bool,
    pub(crate) narrow: bool,
    pub(crate) palette: Palette,
}

pub fn account_session_panel(
    username: Entity<InputState>,
    password: Entity<InputState>,
    config: AccountSessionPanelConfig,
    actions: AccountSessionActions,
) -> impl IntoElement {
    let AccountSessionPanelConfig {
        state,
        local_data_state,
        password_sign_in_available,
        narrow,
        palette,
    } = config;
    let AccountSessionActions {
        submit_password: on_submit,
        sign_out: on_sign_out,
        request_local_data_removal: on_request_local_data_removal,
        cancel_local_data_removal: on_cancel_local_data_removal,
        confirm_local_data_removal: on_confirm_local_data_removal,
    } = actions;
    let signing_in = state == AccountSessionState::SigningIn;
    let restoring = state == AccountSessionState::Restoring;
    let authenticated = matches!(
        state,
        AccountSessionState::Authenticated(_) | AccountSessionState::SignOutFailed(_, _)
    );
    let signing_out = state == AccountSessionState::SigningOut;
    let show_password_form = password_sign_in_available && !authenticated && !restoring;
    let (symbol, status, status_color) = status_content(&state, palette);

    div()
        .id("account-session")
        .test_support()
        .px(px(if narrow { space::LG } else { space::XXL }))
        .py(px(space::MD))
        .flex()
        .flex_col()
        .gap(px(space::SM))
        .border_b_1()
        .border_color(rgb(palette.border))
        .bg(rgb(palette.surface))
        .child(
            div()
                .text_size(px(typography::META))
                .font_weight(FontWeight::SEMIBOLD)
                .child(if authenticated || signing_out {
                    "Matrix account"
                } else {
                    "Sign in with a Matrix account"
                }),
        )
        .child(
            div()
                .id("account-session-status")
                .test_support()
                .role(Role::Status)
                .aria_label(status.clone())
                .flex()
                .gap(px(space::XS))
                .text_size(px(typography::SECTION))
                .text_color(rgb(status_color))
                .child(div().flex_shrink_0().child(symbol))
                .child(status),
        )
        .when(show_password_form, |panel| {
            panel.child(
                div()
                    .w_full()
                    .flex()
                    .when(narrow, |row| row.flex_col())
                    .items_center()
                    .when(narrow, |row| row.items_stretch())
                    .gap(px(space::SM))
                    .child(
                        Input::new(&username)
                            .id("matrix-username")
                            .aria_label("Matrix username")
                            .content_type(InputContentType::Username)
                            .disabled(signing_in)
                            .w_full(),
                    )
                    .child(
                        Input::new(&password)
                            .id("matrix-password")
                            .aria_label("Matrix password")
                            .content_type(InputContentType::Password)
                            .mask_toggle()
                            .disabled(signing_in)
                            .w_full(),
                    )
                    .child(
                        Button::new("matrix-password-sign-in")
                            .primary()
                            .disabled(signing_in)
                            .label(if signing_in {
                                "Signing in…"
                            } else {
                                "Sign in"
                            })
                            .on_click(move |_, window, cx| on_submit(window, cx)),
                    ),
            )
        })
        .when(authenticated || signing_out, |panel| {
            panel.child(
                div().flex().child(
                    Button::new("matrix-sign-out")
                        .disabled(signing_out)
                        .label(if signing_out {
                            "Signing out…"
                        } else {
                            "Sign out"
                        })
                        .on_click(move |_, window, cx| on_sign_out(window, cx)),
                ),
            )
        })
        .when(!authenticated && !signing_out, |panel| {
            panel.children(local_data_controls(
                local_data_state,
                on_request_local_data_removal,
                on_cancel_local_data_removal,
                on_confirm_local_data_removal,
                palette,
            ))
        })
}

fn local_data_controls(
    state: LocalMatrixDataState,
    on_request: LocalDataAction,
    on_cancel: LocalDataAction,
    on_confirm: LocalDataAction,
    palette: Palette,
) -> Option<gpui_kit::AnyElement> {
    match state {
        LocalMatrixDataState::Checking | LocalMatrixDataState::Absent => None,
        LocalMatrixDataState::Available => Some(
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(space::XS))
                .child(
                    div()
                        .text_size(px(typography::SECTION))
                        .text_color(rgb(palette.text_muted))
                        .child("Encrypted Matrix data is still stored for the last signed-out account."),
                )
                .child(
                    Button::new("matrix-request-local-data-removal")
                        .danger()
                        .label("Remove local data…")
                        .on_click(move |_, window, cx| on_request(window, cx)),
                )
                .into_any_element(),
        ),
        LocalMatrixDataState::ConfirmingRemoval => Some(
            div()
                .id("matrix-local-data-confirmation")
                .test_support()
                .p(px(space::SM))
                .flex()
                .flex_col()
                .items_start()
                .gap(px(space::SM))
                .rounded(px(radius::SM))
                .bg(rgb(palette.danger_soft))
                .text_size(px(typography::SECTION))
                .text_color(rgb(palette.danger))
                .child("Permanently remove the encrypted local Matrix data for the last signed-out account? This cannot be undone.")
                .child(
                    div()
                        .flex()
                        .gap(px(space::SM))
                        .child(
                            Button::new("matrix-cancel-local-data-removal")
                                .label("Cancel")
                                .on_click(move |_, window, cx| on_cancel(window, cx)),
                        )
                        .child(
                            Button::new("matrix-confirm-local-data-removal")
                                .danger()
                                .label("Remove data")
                                .on_click(move |_, window, cx| on_confirm(window, cx)),
                        ),
                )
                .into_any_element(),
        ),
        LocalMatrixDataState::Removing => Some(
            div()
                .id("matrix-local-data-removing-status")
                .test_support()
                .role(Role::Status)
                .aria_label("Removing encrypted local Matrix data…")
                .text_size(px(typography::SECTION))
                .text_color(rgb(palette.accent))
                .child("Removing encrypted local Matrix data…")
                .into_any_element(),
        ),
        LocalMatrixDataState::Removed => Some(
            div()
                .id("matrix-local-data-removed-status")
                .test_support()
                .role(Role::Status)
                .aria_label("Local Matrix data was removed from this device")
                .text_size(px(typography::SECTION))
                .text_color(rgb(palette.success))
                .child("Local Matrix data was removed from this device.")
                .into_any_element(),
        ),
        LocalMatrixDataState::RemovalFailed(error) => Some(
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(px(space::XS))
                .text_size(px(typography::SECTION))
                .text_color(rgb(palette.danger))
                .child(local_data_error_message(error))
                .child(
                    Button::new("matrix-retry-local-data-removal")
                        .danger()
                        .label("Try again")
                        .on_click(move |_, window, cx| on_request(window, cx)),
                )
                .into_any_element(),
        ),
    }
}

fn local_data_error_message(error: LocalMatrixDataError) -> &'static str {
    match error {
        LocalMatrixDataError::ActiveSession => {
            "Sign out before removing encrypted local Matrix data"
        }
        LocalMatrixDataError::CorruptRecord => {
            "The saved local-data record is invalid. No Matrix data was removed"
        }
        LocalMatrixDataError::StorageUnavailable => {
            "Local Matrix data could not be removed. It was kept so you can try again"
        }
    }
}

fn status_content(state: &AccountSessionState, palette: Palette) -> (&'static str, String, u32) {
    match state {
        AccountSessionState::Idle => (
            "◇",
            "Use your Matrix ID or username. The password is sent only to this homeserver.".into(),
            palette.text_muted,
        ),
        AccountSessionState::Restoring => (
            "↻",
            "Restoring your signed-in Matrix session…".into(),
            palette.accent,
        ),
        AccountSessionState::SigningIn => {
            ("↻", "Signing in securely…".into(), palette.accent)
        }
        AccountSessionState::SigningOut => (
            "↻",
            "Signing out while keeping local encrypted data…".into(),
            palette.accent,
        ),
        AccountSessionState::Authenticated(account) => (
            "✓",
            format!("Signed in as {}", account.user_id()),
            palette.success,
        ),
        AccountSessionState::SignedOut(outcome) => match outcome.remote_status() {
            RemoteSignOutStatus::Confirmed => (
                "✓",
                "Signed out. Local encrypted Matrix data was kept on this device".into(),
                palette.success,
            ),
            RemoteSignOutStatus::NotConfirmed => (
                "!",
                "Signed out on this device, but the server could not confirm remote logout. Local encrypted data was kept".into(),
                palette.danger,
            ),
        },
        AccountSessionState::SignOutFailed(_, error) => (
            "!",
            match error {
                SignOutError::NoActiveSession => "There is no active Matrix session to sign out",
                SignOutError::LocalDataRetentionFailed => {
                    "Local Matrix data could not be preserved safely. Nothing was removed; try signing out again"
                }
                SignOutError::LocalCredentialRemovalFailed => {
                    "Local session credentials could not be removed. Try signing out again"
                }
            }
            .into(),
            palette.danger,
        ),
        AccountSessionState::PasswordFailed(error) => {
            ("!", password_error_message(*error).into(), palette.danger)
        }
        AccountSessionState::RestoreFailed(error) => {
            ("!", restore_error_message(*error).into(), palette.danger)
        }
    }
}

fn password_error_message(error: PasswordSignInError) -> &'static str {
    match error {
        PasswordSignInError::MissingCredentials => "Enter a username and password",
        PasswordSignInError::InvalidCredentials => "The username or password is incorrect",
        PasswordSignInError::ConnectionFailed => {
            "The homeserver could not be reached. Check the connection and try again"
        }
        PasswordSignInError::UnsupportedServer => "This homeserver did not accept password sign-in",
        PasswordSignInError::Unexpected => "Sign-in failed safely. Try again",
    }
}

fn restore_error_message(error: SessionRestoreError) -> &'static str {
    match error {
        SessionRestoreError::CredentialStoreUnavailable => {
            "Secure session storage is unavailable. Check storage access, then restart or sign in again"
        }
        SessionRestoreError::CorruptSession => {
            "The saved session is unreadable. Sign in again; local encrypted data was preserved"
        }
        SessionRestoreError::MatrixStoreUnavailable => {
            "The local Matrix store could not be opened. No local data was removed"
        }
        SessionRestoreError::RestoreFailed => "The saved session is no longer valid. Sign in again",
    }
}
