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
    PasswordSignInError, RemoteSignOutStatus, SessionRestoreError, SignOutError,
};

use crate::{
    account_session_state::AccountSessionState,
    design::tokens::{color, space, typography},
};

pub type SubmitPasswordSignIn = Rc<dyn Fn(&mut Window, &mut App)>;
pub type SubmitSignOut = Rc<dyn Fn(&mut Window, &mut App)>;

pub fn account_session_panel(
    username: Entity<InputState>,
    password: Entity<InputState>,
    state: AccountSessionState,
    password_sign_in_available: bool,
    narrow: bool,
    on_submit: SubmitPasswordSignIn,
    on_sign_out: SubmitSignOut,
) -> impl IntoElement {
    let signing_in = state == AccountSessionState::SigningIn;
    let restoring = state == AccountSessionState::Restoring;
    let authenticated = matches!(
        state,
        AccountSessionState::Authenticated(_) | AccountSessionState::SignOutFailed(_, _)
    );
    let signing_out = state == AccountSessionState::SigningOut;
    let show_password_form = password_sign_in_available && !authenticated && !restoring;
    let (symbol, status, status_color) = status_content(&state);

    div()
        .id("account-session")
        .test_support()
        .px(px(if narrow { space::LG } else { space::XXL }))
        .py(px(space::MD))
        .flex()
        .flex_col()
        .gap(px(space::SM))
        .border_b_1()
        .border_color(rgb(color::BORDER))
        .bg(rgb(color::SURFACE))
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
}

fn status_content(state: &AccountSessionState) -> (&'static str, String, u32) {
    match state {
        AccountSessionState::Idle => (
            "◇",
            "Use your Matrix ID or username. The password is sent only to this homeserver.".into(),
            color::TEXT_MUTED,
        ),
        AccountSessionState::Restoring => (
            "↻",
            "Restoring your signed-in Matrix session…".into(),
            color::ACCENT,
        ),
        AccountSessionState::SigningIn => ("↻", "Signing in securely…".into(), color::ACCENT),
        AccountSessionState::SigningOut => (
            "↻",
            "Signing out while keeping local encrypted data…".into(),
            color::ACCENT,
        ),
        AccountSessionState::Authenticated(account) => (
            "✓",
            format!("Signed in as {}", account.user_id()),
            color::SUCCESS,
        ),
        AccountSessionState::SignedOut(outcome) => match outcome.remote_status() {
            RemoteSignOutStatus::Confirmed => (
                "✓",
                "Signed out. Local encrypted Matrix data was kept on this device".into(),
                color::SUCCESS,
            ),
            RemoteSignOutStatus::NotConfirmed => (
                "!",
                "Signed out on this device, but the server could not confirm remote logout. Local encrypted data was kept".into(),
                color::DANGER,
            ),
        },
        AccountSessionState::SignOutFailed(_, error) => (
            "!",
            match error {
                SignOutError::NoActiveSession => "There is no active Matrix session to sign out",
                SignOutError::LocalCredentialRemovalFailed => {
                    "Local session credentials could not be removed. Try signing out again"
                }
            }
            .into(),
            color::DANGER,
        ),
        AccountSessionState::PasswordFailed(error) => {
            ("!", password_error_message(*error).into(), color::DANGER)
        }
        AccountSessionState::RestoreFailed(error) => {
            ("!", restore_error_message(*error).into(), color::DANGER)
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
