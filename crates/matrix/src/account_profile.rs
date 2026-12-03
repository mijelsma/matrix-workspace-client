use matrix_sdk::{
    Account, Client, Error,
    config::RequestConfig,
    ruma::api::{client::profile::get_display_name, error::ErrorKind},
};
use matrix_workspace_core::{DisplayNameEdit, ProfileError};

pub(crate) async fn load_display_name(client: Client) -> Result<Option<String>, ProfileError> {
    let user_id = client.user_id().ok_or(ProfileError::AccountUnavailable)?;
    // Synapse returns `displayname: null` for a cleared name. The dedicated
    // response accepts that shape, unlike the SDK's generic profile-field read.
    #[allow(deprecated)]
    let request = get_display_name::v3::Request::new(user_id.to_owned());
    let result = client
        .send(request)
        .with_request_config(RequestConfig::short_retry().force_auth())
        .await
        .map_err(Error::from);
    match result {
        Ok(profile) => Ok(profile
            .displayname
            .as_deref()
            .and_then(DisplayNameEdit::existing_name)),
        Err(error) if status_code(&error) == Some(404) => Ok(None),
        Err(error) => Err(profile_error(error)),
    }
}

pub(crate) async fn save_display_name(
    client: Client,
    update: DisplayNameEdit,
) -> Result<(), ProfileError> {
    let account = client.account();
    set_display_name(&account, update.value())
        .await
        .map_err(profile_error)
}

async fn set_display_name(account: &Account, name: Option<&str>) -> Result<(), Error> {
    let result = account.set_display_name(name).await;
    if name.is_none()
        && result.as_ref().is_err_and(|error| {
            matches!(
                error
                    .as_client_api_error()
                    .and_then(|http| http.error_kind()),
                Some(ErrorKind::BadJson | ErrorKind::MissingParam)
            )
        })
    {
        // Older homeservers can require a string on the legacy endpoint even
        // when the user explicitly requested to clear the field.
        return account.set_display_name(Some("")).await;
    }
    result
}

fn status_code(error: &Error) -> Option<u16> {
    error
        .as_client_api_error()
        .map(|http| http.status_code.as_u16())
}

fn profile_error(error: Error) -> ProfileError {
    match status_code(&error) {
        Some(401) => ProfileError::AccountUnavailable,
        Some(403) => ProfileError::PermissionDenied,
        _ => ProfileError::RequestFailed,
    }
}
