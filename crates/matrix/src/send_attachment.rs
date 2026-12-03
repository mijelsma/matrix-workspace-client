use matrix_sdk::{
    Client,
    attachment::{
        AttachmentConfig, AttachmentInfo as SdkAttachmentInfo, BaseAudioInfo, BaseFileInfo,
        BaseImageInfo, BaseVideoInfo,
    },
    ruma::{MilliSecondsSinceUnixEpoch, UInt},
};
use matrix_workspace_core::{
    AttachmentKind, AuthenticatedAccount, Message, OutgoingAttachment, SendAttachmentError,
};

use crate::{
    message_authors::cached_member_display_name, room_directory::joined_room,
    room_history::message_timestamp,
};

pub(crate) async fn send_attachment(
    client: Client,
    account: &AuthenticatedAccount,
    request: OutgoingAttachment,
) -> Result<Message, SendAttachmentError> {
    let room =
        joined_room(&client, request.room_id()).ok_or(SendAttachmentError::RoomUnavailable)?;
    let file = request.info();
    let size = file.size().and_then(UInt::new);
    if let (Some(size), Ok(limit)) = (size, client.load_or_fetch_max_upload_size().await)
        && size > limit
    {
        return Err(SendAttachmentError::TooLarge);
    }

    let mime = mime_guess::from_path(file.name()).first_or_octet_stream();
    let info = match mime.type_().as_str() {
        "image" => SdkAttachmentInfo::Image(BaseImageInfo {
            size,
            ..Default::default()
        }),
        "audio" => SdkAttachmentInfo::Audio(BaseAudioInfo {
            size,
            ..Default::default()
        }),
        "video" => SdkAttachmentInfo::Video(BaseVideoInfo {
            size,
            ..Default::default()
        }),
        _ => SdkAttachmentInfo::File(BaseFileInfo { size }),
    };
    let file = if matches!(&info, SdkAttachmentInfo::Image(_)) {
        file.clone().with_kind(AttachmentKind::Image)
    } else {
        file.clone()
    };
    let config = AttachmentConfig::new()
        .info(info)
        .txn_id(request.transaction_id().into());
    let response = room
        .send_attachment(
            file.name().to_owned(),
            &mime,
            request.bytes().to_vec(),
            config,
        )
        .await
        .map_err(|error| {
            match error
                .as_client_api_error()
                .map(|response| response.status_code.as_u16())
            {
                Some(403) => SendAttachmentError::PermissionDenied,
                Some(413) => SendAttachmentError::TooLarge,
                _ => SendAttachmentError::RequestFailed,
            }
        })?;
    let mut message = Message::new(
        response.event_id.to_string(),
        account.user_id(),
        message_timestamp(MilliSecondsSinceUnixEpoch::now()),
        file.name(),
    )
    .with_attachment(file);
    let name = cached_member_display_name(&room, account.user_id()).await;
    message.set_display_name(name.as_deref());
    Ok(message)
}
