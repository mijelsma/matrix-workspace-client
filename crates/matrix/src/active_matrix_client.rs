use std::sync::Arc;

use matrix_sdk::{Client, notification_settings::NotificationSettings};
use tokio::sync::OnceCell;

use crate::verification_inbox::VerificationInbox;

pub(crate) struct ActiveMatrixClient {
    pub(crate) client: Client,
    pub(crate) verification_inbox: VerificationInbox,
    pub(crate) notification_settings: Arc<OnceCell<NotificationSettings>>,
}

impl ActiveMatrixClient {
    pub(crate) fn new(client: Client) -> Self {
        // Attach before the first sync can deliver a new verification request.
        let verification_inbox = VerificationInbox::new(&client);
        Self {
            client,
            verification_inbox,
            notification_settings: Arc::default(),
        }
    }
}
