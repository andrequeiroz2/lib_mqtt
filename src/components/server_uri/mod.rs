use serde::{Deserialize, Serialize};

/// Represents a server URI composed of a host and a port.
///
/// This struct is useful for dynamically building the connection URI
/// for an MQTT broker or other network services.
#[derive(Serialize, Deserialize, Debug)]
pub struct ServerUri{
    pub host: String,
    pub port: u32,
}

impl ServerUri{
    /// Returns the full URI in the format `host:port`.
    ///
    /// # Example
    ///
    /// ```
    /// use mqtt_device::components::server_uri::ServerUri;
    ///
    /// let uri :String = ServerUri{host: "localhost".to_string(), port: 1883}.get_uri();
    ///
    /// assert_eq!(uri, "localhost:1883");
    /// ```
    pub fn get_uri(&self) -> String{
        format!("{}:{}", self.host, self.port)
    }
}

#[cfg(test)]
mod tets {
    use super::*;

    #[test]
    fn uri_assert_test(){
        let uri = ServerUri{host: "mqtt/127.0.0.1".to_string(), port: 8080};
        assert_eq!(uri.get_uri(), "mqtt/127.0.0.1:8080");
    }

    #[test]
    fn uri_error_test(){
        let uri = ServerUri{host: "mqtt/127.0.0.1".to_string(), port: 8080};
        assert_ne!(uri.get_uri(), "mqtt/127.0.0.1:1884");
    }
}

