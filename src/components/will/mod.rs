use paho_mqtt as mqtt;
use serde::{Deserialize, Serialize};
use crate::components::payload::validate_payload_size;
use crate::components::qos::Qos;
use crate::components::topic::valid_topic;
use crate::error::MqttError;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Will{
    pub topic: String,
    pub payload: String,
    pub qos: i32,
    pub retained: bool,
}

impl Will{
    pub fn get_will_options(self)-> Result<mqtt::message::Message, MqttError>{

        match valid_topic(&self.topic){
            Ok(topic) => topic,
            Err(err) => Err(err)?
        };

        match validate_payload_size(self.payload.as_str()){
            Ok(_payload) => (),
            Err(err) => Err(err)?
        };

        match Qos::valid_qos(self.qos){
            Ok(qos) => qos,
            Err(err) => Err(err)?
        };
        
        if self.retained{
            Ok(mqtt::Message::new_retained(self.topic, self.payload, self.qos))
        }else {
            Ok(mqtt::Message::new(self.topic, self.payload, self.qos))
        }
    }
}