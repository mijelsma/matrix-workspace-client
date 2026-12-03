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
use matrix_workspace_core::{AttachmentInfo, AuthenticatedAccount, Message};

use super::WorkspaceScreen;
use crate::design::{components::MESSAGE_ROW_HOVER_GROUP, tokens::dimension};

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

    pub(super) fn current_attachment<'a>(
        &self,
        screen: &'a WorkspaceScreen,
        cx: &'a App,
    ) -> Option<&'a AttachmentInfo> {
        if !self.is_current(screen, cx) {
            return None;
        }
        screen
            .current_live_rooms(cx)?
            .history
            .message(&self.message_id)?
            .attachment()
    }
}

#[derive(Clone, Copy)]
enum MessageAction {
    Edit,
    Delete,
    Reply,
    React,
}

impl WorkspaceScreen {
    pub(super) fn message_action_target(
        &self,
        message: &Message,
        cx: &App,
    ) -> Option<MessageActionTarget> {
        if message.is_redacted() {
            return None;
        }
        Some(MessageActionTarget {
            account: self.active_account(cx)?.clone(),
            room_id: self.workspace.selected_room()?.id.clone(),
            message_id: message.id.clone(),
        })
    }

    pub(super) fn owned_message<'a>(
        &'a self,
        id: &str,
        cx: &'a App,
    ) -> Option<(MessageActionTarget, &'a Message)> {
        let message = self.current_live_rooms(cx)?.history.message(id)?;
        let target = self.message_action_target(message, cx)?;
        (message.sender == target.account.user_id()).then_some((target, message))
    }

    pub(super) fn message_actions(
        &self,
        message: &Message,
        narrow: bool,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let target = self.message_action_target(message, cx)?;
        let owned = target.account.user_id() == message.sender;
        let editable = owned && message.attachment().is_none();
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
            button
                .compact()
                .opacity(0.65)
                .group_hover(MESSAGE_ROW_HOVER_GROUP, |style| style.opacity(1.))
        };
        Some(
            button
                .dropdown_menu_with_anchor(Anchor::TopRight, move |mut menu, _, _| {
                    for (label, action) in [
                        ("Edit message", MessageAction::Edit),
                        ("Delete message", MessageAction::Delete),
                        ("Reply to message", MessageAction::Reply),
                        ("React with emoji", MessageAction::React),
                    ] {
                        if matches!(action, MessageAction::Edit) && !editable
                            || matches!(action, MessageAction::Delete) && !owned
                        {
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
                                        match action {
                                            MessageAction::Edit => screen.open_message_edit(
                                                target.message_id,
                                                window,
                                                cx,
                                            ),
                                            MessageAction::Delete => screen.open_message_deletion(
                                                target.message_id,
                                                window,
                                                cx,
                                            ),
                                            MessageAction::Reply => screen.start_message_reply(
                                                target.message_id,
                                                window,
                                                cx,
                                            ),
                                            MessageAction::React => {
                                                screen.open_reaction_picker(target, window, cx)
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
