use std::{future::Future, pin::Pin};

use crate::{
    AuthenticatedAccount, DeviceVerificationAttempt, DeviceVerificationDecision,
    DeviceVerificationError, DeviceVerificationProgress,
};

pub type StartDeviceVerificationFuture =
    Pin<Box<dyn Future<Output = Result<DeviceVerificationAttempt, DeviceVerificationError>>>>;
pub type DeviceVerificationProgressFuture =
    Pin<Box<dyn Future<Output = Result<DeviceVerificationProgress, DeviceVerificationError>>>>;
pub type DeviceVerificationDecisionFuture =
    Pin<Box<dyn Future<Output = Result<(), DeviceVerificationError>>>>;

pub trait DeviceVerifier {
    fn start_verification(
        &self,
        account: AuthenticatedAccount,
        device_id: String,
    ) -> StartDeviceVerificationFuture;

    fn verification_progress(
        &self,
        attempt: DeviceVerificationAttempt,
        previous: Option<DeviceVerificationProgress>,
    ) -> DeviceVerificationProgressFuture;

    fn decide_verification(
        &self,
        attempt: DeviceVerificationAttempt,
        decision: DeviceVerificationDecision,
    ) -> DeviceVerificationDecisionFuture;
}
