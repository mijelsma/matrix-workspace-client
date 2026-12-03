use std::sync::Arc;

use gpui_kit::{App, RenderImage, SharedString, Task, Window};
use matrix_workspace_core::{MemberAvatar, ProfilePicture};

use super::WorkspaceScreen;
use crate::raster_image::decode_avatar;

enum MessageAvatar {
    Loading { _task: Task<()> },
    Ready(Option<Arc<RenderImage>>),
}

impl WorkspaceScreen {
    pub(super) fn message_avatar(
        &self,
        avatar: &MemberAvatar,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<Arc<RenderImage>> {
        let account = self.active_account(cx)?.clone();
        let room_id = &self.workspace.selected_room()?.id;
        let source = self.current_live_rooms(cx)?.member_avatars.as_ref()?;
        let key = SharedString::from(format!(
            "timeline-avatar-{:?}-{:?}-{room_id:?}-{:?}",
            account.homeserver(),
            account.user_id(),
            avatar.as_mxc(),
        ));
        // State belongs to the virtual list, not to an individual message.
        // Equal references share a request while visible. Room/account changes
        // and scrolling away release the state, including unfinished work.
        let state = window.use_keyed_state(key, cx, move |window, cx| {
            cx.on_release_in(window, |avatar, window, cx| {
                if let MessageAvatar::Ready(Some(image)) = avatar {
                    cx.drop_image(image.clone(), Some(window));
                }
            })
            .detach();
            let request = source.load_member_avatar(account, room_id.clone(), avatar.clone());
            let background = cx.background_executor().clone();
            let task = cx.spawn_in(window, async move |avatar, cx| {
                let image = match request.await {
                    Ok(ProfilePicture::Thumbnail(bytes)) => decode_avatar(bytes, &background).await,
                    _ => None,
                };
                let _ = avatar.update_in(cx, |avatar, _, cx| {
                    *avatar = MessageAvatar::Ready(image);
                    cx.notify();
                });
            });
            MessageAvatar::Loading { _task: task }
        });
        match state.read(cx) {
            MessageAvatar::Ready(image) => image.clone(),
            MessageAvatar::Loading { .. } => None,
        }
    }
}
