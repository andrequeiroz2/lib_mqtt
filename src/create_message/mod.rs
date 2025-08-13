use crate::components::payload::validate_payload_size;
use crate::components::qos::Qos;
use crate::components::topic::valid_topic;
use crate::error::MqttError;
use paho_mqtt as mqtt;

pub struct Message {
    pub topic: String,
    pub payload: String,
    pub qos: i32,
    pub retain: bool
}

impl Message {
    pub fn create_message(&self)-> Result<mqtt::message::Message, MqttError>{
        match valid_topic(&self.topic){
            Ok(topic) => topic,
            Err(err) => Err(err)?
        };

        match validate_payload_size(self.payload.as_str()){
            Ok(payload) => (),
            Err(err) => Err(err)?
        };

        match Qos::valid_qos(self.qos){
            Ok(qos) => qos,
            Err(err) => Err(err)?
        };

        let message: mqtt::message::Message;

        if self.retain {
            message = mqtt::Message::new(
                self.topic.to_string(),
                self.payload.to_string(),
                self.qos,
            );
        }else{
            message = mqtt::Message::new_retained(
                self.topic.to_string(),
                self.payload.to_string(),
                self.qos,
            );
        }

        Ok(message)
    }
}



    

