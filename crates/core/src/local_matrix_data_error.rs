#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LocalMatrixDataError {
    ActiveSession,
    CorruptRecord,
    StorageUnavailable,
    UnsupportedPlatform,
}
