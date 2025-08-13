use crate::error::MqttError;

pub fn valid_topic(topic: &String) -> Result<(), MqttError>{
    for ch in topic.chars() {
        let code = ch as u32;
        match code {
            0x0000 => return Err(
                MqttError::TopicValidationError(
                    format!("NullChar: {}", ch)
                )
            )?,
            0xD800..=0xDFFF => return Err(
                MqttError::TopicValidationError(
                    format!("SurrogatePair: {}", ch)
                )
            )?,
            0x0001..=0x001F | 0x007F..=0x009F => return Err(
                MqttError::TopicValidationError(
                    format!("ControlChar: {}", ch)
                )
            )?,
            _ => {}
        }
    }
    Ok(())
}


#[cfg(test)]
mod topic_tests{
    use super::*;

    #[test]
    fn topic_error_null_char_test() {
        let topic = valid_topic(&"test/\0".to_string());
        assert!(topic.is_err());
    }

    #[test]
    fn topic_error_control_char_test() {
        let topic = valid_topic(&"test/\n".to_string());
        assert!(topic.is_err());
    }

    #[test]
    fn topic_assert_test() {
        let topic = valid_topic(&"test/test".to_string());
        assert!(topic.is_ok());
    }
}
