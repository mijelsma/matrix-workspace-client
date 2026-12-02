use std::{future::Future, pin::Pin};

use crate::{AuthenticatedAccount, SsoSignInError};

pub type SsoSignInFuture =
    Pin<Box<dyn Future<Output = Result<AuthenticatedAccount, SsoSignInError>>>>;

/// Signs in through the identity provider advertised by a Matrix homeserver.
pub trait SsoAuthenticator {
    fn authenticate_sso(&self, homeserver: String, provider_id: Option<String>) -> SsoSignInFuture;
}
