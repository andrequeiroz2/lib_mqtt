use crate::create_options::Options;
use crate::error::MqttError;
use paho_mqtt as mqtt;

pub fn create_async_client(options: Options)-> Result<mqtt::AsyncClient, MqttError> {

    let options = match options.create_options(){
        Ok(options) => options,
        Err(err) => Err(err)?
    };

    match mqtt::AsyncClient::new(options){
        Ok(client) => Ok(client),
        Err(err) => Err(MqttError::CreateClientError(err.to_string()))
    }
}
