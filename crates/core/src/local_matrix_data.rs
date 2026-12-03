use std::{future::Future, pin::Pin};

use crate::{LocalMatrixDataError, RetainedMatrixAccount};

pub type RetainedMatrixAccountsFuture =
    Pin<Box<dyn Future<Output = Result<Vec<RetainedMatrixAccount>, LocalMatrixDataError>>>>;
pub type RemoveLocalMatrixDataFuture =
    Pin<Box<dyn Future<Output = Result<(), LocalMatrixDataError>>>>;

/// Inspects and removes the encrypted Matrix SDK data retained on this device.
///
/// Implementations must resolve a previously validated store identity. Callers
/// never provide a filesystem path or browser database name.
pub trait LocalMatrixData {
    fn retained_accounts(&self) -> RetainedMatrixAccountsFuture;
    fn remove(&self, account: RetainedMatrixAccount) -> RemoveLocalMatrixDataFuture;
}
