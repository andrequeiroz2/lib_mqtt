use crate::error::MqttError;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Qos{
    qos: i32,
}

impl Qos {
    pub fn valid_qos(value: i32) -> Result<(), MqttError> {
        match value {
            0 | 1 | 2 => Ok(()),
            _ => Err(MqttError::QosError(format!("Invalid Qos value: {}", value))),
        }
    }
}

#[cfg(test)]
mod topic_tests{
    use super::*;

    #[test]
    fn qos_assert_test(){
        let qos0 = Qos::valid_qos(0);
        let qos1 = Qos::valid_qos(1);
        let qos2 = Qos::valid_qos(2);;
        let qos3 = Qos::valid_qos(3);;
        
        assert!(qos0.is_ok());
        assert!(qos1.is_ok());
        assert!(qos2.is_ok());
        assert!(qos3.is_err());
    }

}