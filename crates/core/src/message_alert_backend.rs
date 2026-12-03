use std::{future::Future, pin::Pin};

use crate::{AuthenticatedAccount, MessageAlertPermission};

pub type MessageAlertFuture<T> = Pin<Box<dyn Future<Output = T>>>;

/// Device-local preference and platform access for private message alerts.
pub trait MessageAlertBackend {
    fn load_enabled(&self, account: AuthenticatedAccount) -> MessageAlertFuture<Option<bool>>;
    fn save_enabled(
        &self,
        account: AuthenticatedAccount,
        enabled: bool,
    ) -> MessageAlertFuture<bool>;
    fn permission(&self) -> MessageAlertPermission;
    /// Browsers must start the permission request synchronously from a user action.
    fn request_permission(&self) -> MessageAlertFuture<MessageAlertPermission>;
    /// The backend receives no room, account, sender, or message information.
    fn show(&self);
}
