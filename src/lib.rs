use tokio::time::{sleep, Duration};
use crate::error::MqttError;
use futures::stream::StreamExt;
use crate::create_client::create_async_client;
use paho_mqtt as mqtt;
pub mod components;
pub mod error;
pub mod create_options;
pub mod create_client;
pub mod create_message;
pub mod create_connection_options;

const TOPICS: &[&str] = &["test/#", "hello"];
const QOS: &[i32] = &[1, 1];

pub struct Connect{
    options: create_options::Options,
    message: create_message::Message,
    connection_options: create_connection_options::ConnectionOptions,
    server_uri: components::server_uri::ServerUri,
    will: components::will::Will,
}

impl Connect {
    pub async fn init(&self)-> Result<(), MqttError> {

        let host = self.server_uri.get_uri();

        println!("Connecting to the MQTT server at '{}'...", host);

        let mut cli = match create_async_client(self.options.clone()){
            Ok(cli) => cli,
            Err(err) => Err(err)?,
        };

        let mut strm = cli.get_stream(25);

        let will = match self.will.clone().get_will_options(){
            Ok(lwt) => lwt,
            Err(err) => Err(err)?,
        };

        let conn_opts = match self.connection_options.create_connection_options(){
            Ok(opts) => opts,
            Err(err) => Err(err)?,
        };

        if let Err(err) = cli.connect(conn_opts).await {
            eprintln!("Initial connection failed: {}", err);
            Err(MqttError::ConnectionError(err.to_string()))?
        };

        println!("Subscribing to topics: {:?}", TOPICS);
        if let Err(err) = cli.subscribe_many(TOPICS, QOS).await {
            eprintln!("Subscribe failed: {}", err);
            Err(MqttError::ConnectionError(err.to_string()))?
        };

        let message = match self.message.create_message(){
            Ok(msg) => msg,
            Err(err) => Err(err)?,
        };

        println!("Waiting for messages...");

        let mut rconn_attempt: usize = 0;

        while let Some(msg_opt) = strm.next().await {
            if let Some(msg) = msg_opt {
                println!("📥 MQTT message received:\n{}", msg);
            } else {
                println!("Lost connection. Attempting reconnect...");
                while let Err(err) = cli.reconnect().await {
                    rconn_attempt += 1;
                    eprintln!("Reconnect attempt #{} failed: {}", rconn_attempt, err);
                    sleep(Duration::from_secs(1)).await;
                }
                println!("✅ Reconnected.");

                //Re-subscreve após reconexão
                if let Err(err) = cli.subscribe_many(TOPICS, QOS).await {
                    eprintln!("Resubscribe failed: {}", err);
                    Err(MqttError::ConnectionError(err.to_string()))?;
                } else {
                    println!("🔁 Resubscribed to topics: {:?}", TOPICS);
                }
            }
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use paho_mqtt::Client;
    use crate::components::server_uri::ServerUri;
    use crate::components::will::Will;
    use crate::create_message::Message;
    use crate::create_connection_options::ConnectionOptions;
    use super::*;

    #[tokio::test]
    async fn  test_connect(){

        let options = create_options::Options{
            server_host: "mqtt://localhost".to_string(),
            server_port: 1883,
            version: 5,
            client_id: "test_client".to_string(),
        };
        
        let will = Will{
            topic: "test/".to_string(),
            payload: "off_line".to_string(),
            qos: 2,
            retained: true,
        };


        let message = Message{
            topic: "test/".to_string(),
            payload: "Hello".to_string(),
            qos: 2,
            retain: true
        };

        let connection_options = ConnectionOptions{
            keep_alive: 60,
            clean_session: false,
            will: will.clone()
        };

        let server_uri = ServerUri{
            host: "mqtt://localhost".to_string(),
            port: 1883,
        };

        let connect = Connect{
            message: message,
            options: options,
            connection_options: connection_options,
            server_uri: server_uri,
            will: will,
        };

        let conn = connect.init().await.unwrap();


    }
}
