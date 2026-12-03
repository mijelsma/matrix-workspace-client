use crate::{RoomDirectory, RoomReadUpdate, RoomTimelineUpdate};

#[derive(Default)]
pub struct RoomSyncBatch {
    pub directory: Option<RoomDirectory>,
    pub timelines: Vec<RoomTimelineUpdate>,
    pub read_updates: Vec<RoomReadUpdate>,
}
