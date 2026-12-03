#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum WorkspaceStatus {
    Preview,
    Offline,
    Error,
    EncryptedHistory,
    SessionExpired,
    ReactionDenied,
    ReactionFailed,
}
