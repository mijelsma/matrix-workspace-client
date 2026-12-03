use gpui_kit::AnyElement;
use matrix_workspace_core::Room;

pub(crate) struct SidebarSpaceScope {
    pub(crate) picker: AnyElement,
    // None represents the unfiltered channel directory.
    pub(crate) children: Option<Vec<SidebarSpaceChild>>,
}

pub(crate) enum SidebarSpaceChild {
    Channel(Room),
    Space(AnyElement),
}
