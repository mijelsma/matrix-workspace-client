use std::{future::Future, pin::Pin};

use crate::{AccountDevice, AuthenticatedAccount, DeviceListError};

pub type DeviceListFuture =
    Pin<Box<dyn Future<Output = Result<Vec<AccountDevice>, DeviceListError>>>>;

pub trait AccountDevices {
    fn list_devices(&self, account: AuthenticatedAccount) -> DeviceListFuture;
}
