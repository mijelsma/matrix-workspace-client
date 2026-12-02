use std::rc::Rc;

use gpui_kit::component::{
    button::{Button, ButtonVariants as _},
    input::{Input, InputState},
};
use gpui_kit::{
    App, Entity, FontWeight, IntoElement, Role, TestSupportExt as _, Window, div, prelude::*, px,
    rgb,
};
use matrix_workspace_core::HomeserverDiscoveryError;

use crate::{
    design::tokens::{color, space, typography},
    homeserver_connection_state::HomeserverConnectionState,
};

type ConnectHomeserver = Rc<dyn Fn(&mut Window, &mut App)>;

pub fn homeserver_connection(
    input: Entity<InputState>,
    state: HomeserverConnectionState,
    narrow: bool,
    on_connect: ConnectHomeserver,
) -> impl IntoElement {
    let checking = state == HomeserverConnectionState::Checking;
    let (symbol, status, status_color) = status_content(&state);
    let connect = on_connect.clone();

    div()
        .id("homeserver-connection")
        .test_support()
        .px(px(if narrow { space::LG } else { space::XXL }))
        .py(px(space::MD))
        .flex()
        .when(narrow, |panel| panel.flex_col())
        .items_center()
        .when(narrow, |panel| panel.items_start())
        .justify_between()
        .gap(px(space::MD))
        .border_b_1()
        .border_color(rgb(color::BORDER))
        .bg(rgb(color::SURFACE_SUBTLE))
        .child(
            div()
                .min_w(px(0.))
                .flex()
                .flex_col()
                .gap(px(space::XS))
                .child(
                    div()
                        .text_size(px(typography::META))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("Connect a Matrix homeserver"),
                )
                .child(
                    div()
                        .id("homeserver-status")
                        .test_support()
                        .role(Role::Status)
                        .aria_label(status.clone())
                        .flex()
                        .gap(px(space::XS))
                        .text_size(px(typography::SECTION))
                        .text_color(rgb(status_color))
                        .child(symbol)
                        .child(status),
                ),
        )
        .child(
            div()
                .w_full()
                .when(!narrow, |row| row.w(px(420.)))
                .flex()
                .items_center()
                .gap(px(space::SM))
                .child(
                    Input::new(&input)
                        .id("homeserver-input")
                        .aria_label("Matrix homeserver")
                        .w_full(),
                )
                .child(
                    Button::new("homeserver-check")
                        .primary()
                        .label(if checking {
                            "Check again"
                        } else {
                            "Check server"
                        })
                        .on_click(move |_, window, cx| connect(window, cx)),
                ),
        )
}

fn status_content(state: &HomeserverConnectionState) -> (&'static str, String, u32) {
    match state {
        HomeserverConnectionState::Idle => (
            "◇",
            "No credentials are sent during this check".into(),
            color::TEXT_MUTED,
        ),
        HomeserverConnectionState::Checking => (
            "↻",
            "Discovering and checking the server…".into(),
            color::ACCENT,
        ),
        HomeserverConnectionState::Available(result) => (
            "✓",
            format!(
                "Server available at {} · {} Matrix versions",
                result.resolved_homeserver(),
                result.supported_versions().len(),
            ),
            color::SUCCESS,
        ),
        HomeserverConnectionState::Failed(error) => {
            ("!", error_message(*error).into(), color::DANGER)
        }
    }
}

fn error_message(error: HomeserverDiscoveryError) -> &'static str {
    match error {
        HomeserverDiscoveryError::InvalidInput => {
            "Enter a server name or secure Matrix homeserver URL"
        }
        HomeserverDiscoveryError::DiscoveryFailed => {
            "The homeserver could not be discovered from that server name"
        }
        HomeserverDiscoveryError::ConnectionFailed => "The homeserver could not be reached",
        HomeserverDiscoveryError::UnsupportedServer => {
            "The server did not return supported Matrix versions"
        }
    }
}
