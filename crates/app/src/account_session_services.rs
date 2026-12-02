use std::rc::Rc;

use matrix_workspace_core::{
    LocalMatrixData, PasswordAuthenticator, RoomReader, SessionRestorer, SessionSignOut,
    SsoAuthenticator,
};

/// Application ports used by the account-session area of the workspace.
pub struct AccountSessionServices {
    pub(crate) password_authenticator: Rc<dyn PasswordAuthenticator>,
    pub(crate) sso_authenticator: Option<Rc<dyn SsoAuthenticator>>,
    pub(crate) session_restorer: Rc<dyn SessionRestorer>,
    pub(crate) session_sign_out: Rc<dyn SessionSignOut>,
    pub(crate) local_matrix_data: Rc<dyn LocalMatrixData>,
    pub(crate) room_reader: Option<Rc<dyn RoomReader>>,
}

impl AccountSessionServices {
    pub fn new(
        password_authenticator: Rc<dyn PasswordAuthenticator>,
        session_restorer: Rc<dyn SessionRestorer>,
        session_sign_out: Rc<dyn SessionSignOut>,
        local_matrix_data: Rc<dyn LocalMatrixData>,
        room_reader: Option<Rc<dyn RoomReader>>,
        sso_authenticator: Option<Rc<dyn SsoAuthenticator>>,
    ) -> Self {
        Self {
            password_authenticator,
            sso_authenticator,
            session_restorer,
            session_sign_out,
            local_matrix_data,
            room_reader,
        }
    }
}
