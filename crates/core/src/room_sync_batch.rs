use crate::{RoomDirectory, RoomTimelineUpdate};

#[derive(Default)]
pub struct RoomSyncBatch {
    pub directory: Option<RoomDirectory>,
    pub timelines: Vec<RoomTimelineUpdate>,
}
