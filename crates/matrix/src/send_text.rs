use matrix_sdk::{
    Client,
    ruma::{
        MilliSecondsSinceUnixEpoch,
        events::room::message::{FormattedBody, RoomMessageEventContent},
    },
};
use matrix_workspace_core::{
    AuthenticatedAccount, FormattedMessageBody, Message, OutgoingText, SendTextError,
};

use crate::{room_directory::joined_room, room_history::message_timestamp};

pub(crate) async fn send_text(
    client: Client,
    account: &AuthenticatedAccount,
    request: OutgoingText,
) -> Result<Message, SendTextError> {
    let room = joined_room(&client, request.room_id()).ok_or(SendTextError::RoomUnavailable)?;
    let (content, formatted) = outgoing_message_content(request.body());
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
    Ok(Message::new(
        result.response.event_id.to_string(),
        account.user_id(),
        message_timestamp(MilliSecondsSinceUnixEpoch::now()),
        request.into_body(),
    )
    .with_formatted_body(formatted))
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
