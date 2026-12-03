use matrix_sdk::{
    Client,
    room::reply::{EnforceThread, Reply, ReplyError},
    ruma::{
        EventId, MilliSecondsSinceUnixEpoch,
        events::room::message::{
            AddMentions, FormattedBody, RoomMessageEventContent,
            RoomMessageEventContentWithoutRelation,
        },
    },
};
use matrix_workspace_core::{
    AuthenticatedAccount, FormattedMessageBody, Message, OutgoingText, SendTextError,
};

use crate::{
    message_authors::cached_member_display_name, room_directory::joined_room,
    room_history::message_timestamp,
};

pub(crate) async fn send_text(
    client: Client,
    account: &AuthenticatedAccount,
    request: OutgoingText,
) -> Result<Message, SendTextError> {
    let room = joined_room(&client, request.room_id()).ok_or(SendTextError::RoomUnavailable)?;
    let (content, formatted) = outgoing_message_content(request.body());
    let content = if let Some(target) = &request.draft().reply_to {
        let event_id = EventId::parse(target).map_err(|_| SendTextError::ReplyUnavailable)?;
        room.make_reply_event(
            RoomMessageEventContentWithoutRelation::new(content.msgtype),
            Reply {
                event_id,
                enforce_thread: EnforceThread::Unthreaded,
                add_mentions: AddMentions::No,
            },
        )
        .await
        .map_err(|error| match error {
            ReplyError::Fetch(_) => SendTextError::RequestFailed,
            _ => SendTextError::ReplyUnavailable,
        })?
    } else {
        content
    };
    let result = room
        .send(content)
        .with_transaction_id(request.transaction_id().into())
        .await
        .map_err(|error| {
            if error
                .as_client_api_error()
                .is_some_and(|response| response.status_code.as_u16() == 403)
            {
                SendTextError::PermissionDenied
            } else {
                SendTextError::RequestFailed
            }
        })?;
    let draft = request.into_draft();
    let mut message = Message::new(
        result.response.event_id.to_string(),
        account.user_id(),
        message_timestamp(MilliSecondsSinceUnixEpoch::now()),
        draft.text,
    )
    .with_formatted_body(formatted)
    .replying_to(draft.reply_to);
    let name = cached_member_display_name(&room, account.user_id()).await;
    message.set_display_name(name.as_deref());
    Ok(message)
}

pub(crate) fn outgoing_message_content(
    body: &str,
) -> (RoomMessageEventContent, Option<FormattedMessageBody>) {
    let formatted = FormattedBody::markdown(body)
        .and_then(|formatted| FormattedMessageBody::from_html(&formatted.body));
    let content = match &formatted {
        Some(formatted) => RoomMessageEventContent::text_html(body, formatted.html()),
        None => RoomMessageEventContent::text_plain(body),
    };
    (content, formatted)
}
