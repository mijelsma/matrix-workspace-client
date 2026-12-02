use gpui_kit::{Context, Subscription, Window, component::Theme};

/// Keeps GPUI Kit's single theme owner aligned with the window appearance.
///
/// Retaining the returned subscription ties observation cleanup to the view.
pub(crate) fn follow_system_theme<T: 'static>(
    window: &mut Window,
    cx: &mut Context<T>,
) -> Subscription {
    Theme::sync_system_appearance(Some(window), cx);
    cx.observe_window_appearance(window, |_, window, cx| {
        Theme::sync_system_appearance(Some(window), cx);
    })
}
