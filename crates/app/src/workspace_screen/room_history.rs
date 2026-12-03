use gpui_kit::{
    AnyElement, ClickEvent, Context, IntoElement, Pixels, ScrollStrategy, Task,
    component::button::Button, div, prelude::*, px,
};
use matrix_workspace_core::{Message, RoomHistoryError, RoomHistoryPage};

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
    awaiting_history: HashMap<String, RoomHistoryPage>,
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
        self.awaiting_history.clear();
    }

    pub(super) fn clear_pending_encryption_warning(&mut self, room_id: &str) {
        if let Some(page) = self.awaiting_history.get_mut(room_id) {
            page.has_unavailable_encrypted_events = false;
        }
    }

    pub(super) fn record_sent(
        &mut self,
        room_id: &str,
        selected: bool,
        message: Message,
    ) -> Option<usize> {
        self.record_update(
            room_id,
            selected,
            RoomHistoryPage {
                messages: vec![message],
                has_unavailable_encrypted_events: false,
            },
        )
        .and_then(|len| len.checked_sub(1))
    }

    pub(super) fn record_update(
        &mut self,
        room_id: &str,
        selected: bool,
        incoming: RoomHistoryPage,
    ) -> Option<usize> {
        if selected && let HistoryPhase::Loaded(page) = &mut self.phase {
            return merge_timeline(page, incoming).then_some(page.messages.len());
        }
        merge_timeline(
            self.awaiting_history.entry(room_id.to_owned()).or_default(),
            incoming,
        );
        None
    }
}

fn merge_timeline(page: &mut RoomHistoryPage, incoming: RoomHistoryPage) -> bool {
    let before = page.messages.len();
    for message in incoming.messages {
        if !page
            .messages
            .iter()
            .any(|existing| existing.id == message.id)
        {
            page.messages.push(message);
        }
    }
    let warnings_changed =
        !page.has_unavailable_encrypted_events && incoming.has_unavailable_encrypted_events;
    page.has_unavailable_encrypted_events |= incoming.has_unavailable_encrypted_events;
    warnings_changed || page.messages.len() != before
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
                    Ok(mut page) => {
                        if let Some(pending) = live.history.awaiting_history.remove(&room_id) {
                            merge_timeline(&mut page, pending);
                        }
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
                    .children(page.has_unavailable_encrypted_events.then(|| {
                        status_banner(
                            WorkspaceStatus::EncryptedHistory,
                            palette,
                            self.history_recovery_action(cx),
                        )
                    }))
                    .child(self.render_timeline(&page.messages, narrow, width, palette, cx))
                    .into_any_element();
            }
            Some(HistoryPhase::Loaded(page)) if page.has_unavailable_encrypted_events => {
                WorkspaceEmptyState::EncryptedHistory {
                    action: self.history_recovery_action(cx),
                }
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
use std::collections::HashMap;
