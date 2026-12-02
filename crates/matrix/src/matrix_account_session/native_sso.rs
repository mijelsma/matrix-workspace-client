use std::{future::IntoFuture, time::Duration};

use matrix_sdk::utils::local_server::{
    LocalServerBuilder, LocalServerIpAddress, LocalServerResponse,
};
use matrix_workspace_core::{
    AuthenticatedAccount, SsoAuthenticator, SsoSignInError, SsoSignInFuture,
};
use url::form_urlencoded;
use zeroize::Zeroizing;

use super::{MatrixAccountSession, build_sign_in_client};

const CALLBACK_TIMEOUT: Duration = Duration::from_secs(300);
const CALLBACK_PAGE: &str = r#"<!doctype html>
<meta charset="utf-8"><meta name="referrer" content="no-referrer">
<title>Matrix Workspace Client</title>
<p>Return to Matrix Workspace Client to finish signing in.</p>
<script>history.replaceState(null,"","/");</script>"#;

impl SsoAuthenticator for MatrixAccountSession {
    fn authenticate_sso(&self, homeserver: String, provider_id: Option<String>) -> SsoSignInFuture {
        let session = self.clone();
        Box::pin(async move {
            sign_in(&session, &homeserver, provider_id.as_deref(), |url| {
                open::that_detached(url).map_err(|_| SsoSignInError::BrowserUnavailable)
            })
            .await
        })
    }
}

pub(super) async fn sign_in(
    session: &MatrixAccountSession,
    homeserver: &str,
    provider_id: Option<&str>,
    open_browser: impl FnOnce(&str) -> Result<(), SsoSignInError>,
) -> Result<AuthenticatedAccount, SsoSignInError> {
    let client = build_sign_in_client(homeserver)
        .await
        .map_err(|_| SsoSignInError::SignInFailed)?;
    let mut random = Zeroizing::new([0u8; 32]);
    getrandom::fill(&mut *random).map_err(|_| SsoSignInError::CallbackUnavailable)?;
    let state = Zeroizing::new(hex::encode(*random));

    let (mut redirect, listener) = LocalServerBuilder::new()
        .ip_address(LocalServerIpAddress::Localhostv4)
        .response(LocalServerResponse::Html(CALLBACK_PAGE.into()))
        .spawn()
        .await
        .map_err(|_| SsoSignInError::CallbackUnavailable)?;
    // The Matrix server preserves redirect query parameters. The nonce binds
    // the callback to this attempt even if another local app knows the port.
    redirect.query_pairs_mut().append_pair("state", &state);
    let url = client
        .matrix_auth()
        .get_sso_login_url(redirect.as_str(), provider_id)
        .await
        .map_err(|_| SsoSignInError::SignInFailed)?;
    open_browser(&url)?;

    let query = tokio::time::timeout(CALLBACK_TIMEOUT, listener.into_future())
        .await
        .map_err(|_| SsoSignInError::TimedOut)?
        .ok_or(SsoSignInError::InvalidCallback)?;
    let query = Zeroizing::new(query.0);
    let token = callback_token(&query, &state)?;
    client
        .matrix_auth()
        .login_token(&token)
        .initial_device_display_name("Matrix Workspace Client")
        .request_refresh_token()
        .send()
        .await
        .map_err(|_| SsoSignInError::SignInFailed)?;
    session
        .activate_session(client)
        .await
        .map_err(|_| SsoSignInError::SessionUnavailable)
}

fn callback_token(query: &str, expected_state: &str) -> Result<Zeroizing<String>, SsoSignInError> {
    if query.len() > 8192 {
        return Err(SsoSignInError::InvalidCallback);
    }

    let mut state = None;
    let mut token = None;
    for (name, value) in form_urlencoded::parse(query.as_bytes()) {
        match name.as_ref() {
            "state" if state.is_none() => state = Some(value),
            "loginToken" if token.is_none() => token = Some(Zeroizing::new(value.into_owned())),
            "state" | "loginToken" => return Err(SsoSignInError::InvalidCallback),
            _ => {}
        }
    }
    token
        .filter(|token| !token.is_empty() && state.as_deref() == Some(expected_state))
        .ok_or(SsoSignInError::InvalidCallback)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_only_one_matching_callback_state_and_token() {
        let token = callback_token("state=expected&loginToken=synthetic%2Btest", "expected")
            .expect("matching callback");
        assert_eq!(token.as_str(), "synthetic+test");
        for invalid in [
            "loginToken=synthetic",
            "state=wrong&loginToken=synthetic",
            "state=expected&loginToken=",
            "state=expected&state=expected&loginToken=synthetic",
            "state=expected&loginToken=synthetic&loginToken=second",
        ] {
            assert_eq!(
                callback_token(invalid, "expected").err(),
                Some(SsoSignInError::InvalidCallback)
            );
        }
    }
}
