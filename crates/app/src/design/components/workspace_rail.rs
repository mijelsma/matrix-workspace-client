use gpui_kit::{
    FontWeight, IntoElement, assets::IconName, component::Icon, div, prelude::*, px, rgb,
};

use crate::design::tokens::{color::Palette, dimension, radius, space, typography};

pub fn workspace_rail(
    workspace_name: String,
    unread_count: u32,
    palette: Palette,
) -> impl IntoElement {
    let workspace_initial = workspace_name.chars().next().unwrap_or('W').to_string();

    div()
        .id("workspace-rail")
        .w(px(dimension::WORKSPACE_RAIL))
        .h_full()
        .flex()
        .flex_col()
        .items_center()
        .bg(rgb(palette.nav_rail))
        .text_color(rgb(palette.nav_text))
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
                .bg(rgb(palette.nav_text))
                .text_color(rgb(palette.nav_sidebar))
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
                            .bg(rgb(palette.danger_soft))
                            .text_color(rgb(palette.danger))
                            .text_size(px(typography::SECTION))
                            .child(unread_count.to_string()),
                    )
                }),
        )
        .child(rail_action(
            "rail-home",
            IconName::House,
            "Home",
            true,
            palette,
        ))
        .child(rail_action(
            "rail-activity",
            IconName::CircleDot,
            "Activity",
            false,
            palette,
        ))
        .child(div().flex_1())
        .child(rail_action(
            "rail-add",
            IconName::Plus,
            "Add workspace",
            false,
            palette,
        ))
}

fn rail_action(
    id: &'static str,
    icon: IconName,
    label: &'static str,
    active: bool,
    palette: Palette,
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
            palette.nav_text
        } else {
            palette.nav_muted
        }))
        .when(active, |action| action.bg(rgb(palette.nav_hover)))
        .hover(|style| style.bg(rgb(palette.nav_hover)))
        .child(Icon::new(icon).size(px(dimension::RAIL_ICON)))
        .child(div().text_size(px(9.)).child(label))
}
