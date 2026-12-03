use gpui_kit::{
    AnyElement, Context, IntoElement, Role, SharedString, Task, TestSupportExt as _, Window,
    assets::IconName,
    component::{
        Disableable as _,
        button::{Button, ButtonVariants as _},
    },
    div,
    prelude::*,
    px, rgb,
};
use matrix_workspace_core::{AttachmentKind, DownloadAttachmentError, Message};

use super::{WorkspaceScreen, message_actions::MessageActionTarget};
use crate::{
    attachment_destination::choose_attachment_destination,
    design::{
        components::attachment_card,
        tokens::{color::Palette, space, typography},
    },
};

#[derive(Default)]
pub(super) enum AttachmentDownload {
    #[default]
    Idle,
    Saving {
        event_id: String,
        _task: Task<()>,
    },
    Failed(&'static str),
}

impl WorkspaceScreen {
    pub(super) fn message_attachment_control(
        &self,
        message: &Message,
        palette: Palette,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let file = message.attachment()?;
        let target = self.message_action_target(message, cx)?;
        let live = self.current_live_rooms(cx)?;
        let busy = matches!(live.download, AttachmentDownload::Saving { .. });
        let saving_this = matches!(&live.download,
            AttachmentDownload::Saving { event_id, .. } if event_id == &message.id);
        let label = if saving_this {
            format!("Saving {}", file.name())
        } else {
            format!("Save {}", file.name())
        };
        let preview = (file.kind() == AttachmentKind::Image).then(|| {
            let target = target.clone();
            Button::new(SharedString::from(format!(
                "preview-attachment-{}",
                message.id
            )))
            .ghost()
            .compact()
            .icon(IconName::Eye)
            .disabled(busy)
            .tooltip("Preview image")
            .accessibility_label(format!("Preview {}", file.name()))
            .on_click(cx.listener(move |screen, _, window, cx| {
                screen.open_attachment_preview(target.clone(), window, cx);
            }))
        });
        Some(
            div()
                .flex()
                .items_center()
                .gap(px(space::XS))
                .min_w(px(0.))
                .child(attachment_card(file, palette))
                .children(preview)
                .child(
                    Button::new(SharedString::from(format!(
                        "save-attachment-{}",
                        message.id
                    )))
                    .ghost()
                    .compact()
                    .icon(IconName::Download)
                    .loading(saving_this)
                    .disabled(busy)
                    .tooltip("Save attachment")
                    .accessibility_label(label)
                    .on_click(cx.listener(move |screen, _, window, cx| {
                        screen.save_message_attachment(target.clone(), window, cx);
                    })),
                )
                .into_any_element(),
        )
    }

    pub(super) fn attachment_download_error(
        &self,
        palette: Palette,
        cx: &Context<Self>,
    ) -> Option<AnyElement> {
        let AttachmentDownload::Failed(message) = self.current_live_rooms(cx)?.download else {
            return None;
        };
        Some(
            div()
                .id("attachment-download-failed")
                .test_support()
                .role(Role::Status)
                .aria_label(message)
                .px(px(space::LG))
                .text_size(px(typography::SECTION))
                .text_color(rgb(palette.danger))
                .child(message)
                .into_any_element(),
        )
    }

    pub(super) fn save_message_attachment(
        &mut self,
        target: MessageActionTarget,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let Some(live) = self.current_live_rooms(cx) else {
            return;
        };
        if matches!(live.download, AttachmentDownload::Saving { .. }) {
            return;
        }
        let Some(file) = target.current_attachment(self, cx) else {
            return;
        };
        let destination = choose_attachment_destination(file.name(), cx);
        let event_id = target.message_id.clone();
        let source = live.source.clone();
        let task = cx.spawn_in(window, async move |screen, cx| {
            let result = async {
                let Some(destination) = destination
                    .await
                    .map_err(|_| "The save destination could not be opened.")?
                else {
                    return Ok(());
                };
                let data = source
                    .download_attachment(
                        target.account.clone(),
                        target.room_id.clone(),
                        target.message_id.clone(),
                    )
                    .await
                    .map_err(download_error)?;

                // Recheck the event after the network request in case live
                // sync removed it while the user was saving it.
                let still_available = screen
                    .update_in(cx, |screen, _, cx| {
                        target.current_attachment(screen, cx).is_some()
                    })
                    .unwrap_or(false);
                if !still_available {
                    return Err(download_error(DownloadAttachmentError::Unavailable));
                }
                destination
                    .save(data)
                    .await
                    .map_err(|_| "The attachment could not be saved to that destination.")
            }
            .await;
            let _ = screen.update_in(cx, |screen, _, cx| {
                if target.is_current(screen, cx)
                    && let Some(live) = &mut screen.live_rooms
                {
                    live.download = result
                        .map_or_else(AttachmentDownload::Failed, |()| AttachmentDownload::Idle);
                    cx.notify();
                }
            });
        });
        if let Some(live) = &mut self.live_rooms {
            live.download = AttachmentDownload::Saving {
                event_id,
                _task: task,
            };
        }
        cx.notify();
    }
}

pub(super) fn download_error(error: DownloadAttachmentError) -> &'static str {
    match error {
        DownloadAttachmentError::Unavailable => "This attachment is no longer available.",
        DownloadAttachmentError::MissingKeys => {
            "Recover this conversation's history to access the encrypted attachment."
        }
        DownloadAttachmentError::TooLarge => "The attachment exceeds the 32 MiB download limit.",
        DownloadAttachmentError::RequestFailed => {
            "The attachment could not be downloaded. Try again."
        }
    }
}
