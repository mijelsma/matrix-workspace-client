use std::time::Duration;

use matrix_sdk::Error;

use crate::session_refresh::session_was_rejected;

pub(crate) const CACHE_FALLBACK_DEADLINE: Duration = Duration::from_secs(4);

pub(crate) fn homeserver_unavailable(error: &Error) -> bool {
    let Error::Http(error) = error else {
        return false;
    };
    !session_was_rejected(error)
        && error
            .as_client_api_error()
            .is_none_or(|response| response.status_code.is_server_error())
}
