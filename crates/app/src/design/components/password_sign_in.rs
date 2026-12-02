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
use matrix_workspace_core::PasswordSignInError;

use crate::{
    design::tokens::{color, space, typography},
    password_sign_in_state::PasswordSignInState,
};

pub type SubmitPasswordSignIn = Rc<dyn Fn(&mut Window, &mut App)>;

pub fn password_sign_in(
    username: Entity<InputState>,
    password: Entity<InputState>,
    state: PasswordSignInState,
    narrow: bool,
    on_submit: SubmitPasswordSignIn,
) -> impl IntoElement {
    let signing_in = state == PasswordSignInState::SigningIn;
    let authenticated = matches!(state, PasswordSignInState::Authenticated(_));
    let (symbol, status, status_color) = status_content(&state);

    div()
        .id("password-sign-in")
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
                .child("Sign in with a Matrix account"),
        )
        .child(
            div()
                .id("password-sign-in-status")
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
        .when(!authenticated, |panel| {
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
}

fn status_content(state: &PasswordSignInState) -> (&'static str, String, u32) {
    match state {
        PasswordSignInState::Idle => (
            "◇",
            "Use your Matrix ID or username. The password is sent only to this homeserver.".into(),
            color::TEXT_MUTED,
        ),
        PasswordSignInState::SigningIn => ("↻", "Signing in securely…".into(), color::ACCENT),
        PasswordSignInState::Authenticated(account) => (
            "✓",
            format!("Signed in as {}", account.user_id()),
            color::SUCCESS,
        ),
        PasswordSignInState::Failed(error) => ("!", error_message(*error).into(), color::DANGER),
    }
}

fn error_message(error: PasswordSignInError) -> &'static str {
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
