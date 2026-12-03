use std::rc::Rc;

use gpui_kit::component::{
    ActiveTheme as _,
    input::{InputState, TextareaState},
};
use gpui_kit::{
    Context, Entity, FontWeight, IntoElement, Render, ScrollHandle, Subscription,
    TestSupportExt as _, Window, div, prelude::*, px, rgb,
};
use matrix_workspace_core::{AuthenticatedAccount, RemoteSignOutStatus, SignOutOutcome};

use crate::{
    WorkspaceStatus,
    account_session_state::AccountSessionState,
    demo_presentation,
    design::{
        components::{
            AccountSessionActions, AccountSessionPanelConfig, MessageBodyFormat, MessageHeader,
            MessageRowAccessories, MessageRowStyle, SelectRoom, SidebarLayout, WorkspaceEmptyState,
            WorkspaceHeading, account_session_panel, composer, conversation_sidebar, message_row,
            status_banner, workspace_empty_state, workspace_header,
        },
        follow_system_theme,
        tokens::{breakpoint, color, radius, space, typography},
    },
    local_matrix_data_state::LocalMatrixDataState,
};

pub struct ComponentGallery {
    _system_theme: Subscription,
    sidebar_scroll: ScrollHandle,
    composer: Entity<TextareaState>,
    username: Entity<InputState>,
    password: Entity<InputState>,
}

impl ComponentGallery {
    pub fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        Self {
            _system_theme: follow_system_theme(window, cx),
            sidebar_scroll: ScrollHandle::new(),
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
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let width = window.viewport_size().width;
        let is_narrow = width < px(breakpoint::NARROW);
        let palette = color::for_dark_mode(cx.theme().is_dark());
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
            .bg(rgb(palette.surface_subtle))
            .text_color(rgb(palette.text))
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
                            .text_color(rgb(palette.text_muted))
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
                    .child(swatch("Navigation", palette.nav_sidebar, palette))
                    .child(swatch("Active", palette.nav_active, palette))
                    .child(swatch("Accent", palette.accent, palette))
                    .child(swatch("Focus", palette.focus, palette))
                    .child(swatch("Surface", palette.surface, palette))
                    .child(swatch("Success", palette.success, palette))
                    .child(swatch("Warning", palette.warning, palette))
                    .child(swatch("Danger", palette.danger, palette)),
            ))
            .child(section(
                "Empty states",
                div()
                    .flex()
                    .when(is_narrow, |preview| preview.flex_col())
                    .gap(px(space::SM))
                    .children(
                        [
                            WorkspaceEmptyState::Workspace,
                            WorkspaceEmptyState::Unselected,
                            WorkspaceEmptyState::Channel,
                        ]
                        .into_iter()
                        .map(|state| {
                            div()
                                .min_h(px(156.))
                                .flex_1()
                                .flex()
                                .overflow_hidden()
                                .rounded(px(radius::MD))
                                .border_1()
                                .border_color(rgb(palette.border))
                                .child(workspace_empty_state(state, palette))
                        }),
                    ),
            ))
            .child(section(
                "Authentication and local data",
                div()
                    .overflow_hidden()
                    .rounded(px(radius::MD))
                    .border_1()
                    .border_color(rgb(palette.border))
                    .child(account_session_panel(
                        self.username.clone(),
                        self.password.clone(),
                        AccountSessionPanelConfig {
                            state: AccountSessionState::Authenticated(AuthenticatedAccount::new(
                                "@alex:example.org".into(),
                                "https://matrix.example.org/".into(),
                            )),
                            local_data_state: LocalMatrixDataState::Absent,
                            password_sign_in_available: true,
                            sso_providers: None,
                            narrow: is_narrow,
                            palette,
                        },
                        no_op_account_session_actions(),
                    ))
                    .child(account_session_panel(
                        self.username.clone(),
                        self.password.clone(),
                        AccountSessionPanelConfig {
                            state: AccountSessionState::SignedOut(SignOutOutcome::new(
                                RemoteSignOutStatus::Confirmed,
                            )),
                            local_data_state: LocalMatrixDataState::Available,
                            password_sign_in_available: true,
                            sso_providers: Some(vec![matrix_workspace_core::SignInProvider::new(
                                "gitlab".into(),
                                "GitLab".into(),
                            )]),
                            narrow: is_narrow,
                            palette,
                        },
                        no_op_account_session_actions(),
                    ))
                    .child(account_session_panel(
                        self.username.clone(),
                        self.password.clone(),
                        AccountSessionPanelConfig {
                            state: AccountSessionState::SignedOut(SignOutOutcome::new(
                                RemoteSignOutStatus::Confirmed,
                            )),
                            local_data_state: LocalMatrixDataState::ConfirmingRemoval,
                            password_sign_in_available: false,
                            sso_providers: None,
                            narrow: is_narrow,
                            palette,
                        },
                        no_op_account_session_actions(),
                    )),
            ))
            .child(section(
                "Status states",
                div()
                    .overflow_hidden()
                    .rounded(px(radius::MD))
                    .border_1()
                    .border_color(rgb(palette.border))
                    .child(status_banner(WorkspaceStatus::Preview, palette, None))
                    .child(status_banner(WorkspaceStatus::Offline, palette, None))
                    .child(status_banner(WorkspaceStatus::Error, palette, None)),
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
                        SidebarLayout {
                            back: None,
                            workspace_control: None,
                            invitations: Vec::new(),
                            start_direct_message: None,
                            channel_actions: None,
                            space_scope: None,
                            palette,
                            scroll: self.sidebar_scroll.clone(),
                        },
                    )),
            ))
            .child(section(
                "Conversation primitives",
                div()
                    .overflow_hidden()
                    .rounded(px(radius::MD))
                    .border_1()
                    .border_color(rgb(palette.border))
                    .bg(rgb(palette.surface))
                    .child(workspace_header(
                        WorkspaceHeading::Conversation {
                            name: crate::presentation::conversation_label(selected_room),
                            topic: selected_room.topic.clone(),
                            member_count: presentation.room_member_count(&selected_room.id),
                        },
                        is_narrow,
                        None,
                        None,
                        palette,
                    ))
                    .child(
                        div().h(px(118.)).child(message_row(
                            2,
                            message.clone(),
                            presentation
                                .message_extras(&message.id)
                                .cloned()
                                .unwrap_or_default(),
                            MessageRowStyle {
                                narrow: is_narrow,
                                width: width - px(2. * space::XXL + 2.),
                                palette,
                                format: MessageBodyFormat::PreviewMarkdown,
                                header: MessageHeader::Full,
                            },
                            MessageRowAccessories::default(),
                        )),
                    )
                    .child(composer(
                        self.composer.clone(),
                        crate::presentation::message_prompt(selected_room),
                        is_narrow,
                        palette,
                        None,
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

fn swatch(label: &'static str, value: u32, palette: color::Palette) -> impl IntoElement {
    div()
        .w(px(128.))
        .overflow_hidden()
        .rounded(px(radius::SM))
        .border_1()
        .border_color(rgb(palette.border))
        .bg(rgb(palette.surface))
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
        submit_sso: Rc::new(|_, _, _| {}),
        cancel_sso: Rc::new(|_, _| {}),
        sign_out: Rc::new(|_, _| {}),
        request_local_data_removal: Rc::new(|_, _| {}),
        cancel_local_data_removal: Rc::new(|_, _| {}),
        confirm_local_data_removal: Rc::new(|_, _| {}),
    }
}
