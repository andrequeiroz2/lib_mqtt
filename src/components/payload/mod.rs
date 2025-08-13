use crate::error::MqttError;


const MAX_PAYLOAD_SIZE: usize = 268_435_455; // 256 MB - 1 byte

/// Validates whether a given MQTT payload is within the allowed size limit.
///
/// The maximum allowed payload size in bytes (256 MB - 1 byte).
/// # Arguments
///
/// * `payload` - A reference to the string slice representing the MQTT payload.
///
/// # Returns
///
/// * `Ok(())` if the payload size is within the allowed limit.
/// * `Err(MqttError::PayloadSizeError)` if the payload exceeds the maximum allowed size.
///
/// # Example
///
/// ```
/// use crate::mqtt_device::components::payload::validate_payload_size;
///
/// let payload = "hello";
/// validate_payload_size(payload).unwrap();
/// ```
pub fn validate_payload_size(payload: &str) -> Result<(), MqttError> {
    let size = payload.as_bytes().len();

    if size > MAX_PAYLOAD_SIZE {

        Err(
            MqttError::PayloadSizeError(
                format!(
                    "Payload too large: {} bytes (max allowed is {})",
                    size,
                    MAX_PAYLOAD_SIZE
                )
            )
        )?

    } else {

        Ok(())

    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn payload_validate_payload_size_assert_test() {
        let payload = "a".repeat(100); // 100 bytes
        assert!(validate_payload_size(&payload).is_ok());
    }

    #[test]
    fn payload_validate_payload_size_assert_limit_test() {
        let payload = "a".repeat(MAX_PAYLOAD_SIZE); // limit
        assert!(validate_payload_size(&payload).is_ok());
    }

    #[test]
    fn payload_validate_payload_size_assert_over_limit_test() {
        let payload = "a".repeat(MAX_PAYLOAD_SIZE + 1); // over limit
        let result = validate_payload_size(&payload);
        assert!(result.is_err());
    }
}