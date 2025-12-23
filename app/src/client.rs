use anyhow::{Context, Result, anyhow};
use futures::{SinkExt, StreamExt};
use prost::Message;
use tokio::net::{
    TcpStream,
    tcp::{OwnedReadHalf, OwnedWriteHalf},
};
use tokio_util::codec::{FramedRead, FramedWrite, LengthDelimitedCodec};

use crate::{
    auth::{AccessToken, AuthenticationStatus},
    message_store::MessageStore,
    messages::Msg,
};

pub struct Client {
    pub writer: FramedWrite<OwnedWriteHalf, LengthDelimitedCodec>,
}

impl Client {
    pub async fn new(
        connection_address: String,
        message_store: MessageStore,
        token: String,
    ) -> Result<Client> {
        let connection = TcpStream::connect(connection_address)
            .await
            .expect("Cannot connect to tcp stream");
        let (read, write) = connection.into_split();

        let mut writer = FramedWrite::new(write, LengthDelimitedCodec::new());
        let mut reader = FramedRead::new(read, LengthDelimitedCodec::new());

        Client::authenticate_client(&mut writer, &mut reader, token).await?;

        tokio::spawn(async move {
            while let Some(Ok(new_message)) = reader.next().await {
                if let Ok(decoded_new_message) = Msg::decode(new_message) {
                    let _ = message_store.insert_new_message(decoded_new_message);
                }
            }
        });

        return Ok(Client { writer });
    }

    async fn authenticate_client(
        writer: &mut FramedWrite<OwnedWriteHalf, LengthDelimitedCodec>,
        reader: &mut FramedRead<OwnedReadHalf, LengthDelimitedCodec>,
        token: String,
    ) -> Result<()> {
        writer
            .send(AccessToken { token: token }.encode_to_vec().into())
            .await?;

        let authetication_response = reader
            .next()
            .await
            .expect("Did not receive authentication status from the server")?;

        let authentication_status = AuthenticationStatus::decode(authetication_response)
            .context("Could not deserialize client authentication response")?;

        if !authentication_status.status {
            return Err(anyhow!("Client authentication failed"));
        }

        Ok(())
    }

    pub async fn send_message(self: &mut Self, message: Msg) -> Result<()> {
        self.writer.send(message.encode_to_vec().into()).await?;
        Ok(())
    }
}
