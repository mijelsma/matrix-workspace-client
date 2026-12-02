use gpui_kit::{
    AnyElement, ClickEvent, Context, IntoElement, Pixels, ScrollStrategy, Task,
    component::button::Button, div, prelude::*, px,
};
use matrix_workspace_core::{RoomHistoryError, RoomHistoryPage};

use super::WorkspaceScreen;
use crate::{
    WorkspaceStatus,
    design::{
        components::{WorkspaceEmptyState, status_banner, workspace_empty_state},
        tokens::color::Palette,
    },
};

#[derive(Default)]
pub(super) struct RoomHistory {
    request_id: u64,
    phase: HistoryPhase,
}

#[derive(Default)]
enum HistoryPhase {
    #[default]
    Idle,
    Loading {
        _task: Task<()>,
    },
    Loaded(RoomHistoryPage),
    Failed(RoomHistoryError),
}

impl RoomHistory {
    pub(super) fn clear(&mut self) {
        self.phase = HistoryPhase::Idle;
    }
}

impl WorkspaceScreen {
    pub(super) fn load_room_history(&mut self, cx: &mut Context<Self>) {
        let Some(account) = self.active_account(cx).cloned() else {
            return;
        };
        let Some(live) = &mut self.live_rooms else {
            return;
        };
        let Some(room_id) = self.workspace.selected_room().map(|room| room.id.clone()) else {
            return;
        };
        self.timeline_scroll = gpui_kit::base::VirtualListScrollHandle::new();
        live.history.request_id = live.history.request_id.wrapping_add(1);
        let request_id = live.history.request_id;
        let source = live.source.clone();
        let task = cx.spawn(async move |screen, cx| {
            let result = source
                .load_recent_messages(account.clone(), room_id.clone())
                .await;
            let _ = screen.update(cx, |screen, cx| {
                if screen.active_account(cx) != Some(&account)
                    || screen.workspace.selected_room().map(|room| &room.id) != Some(&room_id)
                {
                    return;
                }
                let Some(live) = screen
                    .live_rooms
                    .as_mut()
                    .filter(|live| live.history.request_id == request_id)
                else {
                    return;
                };
                live.history.phase = match result {
                    Ok(page) => {
                        if let Some(last) = page.messages.len().checked_sub(1) {
                            screen
                                .timeline_scroll
                                .scroll_to_item(last, ScrollStrategy::Top);
                        }
                        HistoryPhase::Loaded(page)
                    }
                    Err(error) => HistoryPhase::Failed(error),
                };
                cx.notify();
            });
        });
        live.history.phase = HistoryPhase::Loading { _task: task };
    }

    pub(super) fn render_room_history(
        &self,
        narrow: bool,
        width: Pixels,
        palette: Palette,
        cx: &Context<Self>,
    ) -> AnyElement {
        let state = match self.current_live_rooms(cx).map(|live| &live.history.phase) {
            Some(HistoryPhase::Loaded(page)) if !page.messages.is_empty() => {
                return div()
                    .min_h(px(0.))
                    .flex_1()
                    .flex()
                    .flex_col()
                    .children(
                        page.has_unavailable_encrypted_events
                            .then(|| status_banner(WorkspaceStatus::EncryptedHistory, palette)),
                    )
                    .child(self.render_timeline(&page.messages, narrow, width, palette, cx))
                    .into_any_element();
            }
            Some(HistoryPhase::Loaded(page)) if page.has_unavailable_encrypted_events => {
                WorkspaceEmptyState::EncryptedHistory
            }
            Some(HistoryPhase::Loaded(_)) => WorkspaceEmptyState::RecentHistoryEmpty,
            Some(HistoryPhase::Failed(error)) => WorkspaceEmptyState::HistoryFailed {
                detail: match error {
                    RoomHistoryError::RoomUnavailable => {
                        "The channel is unavailable in this session."
                    }
                    RoomHistoryError::RequestFailed => {
                        "The homeserver could not provide your messages."
                    }
                },
                retry: Button::new("retry-room-history")
                    .label("Retry")
                    .accessibility_label("Retry loading messages")
                    .on_click(cx.listener(|screen, _: &ClickEvent, _, cx| {
                        screen.load_room_history(cx);
                        cx.notify();
                    }))
                    .into_any_element(),
            },
            _ => WorkspaceEmptyState::HistoryLoading,
        };
        workspace_empty_state(state, palette).into_any_element()
    }
}
