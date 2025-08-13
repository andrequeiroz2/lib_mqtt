use std::time::Duration;
use crate::components::keep_alive::KeepAlive;
use crate::components::will::Will;
use crate::error::MqttError;
use paho_mqtt as mqtt;

pub struct  ConnectionOptions {
    pub keep_alive: u64,
    pub clean_session: bool,
    pub will: Will,
}

impl ConnectionOptions {
    pub fn create_connection_options(&self)-> Result<mqtt::ConnectOptions, MqttError>{
        
        match KeepAlive::valid_keep_alive(self.keep_alive){
            Ok(keep_alive) => keep_alive,
            Err(err) => Err(err)?
        };

        let will = match self.will.clone().get_will_options(){
            Ok(will) => will,
            Err(err) => Err(err)?
        };
 
        Ok(
            mqtt::ConnectOptionsBuilder::new()
                .keep_alive_interval(Duration::from_secs(self.keep_alive))
                .clean_session(self.clean_session)
                .will_message(will)
                .finalize()
        )    
    }
}
