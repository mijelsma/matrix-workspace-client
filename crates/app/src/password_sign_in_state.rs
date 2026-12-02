use matrix_workspace_core::{AuthenticatedAccount, PasswordSignInError};

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum PasswordSignInState {
    Idle,
    SigningIn,
    Authenticated(AuthenticatedAccount),
    Failed(PasswordSignInError),
}
