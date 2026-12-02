use matrix_workspace_core::{Message, Room, WorkspaceSnapshot};

pub fn demo_workspace() -> WorkspaceSnapshot {
    let messages = vec![
        Message::new(
            "$welcome",
            "Maya Chen",
            "09:41",
            "Welcome! This native shell is rendering a virtualized conversation timeline.",
        ),
        Message::new(
            "$architecture",
            "Alex Morgan",
            "09:44",
            "The UI depends on domain snapshots, not directly on the Matrix SDK.",
        ),
        Message::new(
            "$next",
            "Sam Rivera",
            "09:48",
            "Next: persistent Matrix login and cached room loading in a reviewable change.",
        ),
    ];
    let rooms = vec![
        Room::new(
            "!general:example.org",
            "general",
            "Company-wide announcements and conversation",
            0,
            messages,
        ),
        Room::new(
            "!product:example.org",
            "product",
            "Product planning",
            4,
            Vec::new(),
        ),
        Room::new(
            "!design:example.org",
            "design",
            "Design reviews",
            2,
            Vec::new(),
        ),
    ];

    WorkspaceSnapshot::new(
        "Example Workspace",
        rooms,
        Some("!general:example.org".into()),
    )
    .expect("the bundled demo workspace must be valid")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_data_has_a_selected_conversation() {
        let workspace = demo_workspace();

        assert_eq!(workspace.rooms().len(), 3);
        assert_eq!(
            workspace.selected_room().map(|room| room.name.as_str()),
            Some("general")
        );
    }
}
