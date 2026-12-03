use gpui_kit::{FontWeight, IntoElement, TestSupportExt as _, div, prelude::*, px, rgb};

use crate::design::tokens::{color::Palette, dimension, space, typography};

pub(crate) fn timeline_date(label: String, narrow: bool, palette: Palette) -> impl IntoElement {
    let rule = || div().flex_1().h(px(1.)).bg(rgb(palette.border));
    div()
        .id("timeline-date")
        .test_support()
        .aria_label(label.clone())
        .h(px(dimension::TIMELINE_DATE_DIVIDER))
        .flex_shrink_0()
        .flex()
        .items_center()
        .gap(px(space::MD))
        .px(px(if narrow { space::LG } else { space::XXL }))
        .text_size(px(typography::SECTION))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(rgb(palette.text_muted))
        .child(rule())
        .child(label)
        .child(rule())
}
