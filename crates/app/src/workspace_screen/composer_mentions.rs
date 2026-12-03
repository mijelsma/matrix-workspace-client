use std::rc::Rc;

use gpui_kit::{
    Anchor, AnyElement, Context, Entity, Focusable, IntoElement, Render, Role, SharedString,
    Subscription, Task, TestSupportExt as _, WeakEntity, Window,
    component::{
        ActiveTheme as _,
        button::{Button, ButtonVariants as _},
        input::{InlineToken, Input, InputContent, InputEvent, InputState},
        popover::Popover,
    },
    div,
    prelude::*,
    px,
};
use matrix_workspace_core::{AuthenticatedAccount, RoomAccess, RoomParticipant, UserMention};

use super::{WorkspaceScreen, live_rooms::LiveRooms};
use crate::design::tokens::{dimension, space, typography};

enum Participants {
    Loading { _task: Task<()> },
    Ready(Vec<RoomParticipant>),
    Failed,
}

pub(super) struct ComposerMentionPicker {
    source: Rc<dyn RoomAccess>,
    account: AuthenticatedAccount,
    room_id: String,
    screen: WeakEntity<WorkspaceScreen>,
    query: Entity<InputState>,
    _query_changes: Subscription,
    participants: Participants,
}

impl ComposerMentionPicker {
    fn new(
        source: Rc<dyn RoomAccess>,
        account: AuthenticatedAccount,
        room_id: String,
        screen: WeakEntity<WorkspaceScreen>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let query = cx.new(|cx| InputState::new(window, cx).placeholder("Find someone"));
        let query_changes = cx.subscribe_in(&query, window, |_, _, event, _, cx| {
            if matches!(event, InputEvent::Change) {
                cx.notify();
            }
        });
        let mut picker = Self {
            source,
            account,
            room_id,
            screen,
            query,
            _query_changes: query_changes,
            participants: Participants::Failed,
        };
        picker.load(window, cx);
        picker
    }

    fn load(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let load = self
            .source
            .load_room_participants(self.account.clone(), self.room_id.clone());
        let task = cx.spawn_in(window, async move |picker, cx| {
            let result = load.await;
            let _ = picker.update_in(cx, |picker, _, cx| {
                picker.participants = result.map_or(Participants::Failed, Participants::Ready);
                cx.notify();
            });
        });
        self.participants = Participants::Loading { _task: task };
        cx.notify();
    }

    fn choose(&self, participant: &RoomParticipant, window: &mut Window, cx: &mut Context<Self>) {
        let _ = self.screen.update(cx, |screen, cx| {
            if screen.active_account(cx) != Some(&self.account)
                || screen
                    .workspace
                    .selected_room()
                    .is_none_or(|room| room.id != self.room_id)
            {
                return;
            }
            screen.set_mention_picker(None, cx);
            screen.focus_composer(window, cx);
            let source = UserMention::markdown(participant);
            let Some(mention) = UserMention::in_markdown(&source).pop() else {
                return;
            };
            let token = InlineToken::new(mention.user_id, source).with_label(mention.label);
            screen.composer.update(cx, |composer, cx| {
                let _ = composer.replace_with_token(token, window, cx);
            });
        });
    }
}

impl Render for ComposerMentionPicker {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let width = px(dimension::MENTION_PICKER_WIDTH)
            .min(window.viewport_size().width - px(2. * space::XL));
        let muted = cx.theme().muted_foreground;
        let status = |text| {
            div()
                .text_size(px(typography::META))
                .text_color(muted)
                .child(text)
        };
        let results = match &self.participants {
            Participants::Loading { .. } => status("Loading room members…").into_any_element(),
            Participants::Failed => div()
                .flex()
                .flex_col()
                .gap(px(space::SM))
                .child(status("Couldn’t load room members."))
                .child(
                    Button::new("retry-mention-members")
                        .compact()
                        .label("Retry")
                        .on_click(cx.listener(|picker, _, window, cx| picker.load(window, cx))),
                )
                .into_any_element(),
            Participants::Ready(members) => {
                let query = self.query.read(cx).value().trim().to_lowercase();
                let peers: Vec<_> = members
                    .iter()
                    .filter(|member| {
                        member.label().to_lowercase().contains(&query)
                            || member.user_id().to_lowercase().contains(&query)
                    })
                    .take(24)
                    .collect();
                if peers.is_empty() {
                    status(if members.is_empty() {
                        "No other joined members."
                    } else {
                        "No matching room members."
                    })
                    .into_any_element()
                } else {
                    div()
                        .id("mention-picker-results")
                        .flex()
                        .flex_col()
                        .w_full()
                        .max_h(px(dimension::MENTION_PICKER_LIST_HEIGHT))
                        .overflow_y_scroll()
                        .children(peers.into_iter().map(|member| {
                            let member = member.clone();
                            Button::new(SharedString::from(format!(
                                "mention-person-{}",
                                member.user_id()
                            )))
                            .ghost()
                            .w_full()
                            .h(px(dimension::MENTION_PICKER_ROW_HEIGHT))
                            .accessibility_label(format!(
                                "Mention {}, {}",
                                member.label(),
                                member.user_id()
                            ))
                            .child(
                                div()
                                    .w_full()
                                    .flex()
                                    .flex_col()
                                    .min_w_0()
                                    .child(div().truncate().child(member.label().to_owned()))
                                    .child(
                                        div()
                                            .truncate()
                                            .text_size(px(typography::SECTION))
                                            .text_color(muted)
                                            .child(member.user_id().to_owned()),
                                    ),
                            )
                            .on_click(cx.listener(
                                move |picker, _, window, cx| picker.choose(&member, window, cx),
                            ))
                        }))
                        .into_any_element()
                }
            }
        };
        div()
            .id("composer-mention-picker")
            .test_support()
            .role(Role::Group)
            .aria_label("Mention someone in this room")
            .w(width)
            .flex()
            .flex_col()
            .gap(px(space::SM))
            .child(
                Input::new(&self.query)
                    .aria_label("Find room members")
                    .cleanable(true),
            )
            .child(results)
    }
}

impl WorkspaceScreen {
    pub(super) fn composer_mention_trigger(
        &self,
        account: &AuthenticatedAccount,
        room_id: &str,
        live: &LiveRooms,
        cx: &Context<Self>,
    ) -> AnyElement {
        let account = account.clone();
        let room_id = room_id.to_owned();
        let screen = cx.weak_entity();
        let source = live.source.clone();
        Popover::new("composer-mentions")
            .anchor(Anchor::BottomLeft)
            .open(live.mention_picker.is_some())
            .on_open_change(move |open, window, cx| {
                let _ = screen.update(cx, |workspace, cx| {
                    if !open {
                        workspace.set_mention_picker(None, cx);
                        return;
                    }
                    if workspace.active_account(cx) != Some(&account)
                        || workspace
                            .workspace
                            .selected_room()
                            .is_none_or(|room| room.id != room_id)
                    {
                        return;
                    }
                    let picker = cx.new(|cx| {
                        ComposerMentionPicker::new(
                            source.clone(),
                            account.clone(),
                            room_id.clone(),
                            screen.clone(),
                            window,
                            cx,
                        )
                    });
                    let pending = picker.downgrade();
                    workspace.set_mention_picker(Some(picker), cx);
                    window.defer(cx, move |window, cx| {
                        if let Some(picker) = pending.upgrade() {
                            picker
                                .read(cx)
                                .query
                                .read(cx)
                                .focus_handle(cx)
                                .focus(window, cx);
                        }
                    });
                });
            })
            .trigger(
                Button::new("composer-mention")
                    .ghost()
                    .compact()
                    .label("@")
                    .accessibility_label("Mention someone")
                    .tooltip("Mention someone"),
            )
            .children(live.mention_picker.clone())
            .into_any_element()
    }

    fn set_mention_picker(
        &mut self,
        mention_picker: Option<Entity<ComposerMentionPicker>>,
        cx: &mut Context<Self>,
    ) {
        if let Some(live) = &mut self.live_rooms {
            live.mention_picker = mention_picker;
        }
        cx.notify();
    }
}

pub(super) fn mention_input_content(text: String) -> InputContent {
    let mentions = UserMention::in_markdown(&text);
    let mut content = InputContent::new(text);
    for mention in mentions {
        let token = InlineToken::new(mention.user_id, &content.text()[mention.range.clone()])
            .with_label(mention.label);
        if let Ok(annotated) = content.clone().with_token(mention.range, token) {
            content = annotated;
        }
    }
    content
}
