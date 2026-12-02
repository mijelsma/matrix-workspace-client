use matrix_workspace_core::{AuthenticatedAccount, PasswordSignInError, SessionRestoreError};

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum AccountSessionState {
    Idle,
    Restoring,
    SigningIn,
    Authenticated(AuthenticatedAccount),
    PasswordFailed(PasswordSignInError),
    RestoreFailed(SessionRestoreError),
}
