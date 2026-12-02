#[derive(Clone, Debug, Eq, PartialEq)]
pub struct AuthenticatedAccount {
    user_id: String,
}

impl AuthenticatedAccount {
    pub fn new(user_id: String) -> Self {
        Self { user_id }
    }

    pub fn user_id(&self) -> &str {
        &self.user_id
    }
}
