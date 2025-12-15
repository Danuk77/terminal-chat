use futures::SinkExt;
use prost::Message;
use tokio::net::TcpStream;
use tokio_util::codec::{FramedWrite, LengthDelimitedCodec};

use crate::schemas::Msg;

pub struct Client {
    pub writer: FramedWrite<TcpStream, LengthDelimitedCodec>,
}

impl Client {
    pub async fn new(connection_address: String) -> Client {
        let connection = TcpStream::connect(connection_address)
            .await
            .expect("Cannot connect to tcp stream");
        // TODO: Send message containing the authentication information to let the server know who
        // you are
        Client {
            writer: FramedWrite::new(connection, LengthDelimitedCodec::new())
        }
    }

    pub async fn send_message(self: &mut Self, message: Msg) {
        self.writer
            .send(message.encode_to_vec().into())
            .await
            .expect("Failed to send the message");
    }
}
