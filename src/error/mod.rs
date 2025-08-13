use std::fmt;
use std::error::Error;

#[derive(Debug)]
pub enum MqttError {
    TopicValidationError(String),
    CreateClientError(String),
    QosError(String),
    VersionError(String),
    PayloadSizeError(String),
    KeepAliveError(String),
    ConnectionError(String),
}

impl fmt::Display for MqttError {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            MqttError::TopicValidationError(msg) => write!(f, "Topic validation error: {}", msg),
            MqttError::CreateClientError(msg) => write!(f, "Create client error: {}", msg),
            MqttError::QosError(msg) => write!(f, "Qos error: {}", msg),
            MqttError::VersionError(msg) => write!(f, "Version error: {}", msg),
            MqttError::PayloadSizeError(msg) => write!(f, "Payload error: {}", msg),
            MqttError::KeepAliveError(msg) => write!(f, "Keep alive error: {}", msg),
            MqttError::ConnectionError(msg) => write!(f, "Connection error: {}", msg),
        }
    }
}

impl Error for MqttError {}