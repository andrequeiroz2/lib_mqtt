use crate::error::MqttError;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Version{
    version: i32
}

impl Version {
    pub fn valid_version(value: i32) -> Result<(), MqttError> {
        match value {
            0 | 3 | 4 | 5 => Ok(()),
            _ => Err(MqttError::QosError(format!("Invalid Version value: {}", value))),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn version_get_version_test() {
        let version_default = Version::valid_version(0);
        let version_v3_1 = Version::valid_version(3);
        let version_v3_1_1 = Version::valid_version(4);
        let version_v5 = Version::valid_version(5);
        let version_error = Version::valid_version(6);

        assert!(version_default.is_ok());
        assert!(version_v3_1.is_ok());
        assert!(version_v3_1_1.is_ok());
        assert!(version_v5.is_ok());
        assert!(version_error.is_err());
    }
}
