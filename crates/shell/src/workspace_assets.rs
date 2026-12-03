// Desktop and browser use the same local GPUI Kit icon bundle.
gpui_kit::assets::icon_assets!(
    pub(crate) WorkspaceAssets,
    [ArrowLeft, Check, ChevronDown, ChevronRight, CircleDot, Close, Download, Ellipsis, Eye, EyeOff, FileText, Folder, House, Menu, MessageSquare, MessagesSquare, Plus, Search, User, Users, X]
);

#[cfg(test)]
mod tests {
    use gpui_kit::AssetSource as _;

    use super::WorkspaceAssets;

    #[test]
    fn embeds_workspace_and_component_icons_for_every_platform() {
        for path in [
            "icons/arrow-left.svg",
            "icons/check.svg",
            "icons/chevron-down.svg",
            "icons/chevron-right.svg",
            "icons/circle-dot.svg",
            "icons/close.svg",
            "icons/download.svg",
            "icons/ellipsis.svg",
            "icons/eye.svg",
            "icons/eye-off.svg",
            "icons/file-text.svg",
            "icons/folder.svg",
            "icons/house.svg",
            "icons/menu.svg",
            "icons/message-square.svg",
            "icons/messages-square.svg",
            "icons/plus.svg",
            "icons/search.svg",
            "icons/user.svg",
            "icons/users.svg",
            "icons/x.svg",
        ] {
            let icon = WorkspaceAssets.load(path).unwrap().expect(path);
            assert!(icon.starts_with(b"<svg"), "{path}");
        }
    }
}
