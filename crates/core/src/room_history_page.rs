use crate::RoomTimeline;

#[derive(Clone, Default, Eq, PartialEq)]
pub struct RoomHistoryPage {
    pub timeline: RoomTimeline,
    /// Opaque position for requesting earlier events in the same room and account.
    pub previous: Option<String>,
}
