use matrix_workspace_core::LocalMatrixDataError;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum LocalMatrixDataState {
    Checking,
    Absent,
    Available,
    ConfirmingRemoval,
    Removing,
    Removed,
    RemovalFailed(LocalMatrixDataError),
}
