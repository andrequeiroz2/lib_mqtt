use crate::error::MqttError;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct KeepAlive{
    keep_alive: u64,
}

impl KeepAlive {
    pub fn valid_keep_alive(value: u64) -> Result<(), MqttError> {
        if value <= 3600 {
            Ok(())
        } else {
            Err(MqttError::KeepAliveError(format!(
                "Keep alive too high: {} seconds",
                value
            )))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn test_valid_keep_alive() {
        let keep_alive_1 = KeepAlive::valid_keep_alive(0);
        let keep_alive_2 = KeepAlive::valid_keep_alive(3600);
        let keep_alive_3 = KeepAlive::valid_keep_alive(3601);
        assert!(keep_alive_1.is_ok());
        assert!(keep_alive_2.is_ok());
        assert!(keep_alive_3.is_err());
    }
}