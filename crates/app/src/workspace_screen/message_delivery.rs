use std::{collections::HashMap, rc::Rc};

use gpui_kit::{Context, ScrollStrategy, Task, Window};
use matrix_workspace_core::{AuthenticatedAccount, Message, OutgoingText, SendTextError};

use super::WorkspaceScreen;
use crate::design::components::{ComposerDelivery, ComposerSubmission};

#[derive(Default)]
pub(super) struct MessageDelivery {
    pending: Option<PendingSend>,
    failed: HashMap<String, (OutgoingText, SendTextError)>,
}

struct PendingSend {
    request: OutgoingText,
    _task: Task<()>,
}

impl MessageDelivery {
    pub(super) fn interrupt(&mut self) {
        if let Some(pending) = self.pending.take() {
            // The server might have accepted a send whose reply was cancelled.
            // A retry must reuse the original Matrix transaction ID.
            self.failed.insert(
                pending.request.room_id().to_owned(),
                (pending.request, SendTextError::RequestFailed),
            );
        }
    }
}

impl WorkspaceScreen {
    pub(super) fn composer_submission(
        &self,
        room_id: &str,
        cx: &Context<Self>,
    ) -> Option<ComposerSubmission> {
        let delivery = &self.current_live_rooms(cx)?.delivery;
        let state = match &delivery.pending {
            Some(pending) if pending.request.room_id() == room_id => ComposerDelivery::Sending,
            _ => delivery
                .failed
                .get(room_id)
                .map_or(ComposerDelivery::Idle, |(_, error)| {
                    ComposerDelivery::Failed(*error)
                }),
        };
        let can_send =
            delivery.pending.is_none() && !self.composer.read(cx).value().trim().is_empty();
        let screen = cx.entity();
        Some(ComposerSubmission {
            state,
            can_send,
            submit: Rc::new(move |window, cx| {
                screen.update(cx, |screen, cx| screen.send_composer(window, cx))
            }),
        })
    }

    pub(super) fn send_composer(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.current_live_rooms(cx).is_none() {
            return;
        }
        let Some(account) = self.active_account(cx).cloned() else {
            return;
        };
        let Some(room_id) = self.workspace.selected_room().map(|room| room.id.clone()) else {
            return;
        };
        let Some(live) = &mut self.live_rooms else {
            return;
        };
        if live.delivery.pending.is_some() {
            return;
        }
        let body = self.composer.read(cx).value().to_string();
        let request = live
            .delivery
            .failed
            .get(&room_id)
            .filter(|(request, _)| request.body() == body)
            .map(|(request, _)| request.clone())
            .or_else(|| OutgoingText::new(room_id.clone(), body));
        let Some(request) = request else { return };
        live.delivery.failed.remove(&room_id);
        let source = live.source.clone();
        let pending_request = request.clone();
        let task = cx.spawn_in(window, async move |screen, cx| {
            let result = source.send_text(account.clone(), request.clone()).await;
            let _ = screen.update_in(cx, |screen, window, cx| {
                screen.finish_send(account, request, result, window, cx);
            });
        });
        live.delivery.pending = Some(PendingSend {
            request: pending_request,
            _task: task,
        });
        cx.notify();
    }

    fn finish_send(
        &mut self,
        account: AuthenticatedAccount,
        request: OutgoingText,
        result: Result<Message, SendTextError>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.active_account(cx) != Some(&account) {
            return;
        }
        let selected = self
            .workspace
            .selected_room()
            .is_some_and(|room| room.id == request.room_id());
        let Some(live) = &mut self.live_rooms else {
            return;
        };
        if live
            .delivery
            .pending
            .as_ref()
            .is_none_or(|pending| pending.request.transaction_id() != request.transaction_id())
        {
            return;
        }
        live.delivery.pending = None;
        match result {
            Ok(message) => {
                if let Some(last) = live
                    .history
                    .record_sent(request.room_id(), selected, message)
                {
                    self.timeline_scroll
                        .scroll_to_item(last, ScrollStrategy::Top);
                }
                if !selected {
                    self.drafts.clear_sent(request.room_id(), request.body());
                } else if self.composer.read(cx).value().as_str() == request.body() {
                    self.composer
                        .update(cx, |state, cx| state.set_value("", window, cx));
                }
            }
            Err(error) => {
                live.delivery
                    .failed
                    .insert(request.room_id().to_owned(), (request, error));
            }
        }
        cx.notify();
    }
}
