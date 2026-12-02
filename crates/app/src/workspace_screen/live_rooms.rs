use std::rc::Rc;

use gpui_kit::{
    App, ClickEvent, Context, Entity, IntoElement, ScrollHandle, Subscription, Task, Window,
    component::button::Button,
};
use matrix_workspace_core::{
    AuthenticatedAccount, ConversationDrafts, JoinedRoomsError, RoomAccess,
};

use super::{WorkspaceScreen, message_delivery::MessageDelivery, room_history::RoomHistory};
use crate::{design::components::WorkspaceEmptyState, workspace_connection::WorkspaceConnection};

pub(super) struct LiveRooms {
    pub(super) source: Rc<dyn RoomAccess>,
    pub(super) history: RoomHistory,
    pub(super) delivery: MessageDelivery,
    account: Option<AuthenticatedAccount>,
    phase: LoadPhase,
    request_id: u64,
    _observe_account: Subscription,
}

enum LoadPhase {
    Idle,
    Loading { _task: Task<()> },
    Ready,
    Failed(JoinedRoomsError),
}

impl LiveRooms {
    pub(super) fn observe(
        source: Rc<dyn RoomAccess>,
        connection: &Entity<WorkspaceConnection>,
        window: &mut Window,
        cx: &mut Context<WorkspaceScreen>,
    ) -> Self {
        let observe_account =
            cx.observe_in(connection, window, |screen, connection, window, cx| {
                let account = connection.read(cx).authenticated_account().cloned();
                screen.reconcile_live_account(account, window, cx);
            });
        Self {
            source,
            history: RoomHistory::default(),
            delivery: MessageDelivery::default(),
            account: None,
            phase: LoadPhase::Idle,
            request_id: 0,
            _observe_account: observe_account,
        }
    }
}

impl WorkspaceScreen {
    pub(super) fn active_account<'a>(&'a self, cx: &'a App) -> Option<&'a AuthenticatedAccount> {
        self.connection.as_ref()?.read(cx).authenticated_account()
    }

    pub(super) fn current_live_rooms(&self, cx: &App) -> Option<&LiveRooms> {
        let account = self.active_account(cx)?;
        self.live_rooms
            .as_ref()
            .filter(|live| live.account.as_ref() == Some(account))
    }

    pub(super) fn can_show_channels(&self, cx: &App) -> bool {
        // A frame can render before the account observer clears the old projection.
        self.live_rooms.is_none() || self.current_live_rooms(cx).is_some()
    }

    fn reconcile_live_account(
        &mut self,
        account: Option<AuthenticatedAccount>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(live) = &mut self.live_rooms else {
            return;
        };
        if live.account == account {
            return;
        }
        live.account = account;
        live.phase = LoadPhase::Idle;
        live.history.clear();
        live.delivery = MessageDelivery::default();
        self.workspace.replace_rooms(Vec::new());
        self.drafts = ConversationDrafts::default();
        self.composer
            .update(cx, |state, cx| state.set_value("", window, cx));
        self.sidebar_scroll = ScrollHandle::new();
        self.narrow_navigation.set_open(false, window, cx);
        self.load_live_rooms(cx);
        cx.notify();
    }

    fn load_live_rooms(&mut self, cx: &mut Context<Self>) {
        let Some(live) = &mut self.live_rooms else {
            return;
        };
        let Some(account) = live.account.clone() else {
            return;
        };
        let source = live.source.clone();
        live.request_id = live.request_id.wrapping_add(1);
        let request_id = live.request_id;
        let task = cx.spawn(async move |screen, cx| {
            let result = source.load_joined_rooms(account.clone()).await;
            let _ = screen.update(cx, |screen, cx| {
                // Account notifications and task completion can arrive in either order.
                if screen.active_account(cx) != Some(&account) {
                    return;
                }
                let Some(live) = screen
                    .live_rooms
                    .as_mut()
                    .filter(|live| live.request_id == request_id)
                else {
                    return;
                };
                live.phase = match result {
                    Ok(rooms) => {
                        screen.workspace.replace_rooms(rooms);
                        LoadPhase::Ready
                    }
                    Err(error) => LoadPhase::Failed(error),
                };
                cx.notify();
            });
        });
        live.phase = LoadPhase::Loading { _task: task };
    }

    pub(super) fn channel_empty_state(
        &self,
        has_channels: bool,
        cx: &Context<Self>,
    ) -> WorkspaceEmptyState {
        match self.current_live_rooms(cx).map(|live| &live.phase) {
            Some(LoadPhase::Loading { .. }) => WorkspaceEmptyState::LoadingChannels,
            Some(LoadPhase::Failed(error)) => WorkspaceEmptyState::ChannelsUnavailable {
                detail: match error {
                    JoinedRoomsError::SessionChanged => "The active Matrix session changed.",
                    JoinedRoomsError::Unavailable => {
                        "The homeserver could not provide your channels."
                    }
                },
                retry: Button::new("retry-joined-rooms")
                    .label("Retry")
                    .accessibility_label("Retry loading channels")
                    .on_click(cx.listener(|screen, _: &ClickEvent, _, cx| {
                        screen.load_live_rooms(cx);
                        cx.notify();
                    }))
                    .into_any_element(),
            },
            _ if has_channels => WorkspaceEmptyState::Unselected,
            _ => WorkspaceEmptyState::Workspace,
        }
    }
}
