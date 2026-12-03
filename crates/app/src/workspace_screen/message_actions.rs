use gpui_kit::{
    Anchor, AnyElement, App, Context, IntoElement, SharedString,
    assets::IconName,
    component::{
        button::{Button, ButtonVariants as _},
        menu::{DropdownMenu as _, PopupMenuItem},
    },
    prelude::*,
    px,
};
use matrix_workspace_core::{AuthenticatedAccount, Message};

use super::WorkspaceScreen;
use crate::design::tokens::dimension;

#[derive(Clone)]
pub(super) struct MessageActionTarget {
    pub(super) account: AuthenticatedAccount,
    pub(super) room_id: String,
    pub(super) message_id: String,
}

impl MessageActionTarget {
    pub(super) fn is_current(&self, screen: &WorkspaceScreen, cx: &App) -> bool {
        screen.active_account(cx) == Some(&self.account)
            && screen
                .workspace
                .selected_room()
                .is_some_and(|room| room.id == self.room_id)
    }
}

#[derive(Clone, Copy)]
enum MessageAction {
    Edit,
    Delete,
    Reply,
}

impl WorkspaceScreen {
    pub(super) fn owned_message<'a>(
        &'a self,
        id: &str,
        cx: &'a App,
    ) -> Option<(MessageActionTarget, &'a Message)> {
        let account = self.active_account(cx)?;
        let room = self.workspace.selected_room()?;
        let message = self.current_live_rooms(cx)?.history.message(id)?;
        if message.is_redacted() || message.sender != account.user_id() {
            return None;
        }
        Some((
            MessageActionTarget {
                account: account.clone(),
                room_id: room.id.clone(),
                message_id: message.id.clone(),
            },
            message,
        ))
    }

    pub(super) fn message_actions(
        &self,
        message: &Message,
        narrow: bool,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let account = self.active_account(cx)?;
        if message.is_redacted() {
            return None;
        }
        let owned = account.user_id() == message.sender;
        let target = MessageActionTarget {
            account: account.clone(),
            room_id: self.workspace.selected_room()?.id.clone(),
            message_id: message.id.clone(),
        };
        let screen = cx.weak_entity();
        let label = "Message actions";
        let button = Button::new(SharedString::from(format!(
            "message-actions-{}",
            target.message_id
        )))
        .ghost()
        .icon(IconName::Ellipsis)
        .accessibility_label(label);
        let button = if narrow {
            button.size(px(dimension::MESSAGE_ACTION))
        } else {
            button.compact()
        };
        Some(
            button
                .dropdown_menu_with_anchor(Anchor::TopRight, move |mut menu, _, _| {
                    for (label, action) in [
                        ("Edit message", MessageAction::Edit),
                        ("Delete message", MessageAction::Delete),
                        ("Reply to message", MessageAction::Reply),
                    ] {
                        if !owned && !matches!(action, MessageAction::Reply) {
                            continue;
                        }
                        let target = target.clone();
                        let screen = screen.clone();
                        menu =
                            menu.item(PopupMenuItem::new(label).on_click(move |_, window, cx| {
                                let target = target.clone();
                                let screen = screen.clone();
                                // Finish dismissing the menu before the dialog takes focus.
                                window.defer(cx, move |window, cx| {
                                    let _ = screen.update(cx, |screen, cx| {
                                        if !target.is_current(screen, cx) {
                                            return;
                                        }
                                        let id = target.message_id;
                                        match action {
                                            MessageAction::Edit => {
                                                screen.open_message_edit(id, window, cx)
                                            }
                                            MessageAction::Delete => {
                                                screen.open_message_deletion(id, window, cx)
                                            }
                                            MessageAction::Reply => {
                                                screen.start_message_reply(id, window, cx)
                                            }
                                        }
                                    });
                                });
                            }));
                    }
                    menu.accessibility_label(label)
                })
                .into_any_element(),
        )
    }
}
