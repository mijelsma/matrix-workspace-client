use std::rc::Rc;

use gpui_kit::{
    Context, Entity, IntoElement, Render, Role, Subscription, Task, TestSupportExt as _, Window,
    component::{
        ActiveTheme as _, Disableable as _, WindowExt as _,
        button::{Button, ButtonVariants as _},
    },
    div,
    prelude::*,
    px, rgb,
};
use matrix_workspace_core::{AuthenticatedAccount, MessageAlertBackend, MessageAlertPermission};

use super::WorkspaceConnection;
use crate::design::tokens::{color, space, typography};

pub(super) struct MessageAlerts {
    backend: Rc<dyn MessageAlertBackend>,
    account: Option<AuthenticatedAccount>,
    enabled: Option<bool>,
    operation: Option<Task<()>>,
    save_failed: bool,
}

impl MessageAlerts {
    pub(super) fn new(backend: Rc<dyn MessageAlertBackend>) -> Self {
        Self {
            backend,
            account: None,
            enabled: None,
            operation: None,
            save_failed: false,
        }
    }
}

impl WorkspaceConnection {
    pub(super) fn track_message_alert_account(&mut self, cx: &mut Context<Self>) {
        let account = self.authenticated_account().cloned();
        let Some(alerts) = self
            .message_alerts
            .as_mut()
            .filter(|alerts| alerts.account != account)
        else {
            return;
        };
        alerts.account = account;
        alerts.enabled = None;
        alerts.operation = None;
        alerts.save_failed = false;
        self.load_message_alerts(cx);
    }

    fn load_message_alerts(&mut self, cx: &mut Context<Self>) {
        let Some(alerts) = &mut self.message_alerts else {
            return;
        };
        let Some(account) = alerts.account.clone() else {
            return;
        };
        let load = alerts.backend.load_enabled(account.clone());
        let refresh_permission = alerts.backend.refresh_permission();
        alerts.operation = Some(cx.spawn(async move |connection, cx| {
            let enabled = load.await;
            refresh_permission.await;
            let _ = connection.update(cx, |connection, cx| {
                if let Some(alerts) = connection
                    .message_alerts
                    .as_mut()
                    .filter(|alerts| alerts.account.as_ref() == Some(&account))
                {
                    alerts.enabled = enabled;
                    alerts.operation = None;
                    cx.notify();
                }
            });
        }));
        cx.notify();
    }

    fn change_message_alerts(&mut self, enable: bool, cx: &mut Context<Self>) {
        let Some(account) = self.managed_account().cloned() else {
            return;
        };
        let Some(alerts) = self.message_alerts.as_mut().filter(|alerts| {
            alerts.account.as_ref() == Some(&account) && alerts.operation.is_none()
        }) else {
            return;
        };
        let permission = enable.then(|| alerts.backend.request_permission());
        alerts.save_failed = false;
        alerts.operation = Some(cx.spawn(async move |connection, cx| {
            let permitted = match permission {
                Some(permission) => permission.await == MessageAlertPermission::Granted,
                None => true,
            };
            let save = connection
                .update(cx, |connection, _| {
                    if !permitted || connection.managed_account() != Some(&account) {
                        return None;
                    }
                    Some(
                        connection
                            .message_alerts
                            .as_ref()?
                            .backend
                            .save_enabled(account.clone(), enable),
                    )
                })
                .ok()
                .flatten();
            let saved = match save {
                Some(save) => Some(save.await),
                None => None,
            };
            let _ = connection.update(cx, |connection, cx| {
                if let Some(alerts) = connection
                    .message_alerts
                    .as_mut()
                    .filter(|alerts| alerts.account.as_ref() == Some(&account))
                {
                    alerts.operation = None;
                    alerts.save_failed = saved == Some(false);
                    if saved == Some(true) {
                        alerts.enabled = Some(enable);
                    }
                    cx.notify();
                }
            });
        }));
        cx.notify();
    }

    pub(crate) fn show_message_alert(&self, account: &AuthenticatedAccount) {
        if self.managed_account() == Some(account)
            && let Some(alerts) = &self.message_alerts
            && alerts.account.as_ref() == Some(account)
            && alerts.enabled == Some(true)
            && alerts.operation.is_none()
            && !alerts.save_failed
            && alerts.backend.permission() == MessageAlertPermission::Granted
        {
            alerts.backend.show();
        }
    }

    pub(super) fn open_message_alerts(&self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(account) = self.managed_account().cloned() else {
            return;
        };
        let Some(alerts) = &self.message_alerts else {
            return;
        };
        if alerts.operation.is_none() {
            let permission = alerts.backend.refresh_permission();
            cx.spawn(async move |connection, cx| {
                permission.await;
                let _ = connection.update(cx, |_, cx| cx.notify());
            })
            .detach();
        }
        let connection = cx.entity();
        let settings = cx.new(|cx| {
            let observe = cx.observe_in(
                &connection,
                window,
                |view: &mut AlertSettings, connection, window, cx| {
                    if view.observe.is_some()
                        && connection.read(cx).managed_account() != Some(&view.account)
                    {
                        view.observe = None;
                        window.close_dialog(cx);
                    } else {
                        cx.notify();
                    }
                },
            );
            AlertSettings {
                account,
                connection,
                observe: Some(observe),
            }
        });
        window.open_dialog(cx, move |dialog, window, _| {
            let closing = settings.clone();
            dialog
                .title("Notifications")
                .max_w(window.viewport_size().width - px(space::XL))
                .on_close(move |_, _, cx| closing.update(cx, |settings, _| settings.observe = None))
                .child(settings.clone())
        });
    }
}

struct AlertSettings {
    account: AuthenticatedAccount,
    connection: Entity<WorkspaceConnection>,
    observe: Option<Subscription>,
}

impl Render for AlertSettings {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = color::for_dark_mode(cx.theme().is_dark());
        let Some(alerts) = self
            .connection
            .read(cx)
            .message_alerts
            .as_ref()
            .filter(|alerts| alerts.account.as_ref() == Some(&self.account))
        else {
            return div().into_any_element();
        };
        let permission = alerts.backend.permission();
        let enabled = alerts.enabled == Some(true);
        let working = alerts.operation.is_some();
        let status = match (working, alerts.save_failed, alerts.enabled, permission) {
            (true, _, _, _) => "Updating notification settings…",
            (_, true, _, _) => "Could not save your notification choice. Try again.",
            (_, _, None, _) => "Could not load your notification choice.",
            (_, _, _, MessageAlertPermission::Blocked) => {
                "Notifications are blocked in your device or browser settings."
            }
            (_, _, _, MessageAlertPermission::RequiresInstalledApp) => {
                "Open the installed Mac app to enable notifications."
            }
            (_, _, _, MessageAlertPermission::Unavailable) => "Notifications are unavailable here.",
            (_, _, Some(true), MessageAlertPermission::Granted) => {
                "Message alerts are on for this account."
            }
            (_, _, Some(true), MessageAlertPermission::Requestable) => {
                "Allow notifications to resume alerts for this account."
            }
            _ => "Message alerts are off for this account.",
        };
        let unavailable = matches!(
            permission,
            MessageAlertPermission::Blocked
                | MessageAlertPermission::Unavailable
                | MessageAlertPermission::RequiresInstalledApp
        );
        let retry = alerts.enabled.is_none();
        let resume = enabled && permission == MessageAlertPermission::Requestable;
        let turn_on = resume || !enabled;
        let stop = self.connection.clone();
        let connection = self.connection.clone();
        let button = Button::new("toggle-message-alerts")
            .primary()
            .label(if retry {
                "Try again"
            } else if resume {
                "Allow notifications"
            } else if enabled {
                "Turn off alerts"
            } else {
                "Enable alerts"
            })
            .disabled(working || (!retry && !enabled && unavailable))
            .on_click(move |_, _, cx| {
                connection.update(cx, |connection, cx| {
                    if retry {
                        connection.load_message_alerts(cx);
                    } else {
                        connection.change_message_alerts(turn_on, cx);
                    }
                })
            });
        div().id("message-alert-settings").test_support().flex().flex_col().gap(px(space::MD))
            .text_size(px(typography::BODY))
            .child("Alerts appear while this workspace is open. They only say that a new Matrix message arrived.")
            .child(div().id("message-alert-setting-status").test_support().role(Role::Status)
                .aria_label(status).text_color(rgb(palette.text_muted)).child(status))
            .child(div().flex().justify_end().gap(px(space::SM)).children(resume.then(|| {
                Button::new("disable-message-alerts").outline().label("Turn off alerts")
                    .disabled(working)
                    .on_click(move |_, _, cx| stop.update(cx, |connection, cx| connection.change_message_alerts(false, cx)))
            })).child(button))
            .into_any_element()
    }
}
