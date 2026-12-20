use super::*;

pub(super) fn validate_positive(field: &str, value: f64) -> Result<(), SkyReceiptJsonError> {
    validate_finite(field, value)?;
    if value > 0.0 {
        Ok(())
    } else {
        Err(invalid(format!("{field} must be positive")))
    }
}
