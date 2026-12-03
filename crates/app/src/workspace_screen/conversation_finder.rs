use gpui_kit::{
    AnyElement, App, Context, Entity, Focusable, IntoElement, KeyDownEvent, Render, Role,
    Subscription, Task, TestSupportExt as _, WeakEntity, Window,
    assets::IconName,
    component::{
        ActiveTheme as _, IndexPath, WindowExt as _,
        button::{Button, ButtonCustomVariant, ButtonVariants as _},
        list::{List, ListDelegate, ListEvent, ListItem, ListState},
    },
    div,
    prelude::*,
    px,
};
use matrix_workspace_core::{AuthenticatedAccount, Room, RoomKind};

use super::WorkspaceScreen;
use crate::{
    design::tokens::{dimension, space, typography},
    presentation::conversation_label,
};

struct ConversationFinder {
    screen: WeakEntity<WorkspaceScreen>,
    account: Option<AuthenticatedAccount>,
    results: Entity<ListState<ConversationResults>>,
    scope: Option<Subscription>,
    _events: Subscription,
}

struct ConversationChoice {
    id: String,
    name: String,
    normalized_name: String,
    kind: RoomKind,
}

struct ConversationResults {
    choices: Vec<ConversationChoice>,
    matching: Vec<usize>,
}

impl WorkspaceScreen {
    pub(super) fn conversation_finder_trigger(
        &self,
        sidebar_style: Option<ButtonCustomVariant>,
        cx: &Context<Self>,
    ) -> AnyElement {
        Button::new(if sidebar_style.is_some() {
            "workspace-conversation-search"
        } else {
            "header-conversation-search"
        })
        .compact()
        .accessibility_label("Find a conversation")
        .track_focus(&self.conversation_finder_focus)
        .map(|button| match sidebar_style {
            Some(style) => button
                .custom(style)
                .h(px(dimension::HEADER_ACTION))
                .w_full()
                .child(
                    div()
                        .w_full()
                        .flex()
                        .items_center()
                        .gap(px(space::SM))
                        .text_size(px(typography::META))
                        .child(gpui_kit::component::Icon::new(IconName::Search))
                        .child("Find a conversation"),
                ),
            None => button.icon(IconName::Search),
        })
        .on_click(cx.listener(|screen, _, window, cx| {
            screen.conversation_finder_focus.focus(window, cx);
            screen.open_conversation_finder(window, cx);
        }))
        .into_any_element()
    }

    pub(super) fn open_finder_from_key(
        &mut self,
        event: &KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let modifiers = event.keystroke.modifiers;
        if event.keystroke.key == "k"
            && modifiers.number_of_modifiers() == 1
            && modifiers.secondary(cx)
            && self.open_conversation_finder(window, cx)
        {
            window.prevent_default();
            cx.stop_propagation();
        }
    }

    fn open_conversation_finder(&self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if !self.can_show_conversations(cx)
            || self.workspace.rooms().is_empty()
            || window.has_active_dialog(cx)
        {
            return false;
        }
        let screen = cx.entity();
        let account = self.active_account(cx).cloned();
        let results = ConversationResults::new(self.workspace.rooms());
        let finder = cx.new(|cx| ConversationFinder::new(&screen, account, results, window, cx));
        let focus = finder.read(cx).results.read(cx).focus_handle(cx);
        window.open_dialog(cx, move |dialog, window, _| {
            let closing = finder.clone();
            dialog
                .title("Find a conversation")
                .max_w(window.viewport_size().width - px(space::XL))
                .on_ok(|_, _, _| false)
                .on_close(move |_, _, cx| closing.update(cx, |finder, _| finder.scope = None))
                .child(finder.clone())
        });
        window.defer(cx, move |window, cx| focus.focus(window, cx));
        true
    }
}

impl ConversationFinder {
    fn new(
        screen: &Entity<WorkspaceScreen>,
        account: Option<AuthenticatedAccount>,
        results: ConversationResults,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let list = cx.new(|cx| {
            let mut list = ListState::new(results, window, cx).searchable(true);
            list.set_selected_index(Some(IndexPath::default()), window, cx);
            list
        });
        let events = cx.subscribe_in(
            &list,
            window,
            |finder, list, event, window, cx| match event {
                ListEvent::Confirm(index) => {
                    if let Some(choice) = list.read(cx).delegate().choice(index.row) {
                        finder.choose(choice.id.clone(), window, cx);
                    }
                }
                ListEvent::Cancel => finder.close(window, cx),
                ListEvent::Select(_) => {}
            },
        );
        let scope = cx.observe_in(screen, window, |finder, screen, window, cx| {
            let view = screen.read(cx);
            if finder.scope.is_some()
                && (!view.can_show_conversations(cx)
                    || view.active_account(cx) != finder.account.as_ref())
            {
                finder.close(window, cx);
            }
        });
        Self {
            screen: screen.downgrade(),
            account,
            results: list,
            scope: Some(scope),
            _events: events,
        }
    }

    fn choose(&mut self, id: String, window: &mut Window, cx: &mut Context<Self>) {
        self.close(window, cx);
        let _ = self.screen.update(cx, |screen, cx| {
            if !screen.can_show_conversations(cx)
                || screen.active_account(cx) != self.account.as_ref()
            {
                return;
            }
            let Some(room) = screen.workspace.rooms().iter().find(|room| room.id == id) else {
                return;
            };
            if let Some(live) = &mut screen.live_rooms {
                live.spaces.reveal_room(room);
            }
            screen.select_room(id, window, cx);
            screen.focus_composer(window, cx);
        });
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.scope.take().is_some() {
            window.close_dialog(cx);
        }
    }
}

impl Render for ConversationFinder {
    fn render(&mut self, window: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .id("workspace-conversation-finder")
            .test_support()
            .child(
                List::new(&self.results)
                    .search_placeholder("Search channels, DMs and groups")
                    .max_h(window.viewport_size().height * 0.48),
            )
    }
}

impl ConversationResults {
    fn new(rooms: &[Room]) -> Self {
        let choices: Vec<_> = rooms
            .iter()
            .map(|room| ConversationChoice {
                id: room.id.clone(),
                name: conversation_label(room),
                normalized_name: room.name.to_lowercase(),
                kind: room.kind,
            })
            .collect();
        let matching = (0..choices.len()).collect();
        Self { choices, matching }
    }

    fn choice(&self, row: usize) -> Option<&ConversationChoice> {
        self.choices.get(*self.matching.get(row)?)
    }

    fn filter(&mut self, query: &str) {
        let normalized = query.trim().trim_start_matches('#').trim().to_lowercase();
        let words: Vec<_> = normalized.split_whitespace().collect();
        self.matching = self
            .choices
            .iter()
            .enumerate()
            .filter(|(_, choice)| {
                words
                    .iter()
                    .all(|word| choice.normalized_name.contains(word))
            })
            .map(|(index, _)| index)
            .collect();
        self.matching.sort_by_key(|index| {
            !self.choices[*index]
                .normalized_name
                .starts_with(&normalized)
        });
    }
}

impl ListDelegate for ConversationResults {
    type Item = ListItem;

    fn perform_search(
        &mut self,
        query: &str,
        window: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Task<()> {
        self.filter(query);
        let results = cx.weak_entity();
        window.defer(cx, move |window, cx| {
            let _ = results.update(cx, |list, cx| {
                // The list seeds keyboard selection from its previous layout. Apply
                // the fresh results after that step, including the first match after
                // a search with no results.
                let first = (!list.delegate().matching.is_empty()).then_some(IndexPath::default());
                list.set_selected_index(first, window, cx);
                cx.notify();
            });
        });
        cx.notify();
        Task::ready(())
    }

    fn items_count(&self, _: usize, _: &App) -> usize {
        self.matching.len()
    }

    fn set_selected_index(
        &mut self,
        _: Option<IndexPath>,
        _: &mut Window,
        _: &mut Context<ListState<Self>>,
    ) {
    }

    fn render_item(
        &mut self,
        index: IndexPath,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> Option<ListItem> {
        let choice = self.choice(index.row)?;
        let kind = match choice.kind {
            RoomKind::Channel => "Channel",
            RoomKind::Direct => "DM",
            RoomKind::Group => "Group",
        };
        Some(
            ListItem::new(("conversation-finder-result", index.row))
                .h(px(dimension::CONVERSATION_ROW_NARROW))
                .accessibility_label(format!("Open {}, {kind}", choice.name))
                .child(
                    div()
                        .w_full()
                        .flex()
                        .items_center()
                        .justify_between()
                        .gap(px(space::SM))
                        .child(div().min_w(px(0.)).truncate().child(choice.name.clone()))
                        .child(
                            div()
                                .flex_shrink_0()
                                .text_size(px(typography::META))
                                .text_color(cx.theme().muted_foreground)
                                .child(kind),
                        ),
                ),
        )
    }

    fn render_empty(
        &mut self,
        _: &mut Window,
        cx: &mut Context<ListState<Self>>,
    ) -> impl IntoElement {
        let label = "No matching conversations";
        div()
            .id("conversation-finder-empty")
            .test_support()
            .role(Role::Status)
            .aria_label(label)
            .p(px(space::LG))
            .text_color(cx.theme().muted_foreground)
            .child(label)
    }
}
