use anyhow::{Context, Result};
use futures::{SinkExt, StreamExt};
use prost::Message;
use tokio::net::{TcpStream, tcp::OwnedWriteHalf};
use tokio_util::codec::{FramedRead, FramedWrite, LengthDelimitedCodec};

use crate::{
    message_store::MessageStore,
    schemas::{Identity, IdentityAcknowledgement, Msg},
};

pub struct Client {
    pub writer: FramedWrite<OwnedWriteHalf, LengthDelimitedCodec>,
}

impl Client {
    pub async fn new(connection_address: String, message_store: MessageStore) -> Result<Client> {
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

        let identity_acknowledgement = reader
            .next()
            .await
            .context("Error during receiving identity acknowledgement from server")??;

        let acknowledgement = IdentityAcknowledgement::decode(identity_acknowledgement)?;

        if !acknowledgement.is_acknowledged {
            return Err(anyhow::anyhow!("Authenticating client failed"));
        }

        tokio::spawn(async move {
            while let Some(Ok(new_message)) = reader.next().await {
                if let Ok(decoded_new_message) = Msg::decode(new_message) {
                    message_store
                        .insert_new_message(decoded_new_message.receiver_id, decoded_new_message);
                }
            }
        });

        return Ok(Client { writer });
    }

    pub async fn send_message(self: &mut Self, message: Msg) -> Result<()> {
        self.writer.send(message.encode_to_vec().into()).await?;
        Ok(())
    }
}
