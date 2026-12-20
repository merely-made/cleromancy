use super::*;

pub(super) fn invalid(message: impl Into<String>) -> SkyReceiptJsonError {
    SkyReceiptJsonError::Invalid(message.into())
}
