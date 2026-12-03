use zeroize::Zeroizing;

use crate::HistoryRecoveryError;

/// Recovery material is consumed by the Matrix adapter and never persisted by the app.
pub struct HistoryRecoveryRequest {
    room_id: String,
    recovery_key: Zeroizing<String>,
}

impl HistoryRecoveryRequest {
    pub fn new(room_id: String, recovery_key: String) -> Result<Self, HistoryRecoveryError> {
        let recovery_key = Zeroizing::new(recovery_key);
        if recovery_key.trim().is_empty() {
            return Err(HistoryRecoveryError::MissingKey);
        }
        Ok(Self {
            room_id,
            recovery_key,
        })
    }

    pub fn into_parts(self) -> (String, Zeroizing<String>) {
        (self.room_id, self.recovery_key)
    }
}
