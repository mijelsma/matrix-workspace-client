use std::{future::Future, pin::Pin};

use crate::{LocalMatrixDataError, LocalMatrixDataStatus};

pub type LocalMatrixDataStatusFuture =
    Pin<Box<dyn Future<Output = Result<LocalMatrixDataStatus, LocalMatrixDataError>>>>;
pub type RemoveLocalMatrixDataFuture =
    Pin<Box<dyn Future<Output = Result<(), LocalMatrixDataError>>>>;

/// Inspects and removes the encrypted Matrix SDK data retained on this device.
///
/// Implementations must resolve a previously validated store identity. Callers
/// never provide a filesystem path or browser database name.
pub trait LocalMatrixData {
    fn status(&self) -> LocalMatrixDataStatusFuture;
    fn remove(&self) -> RemoveLocalMatrixDataFuture;
}
