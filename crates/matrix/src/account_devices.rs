use std::cmp::Reverse;

use matrix_sdk::{Client, HttpError};
use matrix_workspace_core::{AccountDevice, DeviceListError, DeviceVerification};

use crate::matrix_timestamp::{utc_datetime, utc_minute_label};

pub(crate) async fn list_devices(client: Client) -> Result<Vec<AccountDevice>, DeviceListError> {
    let user_id = client
        .user_id()
        .ok_or(DeviceListError::AccountUnavailable)?;
    let current = client
        .device_id()
        .ok_or(DeviceListError::AccountUnavailable)?;
    let mut devices = client.devices().await.map_err(list_error)?.devices;
    devices.sort_by_cached_key(|device| {
        (
            device.device_id != current,
            Reverse(device.last_seen_ts),
            device.device_id.clone(),
        )
    });
    // A sessions response only proves the devices exist. Let the SDK refresh
    // signed keys and decide trust, including whether the signing identity is trusted.
    let encryption = client.encryption();
    let known_devices =
        if !devices.is_empty() && encryption.request_user_identity(user_id).await.is_ok() {
            encryption.get_user_devices(user_id).await.ok()
        } else {
            None
        };
    Ok(devices
        .into_iter()
        .map(|device| {
            let verification = match known_devices
                .as_ref()
                .and_then(|devices| devices.get(&device.device_id))
            {
                Some(device) if device.is_verified_with_cross_signing() => {
                    DeviceVerification::Verified
                }
                Some(_) => DeviceVerification::Unverified,
                None => DeviceVerification::Unavailable,
            };
            AccountDevice::new(
                device.device_id.as_str(),
                device.display_name.as_deref(),
                device.device_id == current,
                verification,
                device
                    .last_seen_ts
                    .and_then(|timestamp| utc_datetime(u64::from(timestamp.0)))
                    .map(utc_minute_label),
            )
        })
        .collect())
}

fn list_error(error: HttpError) -> DeviceListError {
    match error
        .as_client_api_error()
        .map(|response| response.status_code.as_u16())
    {
        Some(401) => DeviceListError::AccountUnavailable,
        Some(403) => DeviceListError::PermissionDenied,
        _ => DeviceListError::RequestFailed,
    }
}
