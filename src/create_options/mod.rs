use crate::components::server_uri::ServerUri;
use crate::components::version::Version;
use crate::error::MqttError;
use paho_mqtt as mqtt;
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Options{
    pub server_host: String,
    pub server_port: u32,
    pub client_id: String,
    pub version: i32,
}

impl Options{
    pub fn create_options(&self)-> Result<mqtt::CreateOptions, MqttError> {

        match Version::valid_version(self.version){
            Ok(version) => version,
            Err(err) => Err(err)?
        };

        let server_uri = ServerUri{ host: self.server_host.to_string(), port: self.server_port }.get_uri();

        Ok(
            mqtt::CreateOptionsBuilder::new()
                .server_uri(server_uri)
                .client_id(self.client_id.to_string())
                .mqtt_version(self.version)
                .finalize()
        )
    }
}
