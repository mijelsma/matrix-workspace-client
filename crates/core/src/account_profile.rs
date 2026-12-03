use std::{future::Future, pin::Pin};

use crate::{AuthenticatedAccount, DisplayNameEdit, ProfileError};

pub type LoadDisplayNameFuture =
    Pin<Box<dyn Future<Output = Result<Option<String>, ProfileError>>>>;
pub type SaveDisplayNameFuture = Pin<Box<dyn Future<Output = Result<(), ProfileError>>>>;

pub trait AccountProfile {
    fn load_display_name(&self, account: AuthenticatedAccount) -> LoadDisplayNameFuture;

    fn save_display_name(
        &self,
        account: AuthenticatedAccount,
        update: DisplayNameEdit,
    ) -> SaveDisplayNameFuture;
}
