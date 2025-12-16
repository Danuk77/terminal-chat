use futures::{SinkExt, StreamExt};
use prost::Message;
use tokio::net::{
    TcpStream,
    tcp::{OwnedReadHalf, OwnedWriteHalf},
};
use tokio_util::codec::{FramedRead, FramedWrite, LengthDelimitedCodec};

use crate::schemas::{Identity, IdentityAcknowledgement, Msg};

pub struct Client {
    pub writer: FramedWrite<OwnedWriteHalf, LengthDelimitedCodec>,
    pub reader: FramedRead<OwnedReadHalf, LengthDelimitedCodec>,
}

impl Client {
    pub async fn new(connection_address: String) -> Result<Client, Box<dyn std::error::Error>> {
        let connection = TcpStream::connect(connection_address)
            .await
            .expect("Cannot connect to tcp stream");
        let (read, write) = connection.into_split();

        let mut writer = FramedWrite::new(write, LengthDelimitedCodec::new());
        let mut reader = FramedRead::new(read, LengthDelimitedCodec::new());

        let identity = Identity {
            user_id: 1,
            user_name: "Danuk".to_string(),
        };

        // TODO: This doesnt handle timeouts or confirmation fails
        writer.send(identity.encode_to_vec().into()).await?;
        match reader.next().await {
            Some(Ok(acknowledgement)) => {
                let acknowledgement = IdentityAcknowledgement::decode(acknowledgement)?;
                if !acknowledgement.is_acknowledged {
                    return Err(format!("Authentication error").into());
                }
                return Ok(Client { writer, reader });
            }
            Some(Err(error)) => return Err(format!("Authentication error: {}", error).into()),
            None => return Err("Server closed connection".to_string().into()),
        }
    }

    pub async fn send_message(self: &mut Self, message: Msg) {
        self.writer
            .send(message.encode_to_vec().into())
            .await
            .expect("Failed to send the message");
    }
}
