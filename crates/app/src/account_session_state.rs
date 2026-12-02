use matrix_workspace_core::{
    AuthenticatedAccount, PasswordSignInError, SessionRestoreError, SignOutError, SignOutOutcome,
};

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) enum AccountSessionState {
    Idle,
    Restoring,
    SigningIn,
    SigningOut,
    Authenticated(AuthenticatedAccount),
    SignedOut(SignOutOutcome),
    SignOutFailed(AuthenticatedAccount, SignOutError),
    PasswordFailed(PasswordSignInError),
    RestoreFailed(SessionRestoreError),
}
