use crate::{RoomDirectory, RoomReadUpdate, RoomTimelineUpdate, RoomTypingUpdate};

#[derive(Default)]
pub struct RoomSyncBatch {
    pub directory: Option<RoomDirectory>,
    pub timelines: Vec<RoomTimelineUpdate>,
    pub read_updates: Vec<RoomReadUpdate>,
    pub typing_updates: Vec<RoomTypingUpdate>,
}
