#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum DeviceListError {
    AccountUnavailable,
    PermissionDenied,
    RequestFailed,
}
