use std::rc::Rc;

use gpui_kit::component::{
    Disableable as _,
    button::{Button, ButtonVariants as _},
    input::{Textarea, TextareaState},
};
use gpui_kit::{
    AnyElement, App, Entity, IntoElement, Role, TestSupportExt as _, Window, div, prelude::*, px,
    rgb,
};
use matrix_workspace_core::SendTextError;

use crate::design::tokens::{color::Palette, dimension, radius, space, typography};

#[derive(Clone, Copy)]
pub(crate) enum ComposerDelivery {
    Idle,
    Sending,
    Failed(SendTextError),
}

type SubmitMessage = Rc<dyn Fn(&mut Window, &mut App)>;

pub(crate) struct ComposerSubmission {
    pub(crate) state: ComposerDelivery,
    pub(crate) can_send: bool,
    pub(crate) reply: Option<AnyElement>,
    pub(crate) submit: SubmitMessage,
}

pub(crate) fn composer(
    state: Entity<TextareaState>,
    prompt: String,
    narrow: bool,
    palette: Palette,
    submission: Option<ComposerSubmission>,
) -> impl IntoElement {
    let mut submission = submission;
    let reply = submission
        .as_mut()
        .and_then(|submission| submission.reply.take());
    let delivery = submission
        .as_ref()
        .map_or(ComposerDelivery::Idle, |submission| submission.state);
    let preview = submission.is_none();
    let failure = match delivery {
        ComposerDelivery::Failed(error) => Some(match error {
            SendTextError::RoomUnavailable => {
                "This conversation is unavailable in the active session."
            }
            SendTextError::PermissionDenied => {
                "The homeserver denied this send. Your draft is still here."
            }
            SendTextError::ReplyUnavailable => {
                "The original message is unavailable. You can remove the reply reference and send your draft."
            }
            SendTextError::RequestFailed => {
                "The message could not be sent. Your draft is still here."
            }
        }),
        _ => None,
    };
    let send = Button::new("composer-send")
        .primary()
        .compact()
        .disabled(
            submission
                .as_ref()
                .is_none_or(|submission| !submission.can_send),
        )
        .label(if matches!(delivery, ComposerDelivery::Sending) {
            "Sending…"
        } else {
            "Send"
        })
        .on_click(move |_, window, cx| {
            if let Some(submission) = &submission {
                (submission.submit)(window, cx);
            }
        });
    div()
        .id("composer-region")
        .min_h(px(dimension::COMPOSER_MIN))
        .px(px(if narrow { space::LG } else { space::XXL }))
        .pt(px(space::SM))
        .pb(px(if narrow { space::MD } else { space::XL }))
        .bg(rgb(palette.surface))
        .children(failure.map(|text| {
            div()
                .id("composer-send-failed")
                .test_support()
                .role(Role::Status)
                .aria_label(text)
                .pb(px(space::XS))
                .text_size(px(typography::SECTION))
                .text_color(rgb(palette.danger))
                .child(text)
        }))
        .child(
            div()
                .id("message-composer")
                .test_support()
                .overflow_hidden()
                .rounded(px(radius::MD))
                .border_1()
                .border_color(rgb(palette.border_strong))
                .bg(rgb(palette.surface))
                .children(reply)
                .child(
                    Textarea::new(&state)
                        .appearance(false)
                        .bordered(false)
                        .aria_label(prompt)
                        .w_full()
                        .h(px(48.)),
                )
                .child(
                    div()
                        .h(px(40.))
                        .px(px(space::SM))
                        .flex()
                        .items_center()
                        .justify_between()
                        .border_t_1()
                        .border_color(rgb(palette.border))
                        .child(div().flex().items_center().gap(px(space::XS)).when(
                            preview,
                            |actions| {
                                actions
                                    .child(Button::new("composer-add").compact().label("+"))
                                    .child(Button::new("composer-format").compact().label("Aa"))
                                    .child(Button::new("composer-emoji").compact().label("☺"))
                            },
                        ))
                        .child(
                            div()
                                .flex()
                                .items_center()
                                .gap(px(space::SM))
                                .child(
                                    div()
                                        .text_size(px(typography::SECTION))
                                        .text_color(rgb(palette.text_muted))
                                        .child("Shift+Enter for new line"),
                                )
                                .child(send),
                        ),
                ),
        )
}
