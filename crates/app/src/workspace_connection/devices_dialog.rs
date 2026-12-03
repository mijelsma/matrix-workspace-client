use std::rc::Rc;

use gpui_kit::{
    AnyElement, Context, Entity, FocusHandle, FontWeight, IntoElement, KeyDownEvent, Pixels,
    Render, Role, ScrollHandle, Subscription, Task, TestSupportExt as _, Window,
    component::{
        ActiveTheme as _, Disableable as _, WindowExt as _,
        button::{Button, ButtonVariants as _},
        scroll::ScrollableElement as _,
    },
    div,
    prelude::*,
    px, rgb,
};
use matrix_workspace_core::{
    AccountDevice, AccountDevices, AuthenticatedAccount, DeviceListError, DeviceVerification,
};

use super::WorkspaceConnection;
use crate::design::tokens::{color, space, typography};

enum DeviceList {
    Loading,
    Loaded(Vec<AccountDevice>),
    Failed(DeviceListError),
}

struct DevicesDialog {
    account: AuthenticatedAccount,
    service: Rc<dyn AccountDevices>,
    state: DeviceList,
    request: Option<Task<()>>,
    account_updates: Option<Subscription>,
    list_focus: FocusHandle,
    done_focus: FocusHandle,
    scroll: ScrollHandle,
}

impl WorkspaceConnection {
    pub(super) fn open_devices(&self, window: &mut Window, cx: &mut Context<Self>) {
        let (Some(account), Some(service)) =
            (self.managed_account().cloned(), self.devices.clone())
        else {
            return;
        };
        let connection = cx.entity();
        let form = cx.new(|cx| DevicesDialog::new(account, service, &connection, window, cx));
        form.update(cx, |form, cx| form.load(window, cx));
        window.open_dialog(cx, move |dialog, window, _| {
            let closing = form.clone();
            dialog
                .title("Devices")
                .max_w(window.viewport_size().width - px(space::XL))
                .on_ok(|_, _, _| false)
                .on_close(move |_, _, cx| closing.update(cx, |form, _| form.clear()))
                .child(form.clone())
        });
    }
}

impl DevicesDialog {
    fn new(
        account: AuthenticatedAccount,
        service: Rc<dyn AccountDevices>,
        connection: &Entity<WorkspaceConnection>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let account_updates = cx.observe_in(connection, window, |form, connection, window, cx| {
            if form.account_updates.is_some()
                && connection.read(cx).managed_account() != Some(&form.account)
            {
                form.clear();
                window.close_dialog(cx);
            }
        });
        Self {
            account,
            service,
            state: DeviceList::Loading,
            request: None,
            account_updates: Some(account_updates),
            list_focus: cx.focus_handle().tab_stop(true),
            done_focus: cx.focus_handle().tab_stop(true),
            scroll: ScrollHandle::new(),
        }
    }

    fn clear(&mut self) {
        self.request = None;
        // Detach before closing because the dialog can notify the connection.
        self.account_updates = None;
    }

    fn load(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.request.is_some() {
            return;
        }
        self.state = DeviceList::Loading;
        self.scroll = ScrollHandle::new();
        let result = self.service.list_devices(self.account.clone());
        self.request = Some(cx.spawn_in(window, async move |form, cx| {
            let result = result.await;
            let _ = form.update(cx, |form, cx| {
                form.request = None;
                form.state = match result {
                    Ok(devices) => DeviceList::Loaded(devices),
                    Err(error) => DeviceList::Failed(error),
                };
                cx.notify();
            });
        }));
        cx.notify();
    }

    fn render_list(
        &self,
        max_height: Pixels,
        palette: color::Palette,
        cx: &Context<Self>,
    ) -> AnyElement {
        let label = match &self.state {
            DeviceList::Loading => "Loading devices…",
            DeviceList::Loaded(devices) if !devices.is_empty() => {
                return div()
                    .id("matrix-device-list")
                    .test_support()
                    .role(Role::List)
                    .aria_label("Matrix device list")
                    .track_focus(&self.list_focus)
                    .track_scroll(&self.scroll)
                    .overflow_y_scroll()
                    .max_h(max_height)
                    .pr(px(space::SM))
                    .border_1()
                    .border_color(rgb(palette.border))
                    .focus_visible(|list| list.border_color(rgb(palette.border_strong)))
                    .on_key_down(cx.listener(|form, event: &KeyDownEvent, window, cx| {
                        if !form.list_focus.is_focused(window) {
                            return;
                        }
                        let mut offset = form.scroll.offset();
                        let height = form.scroll.bounds().size.height;
                        let max_offset = form.scroll.max_offset().y;
                        offset.y = match event.keystroke.key.as_str() {
                            "home" => px(0.),
                            "end" => -max_offset,
                            "pageup" => (offset.y + height).min(px(0.)),
                            "pagedown" => (offset.y - height).max(-max_offset),
                            _ => return,
                        };
                        form.scroll.set_offset(offset);
                        window.prevent_default();
                        cx.stop_propagation();
                        cx.notify();
                    }))
                    .children(
                        devices
                            .iter()
                            .enumerate()
                            .map(|(index, device)| device_row(index, device, palette)),
                    )
                    .vertical_scrollbar(&self.scroll)
                    .into_any_element();
            }
            DeviceList::Loaded(_) => "Your homeserver returned no devices.",
            DeviceList::Failed(DeviceListError::AccountUnavailable) => {
                "This account is unavailable. Sign in again to see your devices."
            }
            DeviceList::Failed(DeviceListError::PermissionDenied) => {
                "Your homeserver did not allow access to the device list."
            }
            DeviceList::Failed(DeviceListError::RequestFailed) => {
                "Couldn’t load your devices. Check your connection and try again."
            }
        };
        div()
            .id("matrix-device-list-status")
            .test_support()
            .role(Role::Status)
            .aria_label(label)
            .text_color(rgb(if matches!(self.state, DeviceList::Failed(_)) {
                palette.danger
            } else {
                palette.text_muted
            }))
            .child(label)
            .into_any_element()
    }
}

impl Render for DevicesDialog {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = color::for_dark_mode(cx.theme().is_dark());
        div()
            .id("matrix-devices-dialog")
            .test_support()
            .flex()
            .flex_col()
            .gap(px(space::MD))
            .child(
                div()
                    .truncate()
                    .text_size(px(typography::META))
                    .text_color(rgb(palette.text_muted))
                    .child(self.account.user_id().to_owned()),
            )
            .child(self.render_list(window.viewport_size().height * 0.55, palette, cx))
            .child(
                div()
                    .flex()
                    .justify_end()
                    .gap(px(space::SM))
                    .child(
                        Button::new("refresh-matrix-devices")
                            .label(if matches!(self.state, DeviceList::Failed(_)) {
                                "Retry"
                            } else {
                                "Refresh"
                            })
                            .disabled(matches!(self.state, DeviceList::Loading))
                            .on_click(cx.listener(|form, _, window, cx| {
                                form.load(window, cx);
                                form.done_focus.focus(window, cx);
                            })),
                    )
                    .child(
                        Button::new("close-matrix-devices")
                            .primary()
                            .label("Done")
                            .track_focus(&self.done_focus)
                            .on_click(cx.listener(|form, _, window, cx| {
                                form.clear();
                                window.close_dialog(cx);
                            })),
                    ),
            )
    }
}

fn device_row(index: usize, device: &AccountDevice, palette: color::Palette) -> impl IntoElement {
    let verification = match device.verification() {
        DeviceVerification::Verified => "Verified",
        DeviceVerification::Unverified => "Unverified",
        DeviceVerification::Unavailable => "Verification unavailable",
    };
    let verification_color = if device.verification() == DeviceVerification::Verified {
        palette.success
    } else {
        palette.text_muted
    };
    let name = device.name().unwrap_or("Unnamed device");
    let identifier = device.display_identifier();
    let current = if device.is_current() {
        ", this device"
    } else {
        ""
    };
    let last_active = device
        .last_active()
        .map(|time| format!("Last active {time}"));
    div()
        .id(("matrix-device", index))
        .test_support()
        .role(Role::ListItem)
        .aria_label(format!(
            "{name}, {identifier}{current}, {verification}{}",
            last_active
                .as_ref()
                .map_or_else(String::new, |time| format!(", {time}"))
        ))
        .flex()
        .flex_col()
        .gap(px(space::XS))
        .px(px(space::MD))
        .py(px(space::SM))
        .when(index > 0, |row| {
            row.border_t_1().border_color(rgb(palette.border))
        })
        .child(
            div()
                .flex()
                .justify_between()
                .gap(px(space::SM))
                .child(
                    div()
                        .min_w(px(0.))
                        .truncate()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(name.to_owned()),
                )
                .children(device.is_current().then(|| {
                    div()
                        .flex_shrink_0()
                        .text_size(px(typography::META))
                        .font_weight(FontWeight::SEMIBOLD)
                        .child("This device")
                })),
        )
        .child(
            div()
                .flex()
                .justify_between()
                .gap(px(space::SM))
                .text_size(px(typography::META))
                .child(
                    div()
                        .min_w(px(0.))
                        .truncate()
                        .text_color(rgb(palette.text_muted))
                        .child(identifier),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .text_color(rgb(verification_color))
                        .child(verification),
                ),
        )
        .children(last_active.map(|last_active| {
            div()
                .text_size(px(typography::META))
                .text_color(rgb(palette.text_muted))
                .child(last_active)
        }))
}
