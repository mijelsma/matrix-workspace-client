use std::{collections::HashMap, rc::Rc};

use gpui_kit::component::{
    ActiveTheme as _,
    button::Button,
    input::{InputState, TextareaState},
};
use gpui_kit::{
    ClickEvent, Context, Entity, IntoElement, KeyDownEvent, Render, ScrollHandle, Subscription,
    Task, TestSupportExt as _, Window, assets::IconName, div, prelude::*, px, rgb, size,
};
use matrix_workspace_core::{
    AppearancePreferenceStore, ConversationDrafts, HomeserverDiscovery, LocalMatrixData,
    LocalMatrixDataError, LocalMatrixDataStatus, Message, PasswordAuthenticator,
    PasswordSignInError, PasswordSignInRequest, SessionSignOut, WorkspaceSnapshot,
};

use crate::{
    AccountSessionServices, DirectMessageItem, MessageExtras, WorkspacePresentation,
    WorkspaceStatus,
    account_session_state::AccountSessionState,
    appearance_settings::AppearanceSettings,
    design::{
        components::{
            AccountSessionActions, AccountSessionPanelConfig, LocalDataAction, SelectRoom,
            SidebarLayout, SubmitPasswordSignIn, SubmitSignOut, account_session_panel, composer,
            conversation_header, conversation_sidebar, homeserver_connection, message_row,
            status_banner, workspace_rail,
        },
        tokens::{breakpoint, color, radius, space, typography},
    },
    homeserver_connection_state::HomeserverConnectionState,
    local_matrix_data_state::LocalMatrixDataState,
    narrow_navigation::NarrowNavigation,
};

pub struct WorkspaceScreen {
    appearance: Entity<AppearanceSettings>,
    narrow_navigation: NarrowNavigation,
    _navigation_resize: Subscription,
    workspace: WorkspaceSnapshot,
    workspace_subtitle: Option<String>,
    direct_messages: Vec<DirectMessageItem>,
    message_extras: Rc<HashMap<String, MessageExtras>>,
    room_member_counts: HashMap<String, u32>,
    status: Option<WorkspaceStatus>,
    sidebar_scroll: ScrollHandle,
    timeline_scroll: gpui_kit::base::VirtualListScrollHandle,
    composer: Entity<TextareaState>,
    drafts: ConversationDrafts,
    homeserver_discovery: Rc<dyn HomeserverDiscovery>,
    homeserver_input: Entity<InputState>,
    homeserver_state: HomeserverConnectionState,
    homeserver_request: Option<Task<()>>,
    homeserver_request_id: u64,
    password_authenticator: Rc<dyn PasswordAuthenticator>,
    username_input: Entity<InputState>,
    password_input: Entity<InputState>,
    account_session_state: AccountSessionState,
    // Retaining the task ties restore cancellation to the owning screen.
    _session_restore_request: Option<Task<()>>,
    session_sign_out: Rc<dyn SessionSignOut>,
    sign_out_request: Option<Task<()>>,
    local_matrix_data: Rc<dyn LocalMatrixData>,
    local_matrix_data_state: LocalMatrixDataState,
    local_data_removal_request: Option<Task<()>>,
    password_request: Option<Task<()>>,
    password_request_id: u64,
}

impl WorkspaceScreen {
    pub fn new(
        presentation: WorkspacePresentation,
        homeserver_discovery: Rc<dyn HomeserverDiscovery>,
        account_session_services: AccountSessionServices,
        appearance_store: Rc<dyn AppearancePreferenceStore>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let appearance = cx.new(|cx| AppearanceSettings::new(appearance_store, window, cx));
        let navigation_resize = cx.observe_window_bounds(window, |screen, window, cx| {
            if window.viewport_size().width >= px(breakpoint::NARROW) {
                screen.set_narrow_navigation(false, window, cx);
            }
        });
        let AccountSessionServices {
            password_authenticator,
            session_restorer,
            session_sign_out,
            local_matrix_data,
        } = account_session_services;
        let WorkspacePresentation {
            workspace,
            workspace_subtitle,
            direct_messages,
            message_extras,
            room_member_counts,
            status,
        } = presentation;
        let placeholder = selected_room_placeholder(&workspace);
        let composer = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder(placeholder)
                .rows(2)
        });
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
        let session_restore_request = Some(cx.spawn(async move |screen, cx| {
            let result = session_restorer.restore().await;
            let local_data_result = local_data_status.status().await;
            let _ = screen.update(cx, |screen, cx| {
                screen.account_session_state = match result {
                    Ok(Some(account)) => AccountSessionState::Authenticated(account),
                    Ok(None) => AccountSessionState::Idle,
                    Err(error) => AccountSessionState::RestoreFailed(error),
                };
                screen.local_matrix_data_state = match local_data_result {
                    Ok(LocalMatrixDataStatus::Absent) => LocalMatrixDataState::Absent,
                    Ok(LocalMatrixDataStatus::Available) => LocalMatrixDataState::Available,
                    Err(error) => LocalMatrixDataState::RemovalFailed(error),
                };
                cx.notify();
            });
        }));

        Self {
            appearance,
            narrow_navigation: NarrowNavigation::new(cx),
            _navigation_resize: navigation_resize,
            workspace,
            workspace_subtitle,
            direct_messages,
            message_extras: Rc::new(message_extras),
            room_member_counts,
            status,
            timeline_scroll: gpui_kit::base::VirtualListScrollHandle::new(),
            sidebar_scroll: ScrollHandle::new(),
            composer,
            drafts: ConversationDrafts::default(),
            homeserver_discovery,
            homeserver_input,
            homeserver_state: HomeserverConnectionState::Idle,
            homeserver_request: None,
            homeserver_request_id: 0,
            password_authenticator,
            username_input,
            password_input,
            account_session_state: AccountSessionState::Restoring,
            _session_restore_request: session_restore_request,
            session_sign_out,
            sign_out_request: None,
            local_matrix_data,
            local_matrix_data_state: LocalMatrixDataState::Checking,
            local_data_removal_request: None,
            password_request: None,
            password_request_id: 0,
        }
    }

    fn select_room(&mut self, room_id: String, window: &mut Window, cx: &mut Context<Self>) {
        let previous_room = self.workspace.selected_room().map(|room| room.id.clone());
        if previous_room.as_deref() == Some(room_id.as_str()) {
            self.set_narrow_navigation(false, window, cx);
            return;
        }
        if self.workspace.select_room(&room_id).is_err() {
            return;
        }

        let draft = self.drafts.switch(
            previous_room,
            self.composer.read(cx).value().to_string(),
            &room_id,
        );
        let placeholder = selected_room_placeholder(&self.workspace);
        self.composer.update(cx, |state, cx| {
            // Loading a draft clears the previous conversation's undo and IME state.
            state.set_value(draft, window, cx);
            state.set_placeholder(placeholder, window, cx);
        });
        self.narrow_navigation.set_open(false, window, cx);
        cx.notify();
    }

    fn set_narrow_navigation(&mut self, open: bool, window: &mut Window, cx: &mut Context<Self>) {
        if self.narrow_navigation.set_open(open, window, cx) {
            cx.notify();
        }
    }

    fn connect_homeserver(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.reset_password_sign_in(window, cx);
        let input = self.homeserver_input.read(cx).value().to_string();
        let discovery = self.homeserver_discovery.clone();
        self.homeserver_request_id = self.homeserver_request_id.wrapping_add(1);
        let request_id = self.homeserver_request_id;
        self.homeserver_state = HomeserverConnectionState::Checking;
        cx.notify();

        // Replacing the owned GPUI task cancels an older request. The request id
        // also rejects a result that completes while cancellation is observed.
        self.homeserver_request = Some(cx.spawn(async move |screen, cx| {
            let result = discovery.discover(input).await;
            let _ = screen.update(cx, |screen, cx| {
                if screen.homeserver_request_id != request_id {
                    return;
                }
                screen.homeserver_state = result.into();
                cx.notify();
            });
        }));
    }

    fn reset_password_sign_in(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.password_request_id = self.password_request_id.wrapping_add(1);
        self.password_request = None;
        self.account_session_state = AccountSessionState::Idle;
        self.username_input
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.password_input
            .update(cx, |input, cx| input.set_value("", window, cx));
    }

    fn sign_in_with_password(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.password_request_id = self.password_request_id.wrapping_add(1);
        let request_id = self.password_request_id;
        self.password_request = None;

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
        self.account_session_state = AccountSessionState::SigningIn;
        cx.notify();

        let authenticator = self.password_authenticator.clone();
        self.password_request = Some(cx.spawn(async move |screen, cx| {
            let result = authenticator.authenticate(request).await;
            let _ = screen.update(cx, |screen, cx| {
                if screen.password_request_id != request_id {
                    return;
                }
                screen.account_session_state = match result {
                    Ok(account) => AccountSessionState::Authenticated(account),
                    Err(error) => AccountSessionState::PasswordFailed(error),
                };
                cx.notify();
            });
        }));
    }

    fn sign_out(&mut self, cx: &mut Context<Self>) {
        if self.sign_out_request.is_some() {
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
        self.sign_out_request = Some(cx.spawn(async move |screen, cx| {
            let result = session_sign_out.sign_out().await;
            let local_data_result = if result.is_ok() {
                Some(local_matrix_data.status().await)
            } else {
                None
            };
            let _ = screen.update(cx, |screen, cx| {
                screen.sign_out_request = None;
                screen.account_session_state = match result {
                    Ok(outcome) => {
                        screen.local_matrix_data_state = match local_data_result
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
        self.local_data_removal_request = Some(cx.spawn(async move |screen, cx| {
            let result = local_matrix_data.remove().await;
            let _ = screen.update(cx, |screen, cx| {
                screen.local_data_removal_request = None;
                screen.local_matrix_data_state = match result {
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
}

impl Render for WorkspaceScreen {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let width = window.viewport_size().width;
        let palette = color::for_dark_mode(cx.theme().is_dark());
        let is_narrow = width < px(breakpoint::NARROW);
        let is_wide = width >= px(breakpoint::WIDE);
        let navigation_open = is_narrow && self.narrow_navigation.is_open;
        let back = navigation_open.then(|| {
            Button::new("back-to-conversation")
                .compact()
                .icon(IconName::ArrowLeft)
                .label("Back")
                .accessibility_label("Back to conversation")
                .track_focus(&self.narrow_navigation.back_focus)
                .on_click(cx.listener(|screen, _: &ClickEvent, window, cx| {
                    screen.set_narrow_navigation(false, window, cx);
                }))
                .into_any_element()
        });
        let navigation_control = (is_narrow && !navigation_open).then(|| {
            Button::new("open-channel-navigation")
                .compact()
                .icon(IconName::Menu)
                .accessibility_label("Browse channels")
                .track_focus(&self.narrow_navigation.trigger_focus)
                .on_click(cx.listener(|screen, _: &ClickEvent, window, cx| {
                    screen.set_narrow_navigation(true, window, cx);
                }))
                .into_any_element()
        });
        let timeline_width = if is_wide {
            width
                - px(crate::design::tokens::dimension::WORKSPACE_RAIL)
                - px(crate::design::tokens::dimension::SIDEBAR)
        } else if is_narrow {
            width
        } else {
            width - px(crate::design::tokens::dimension::SIDEBAR)
        };
        let selected_room_id = self.workspace.selected_room().map(|room| room.id.clone());
        let selected_room = self.workspace.selected_room().cloned();
        let workspace_name = self.workspace.name.clone();
        let rooms = self.workspace.rooms().to_vec();
        let unread_count = self.workspace.total_unread_count();
        let password_sign_in_available = self.password_homeserver().is_some();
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
        let show_account_session = password_sign_in_available
            || !matches!(self.account_session_state, AccountSessionState::Idle)
            || !matches!(
                self.local_matrix_data_state,
                LocalMatrixDataState::Checking | LocalMatrixDataState::Absent
            );
        let entity = cx.entity();
        let on_select: SelectRoom = Rc::new(move |room_id, window, cx| {
            entity.update(cx, |screen, cx| screen.select_room(room_id, window, cx));
        });
        let entity = cx.entity();
        let on_connect = Rc::new(move |window: &mut Window, cx: &mut gpui_kit::App| {
            entity.update(cx, |screen, cx| screen.connect_homeserver(window, cx));
        });
        let entity = cx.entity();
        let on_password_sign_in: SubmitPasswordSignIn =
            Rc::new(move |window: &mut Window, cx: &mut gpui_kit::App| {
                entity.update(cx, |screen, cx| screen.sign_in_with_password(window, cx));
            });
        let entity = cx.entity();
        let on_sign_out: SubmitSignOut = Rc::new(move |_: &mut Window, cx: &mut gpui_kit::App| {
            entity.update(cx, |screen, cx| screen.sign_out(cx));
        });
        let entity = cx.entity();
        let on_request_local_data_removal: LocalDataAction =
            Rc::new(move |_: &mut Window, cx: &mut gpui_kit::App| {
                entity.update(cx, |screen, cx| screen.request_local_data_removal(cx));
            });
        let entity = cx.entity();
        let on_cancel_local_data_removal: LocalDataAction =
            Rc::new(move |_: &mut Window, cx: &mut gpui_kit::App| {
                entity.update(cx, |screen, cx| screen.cancel_local_data_removal(cx));
            });
        let entity = cx.entity();
        let on_confirm_local_data_removal: LocalDataAction =
            Rc::new(move |_: &mut Window, cx: &mut gpui_kit::App| {
                entity.update(cx, |screen, cx| screen.remove_local_data(cx));
            });

        div()
            .id("workspace-shell")
            .on_key_down(cx.listener(|screen, event: &KeyDownEvent, window, cx| {
                if screen.narrow_navigation.is_open && event.keystroke.key == "escape" {
                    cx.stop_propagation();
                    window.prevent_default();
                    screen.set_narrow_navigation(false, window, cx);
                }
            }))
            .size_full()
            .min_w(px(0.))
            .flex()
            .overflow_hidden()
            .bg(rgb(palette.surface))
            .text_color(rgb(palette.text))
            .when(is_wide, |shell| {
                shell.child(workspace_rail(
                    workspace_name.clone(),
                    unread_count,
                    palette,
                ))
            })
            .when(!is_narrow || navigation_open, |shell| {
                shell.child(conversation_sidebar(
                    workspace_name,
                    self.workspace_subtitle.clone(),
                    rooms,
                    selected_room_id,
                    self.direct_messages.clone(),
                    on_select,
                    SidebarLayout {
                        back,
                        palette,
                        scroll: self.sidebar_scroll.clone(),
                    },
                ))
            })
            .children((!navigation_open).then(|| {
                div()
                    .id("conversation-pane")
                    .min_w(px(0.))
                    .h_full()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .children(selected_room.map(|room| {
                        let room_name = room.name.clone();
                        let member_count = self.room_member_counts.get(&room.id).copied();
                        let messages = Rc::new(room.messages);
                        let message_extras = self.message_extras.clone();
                        let row_sizes = Rc::new(
                            messages
                                .iter()
                                .map(|message| {
                                    let has_accessories = message_extras
                                        .get(&message.id)
                                        .is_some_and(MessageExtras::has_accessories);
                                    size(
                                        timeline_width,
                                        px(timeline_row_height(
                                            message,
                                            is_narrow,
                                            timeline_width,
                                            has_accessories,
                                        )),
                                    )
                                })
                                .collect::<Vec<_>>(),
                        );

                        div()
                            .size_full()
                            .flex()
                            .flex_col()
                            .child(conversation_header(
                                room.name,
                                room.topic,
                                member_count,
                                is_narrow,
                                navigation_control,
                                Some(self.appearance.clone().into_any_element()),
                                palette,
                            ))
                            .children(self.status.map(|status| status_banner(status, palette)))
                            .when(
                                !session_restoring
                                    && !session_account_active
                                    && !local_data_action_active,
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
                                        narrow: is_narrow,
                                        palette,
                                    },
                                    AccountSessionActions {
                                        submit_password: on_password_sign_in,
                                        sign_out: on_sign_out,
                                        request_local_data_removal: on_request_local_data_removal,
                                        cancel_local_data_removal: on_cancel_local_data_removal,
                                        confirm_local_data_removal: on_confirm_local_data_removal,
                                    },
                                )
                            }))
                            .child(if messages.is_empty() {
                                empty_conversation(room_name.clone(), palette).into_any_element()
                            } else {
                                div()
                                    .id("timeline")
                                    .test_support()
                                    .min_h(px(0.))
                                    .flex_1()
                                    .bg(rgb(palette.surface))
                                    .child(
                                        gpui_kit::base::v_virtual_list(
                                            cx.entity(),
                                            "timeline-list",
                                            row_sizes,
                                            move |_, range, _, _| {
                                                range
                                                    .map(|index| {
                                                        message_row(
                                                            index,
                                                            messages[index].clone(),
                                                            message_extras
                                                                .get(&messages[index].id)
                                                                .cloned()
                                                                .unwrap_or_default(),
                                                            is_narrow,
                                                            timeline_width,
                                                            palette,
                                                        )
                                                    })
                                                    .collect()
                                            },
                                        )
                                        .track_scroll(&self.timeline_scroll),
                                    )
                                    .into_any_element()
                            })
                            .child(composer(
                                self.composer.clone(),
                                room_name,
                                is_narrow,
                                palette,
                            ))
                    }))
            }))
    }
}

fn selected_room_placeholder(workspace: &WorkspaceSnapshot) -> String {
    workspace
        .selected_room()
        .map(|room| format!("Message #{}", room.name))
        .unwrap_or_else(|| "Write a message".into())
}

fn timeline_row_height(
    message: &Message,
    narrow: bool,
    timeline_width: gpui_kit::Pixels,
    has_accessories: bool,
) -> f32 {
    let characters_per_line = if narrow {
        46
    } else if timeline_width < px(700.) {
        56
    } else {
        82
    };
    let lines = message
        .body
        .chars()
        .count()
        .div_ceil(characters_per_line)
        .max(1);
    let decoration = if has_accessories { 30. } else { 0. };
    (70. + (lines.saturating_sub(1) as f32 * 21.) + decoration).clamp(82., 166.)
}

fn empty_conversation(room_name: String, palette: color::Palette) -> impl IntoElement {
    div()
        .id("empty-conversation")
        .min_h(px(0.))
        .flex_1()
        .flex()
        .items_center()
        .justify_center()
        .bg(rgb(palette.surface_subtle))
        .child(
            div()
                .max_w(px(380.))
                .p(px(space::XXL))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(space::SM))
                .rounded(px(radius::LG))
                .border_1()
                .border_color(rgb(palette.border))
                .bg(rgb(palette.surface))
                .text_align(gpui_kit::TextAlign::Center)
                .child(
                    div()
                        .text_size(px(28.))
                        .text_color(rgb(palette.accent))
                        .child("#"),
                )
                .child(
                    div()
                        .text_size(px(typography::TITLE))
                        .child(format!("Start #{room_name}")),
                )
                .child(
                    div()
                        .text_size(px(typography::BODY))
                        .text_color(rgb(palette.text_muted))
                        .child("This channel is ready for its first message."),
                ),
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn message_rows_grow_for_longer_content_and_narrow_widths() {
        let message = Message::new("id", "Maya Chen", "09:12", "a".repeat(150));

        assert!(
            timeline_row_height(&message, true, px(620.), false)
                > timeline_row_height(&message, false, px(868.), false)
        );
    }
}
