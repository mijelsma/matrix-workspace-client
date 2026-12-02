use std::rc::Rc;

use matrix_workspace_core::{
    JoinedRooms, LocalMatrixData, PasswordAuthenticator, SessionRestorer, SessionSignOut,
};

/// Application ports used by the account-session area of the workspace.
pub struct AccountSessionServices {
    pub(crate) password_authenticator: Rc<dyn PasswordAuthenticator>,
    pub(crate) session_restorer: Rc<dyn SessionRestorer>,
    pub(crate) session_sign_out: Rc<dyn SessionSignOut>,
    pub(crate) local_matrix_data: Rc<dyn LocalMatrixData>,
    pub(crate) joined_rooms: Option<Rc<dyn JoinedRooms>>,
}

impl AccountSessionServices {
    pub fn new(
        password_authenticator: Rc<dyn PasswordAuthenticator>,
        session_restorer: Rc<dyn SessionRestorer>,
        session_sign_out: Rc<dyn SessionSignOut>,
        local_matrix_data: Rc<dyn LocalMatrixData>,
        joined_rooms: Option<Rc<dyn JoinedRooms>>,
    ) -> Self {
        Self {
            password_authenticator,
            session_restorer,
            session_sign_out,
            local_matrix_data,
            joined_rooms,
        }
    }
}
