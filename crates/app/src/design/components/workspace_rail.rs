use gpui_kit::{FontWeight, IntoElement, div, prelude::*, px, rgb};

use crate::design::tokens::{color, dimension, radius, space, typography};

pub fn workspace_rail(workspace_name: String, unread_count: u32) -> impl IntoElement {
    let workspace_initial = workspace_name.chars().next().unwrap_or('W').to_string();

    div()
        .id("workspace-rail")
        .w(px(dimension::WORKSPACE_RAIL))
        .h_full()
        .flex()
        .flex_col()
        .items_center()
        .bg(rgb(color::NAV_RAIL))
        .text_color(rgb(color::NAV_TEXT))
        .py(px(space::MD))
        .gap(px(space::SM))
        .child(
            div()
                .id("active-workspace")
                .relative()
                .size(px(42.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(radius::MD))
                .bg(rgb(color::SURFACE))
                .text_color(rgb(color::NAV_SIDEBAR))
                .font_weight(FontWeight::BOLD)
                .child(workspace_initial)
                .when(unread_count > 0, |rail| {
                    rail.child(
                        div()
                            .absolute()
                            .top(px(-3.))
                            .right(px(-3.))
                            .min_w(px(17.))
                            .h(px(17.))
                            .px(px(space::XS))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_full()
                            .bg(rgb(color::DANGER))
                            .text_size(px(typography::SECTION))
                            .child(unread_count.to_string()),
                    )
                }),
        )
        .child(rail_action("rail-home", "⌂", "Home", true))
        .child(rail_action("rail-activity", "◉", "Activity", false))
        .child(div().flex_1())
        .child(rail_action("rail-add", "+", "Add workspace", false))
}

fn rail_action(
    id: &'static str,
    symbol: &'static str,
    label: &'static str,
    active: bool,
) -> impl IntoElement {
    div()
        .id(id)
        .w(px(52.))
        .py(px(space::XS))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(2.))
        .rounded(px(radius::SM))
        .text_color(rgb(if active {
            color::NAV_TEXT
        } else {
            color::NAV_MUTED
        }))
        .when(active, |action| action.bg(rgb(color::NAV_HOVER)))
        .hover(|style| style.bg(rgb(color::NAV_HOVER)))
        .child(div().text_size(px(20.)).child(symbol))
        .child(div().text_size(px(9.)).child(label))
}
