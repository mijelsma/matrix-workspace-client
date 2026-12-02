use std::rc::Rc;

use gpui_kit::component::input::{InputState, TextareaState};
use gpui_kit::{
    Context, Entity, FontWeight, IntoElement, Render, TestSupportExt as _, Window, div, prelude::*,
    px, rgb,
};
use matrix_workspace_core::{AuthenticatedAccount, RemoteSignOutStatus, SignOutOutcome};

use crate::{
    WorkspaceStatus,
    account_session_state::AccountSessionState,
    demo_presentation,
    design::{
        components::{
            AccountSessionActions, SelectRoom, account_session_panel, composer,
            conversation_header, conversation_sidebar, message_row, status_banner,
        },
        tokens::{breakpoint, color, radius, space, typography},
    },
    local_matrix_data_state::LocalMatrixDataState,
};

pub struct ComponentGallery {
    composer: Entity<TextareaState>,
    username: Entity<InputState>,
    password: Entity<InputState>,
}

impl ComponentGallery {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            composer: cx.new(|cx| {
                TextareaState::new(window, cx)
                    .placeholder("Message #design-system")
                    .rows(2)
            }),
            username: cx
                .new(|cx| InputState::new(window, cx).placeholder("@you:example.org or username")),
            password: cx.new(|cx| {
                InputState::new(window, cx)
                    .placeholder("Password")
                    .masked(true)
            }),
        }
    }
}

impl Render for ComponentGallery {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        let is_narrow = window.viewport_size().width < px(breakpoint::NARROW);
        let presentation = demo_presentation();
        let workspace = presentation.workspace();
        let selected_room = workspace
            .selected_room()
            .expect("the gallery fixture must select a room");
        let message = selected_room.messages[2].clone();
        let no_op: SelectRoom = Rc::new(|_, _, _| {});

        div()
            .id("component-gallery")
            .test_support()
            .size_full()
            .overflow_y_scroll()
            .bg(rgb(color::SURFACE_SUBTLE))
            .text_color(rgb(color::TEXT))
            .p(px(space::XXL))
            .flex()
            .flex_col()
            .gap(px(space::XL))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(space::XS))
                    .child(
                        div()
                            .text_size(px(24.))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("Workspace component gallery"),
                    )
                    .child(
                        div()
                            .text_size(px(typography::BODY))
                            .text_color(rgb(color::TEXT_MUTED))
                            .child(
                                "Shared tokens, recurring components, and representative states.",
                            ),
                    ),
            )
            .child(section(
                "Core palette",
                div()
                    .flex()
                    .flex_wrap()
                    .gap(px(space::SM))
                    .child(swatch("Navigation", color::NAV_SIDEBAR))
                    .child(swatch("Active", color::NAV_ACTIVE))
                    .child(swatch("Accent", color::ACCENT))
                    .child(swatch("Focus", color::FOCUS))
                    .child(swatch("Surface", color::SURFACE))
                    .child(swatch("Success", color::SUCCESS))
                    .child(swatch("Warning", color::WARNING))
                    .child(swatch("Danger", color::DANGER)),
            ))
            .child(section(
                "Authentication and local data",
                div()
                    .overflow_hidden()
                    .rounded(px(radius::MD))
                    .border_1()
                    .border_color(rgb(color::BORDER))
                    .child(account_session_panel(
                        self.username.clone(),
                        self.password.clone(),
                        AccountSessionState::Authenticated(AuthenticatedAccount::new(
                            "@alex:example.org".into(),
                        )),
                        LocalMatrixDataState::Absent,
                        true,
                        is_narrow,
                        no_op_account_session_actions(),
                    ))
                    .child(account_session_panel(
                        self.username.clone(),
                        self.password.clone(),
                        AccountSessionState::SignedOut(SignOutOutcome::new(
                            RemoteSignOutStatus::Confirmed,
                        )),
                        LocalMatrixDataState::Available,
                        true,
                        is_narrow,
                        no_op_account_session_actions(),
                    ))
                    .child(account_session_panel(
                        self.username.clone(),
                        self.password.clone(),
                        AccountSessionState::SignedOut(SignOutOutcome::new(
                            RemoteSignOutStatus::Confirmed,
                        )),
                        LocalMatrixDataState::ConfirmingRemoval,
                        false,
                        is_narrow,
                        no_op_account_session_actions(),
                    )),
            ))
            .child(section(
                "Status states",
                div()
                    .overflow_hidden()
                    .rounded(px(radius::MD))
                    .border_1()
                    .border_color(rgb(color::BORDER))
                    .child(status_banner(WorkspaceStatus::Preview))
                    .child(status_banner(WorkspaceStatus::Offline))
                    .child(status_banner(WorkspaceStatus::Error)),
            ))
            .child(section(
                "Sidebar",
                div()
                    .w(px(248.))
                    .h(px(360.))
                    .overflow_hidden()
                    .rounded(px(radius::MD))
                    .child(conversation_sidebar(
                        workspace.name.clone(),
                        presentation.workspace_subtitle().map(str::to_owned),
                        workspace.rooms().to_vec(),
                        workspace.selected_room().map(|room| room.id.clone()),
                        presentation.direct_messages().to_vec(),
                        no_op,
                    )),
            ))
            .child(section(
                "Conversation primitives",
                div()
                    .overflow_hidden()
                    .rounded(px(radius::MD))
                    .border_1()
                    .border_color(rgb(color::BORDER))
                    .bg(rgb(color::SURFACE))
                    .child(conversation_header(
                        selected_room.name.clone(),
                        selected_room.topic.clone(),
                        presentation.room_member_count(&selected_room.id),
                        false,
                    ))
                    .child(
                        div().h(px(118.)).child(message_row(
                            2,
                            message.clone(),
                            presentation
                                .message_extras(&message.id)
                                .cloned()
                                .unwrap_or_default(),
                            false,
                            px(960.),
                        )),
                    )
                    .child(composer(
                        self.composer.clone(),
                        selected_room.name.clone(),
                        false,
                    )),
            ))
    }
}

fn section(title: &'static str, content: impl IntoElement) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .gap(px(space::SM))
        .child(
            div()
                .text_size(px(typography::BODY))
                .font_weight(FontWeight::SEMIBOLD)
                .child(title),
        )
        .child(content)
}

fn swatch(label: &'static str, value: u32) -> impl IntoElement {
    div()
        .w(px(128.))
        .overflow_hidden()
        .rounded(px(radius::SM))
        .border_1()
        .border_color(rgb(color::BORDER))
        .bg(rgb(color::SURFACE))
        .child(div().h(px(48.)).bg(rgb(value)))
        .child(
            div()
                .p(px(space::SM))
                .text_size(px(typography::META))
                .child(label),
        )
}

fn no_op_account_session_actions() -> AccountSessionActions {
    AccountSessionActions {
        submit_password: Rc::new(|_, _| {}),
        sign_out: Rc::new(|_, _| {}),
        request_local_data_removal: Rc::new(|_, _| {}),
        cancel_local_data_removal: Rc::new(|_, _| {}),
        confirm_local_data_removal: Rc::new(|_, _| {}),
    }
}
