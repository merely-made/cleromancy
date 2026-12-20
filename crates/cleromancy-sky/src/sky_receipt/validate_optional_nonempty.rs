use super::*;

pub(super) fn validate_optional_nonempty(
    field: &str,
    value: Option<&str>,
) -> Result<(), SkyReceiptJsonError> {
    if let Some(value) = value {
        validate_nonempty(field, value)?;
    }
    Ok(())
}
