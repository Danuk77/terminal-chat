use std::{sync::Arc, u32};

use anyhow::{Context, Ok, Result};
use dashmap::DashMap;
use futures::{SinkExt, StreamExt};
use prost::Message;
use tokio::{
    net::{
        TcpListener,
        tcp::{OwnedReadHalf, OwnedWriteHalf},
    },
    sync::mpsc::{self, Sender},
};
use tokio_util::codec::{FramedRead, FramedWrite, LengthDelimitedCodec};

pub mod schemas {
    include!(concat!(env!("OUT_DIR"), "/schemas.rs"));
}
pub mod global_message_handler;

use crate::global_message_handler::handle_global_message_channel;
use crate::schemas::Identity;
use crate::schemas::IdentityAcknowledgement;
use schemas::Msg;

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("0.0.0.0:3456").await.expect(
        "The specified port number is already used. Please specify a different port number",
    );
    let connected_clients: Arc<DashMap<u32, Sender<Msg>>> = Arc::new(DashMap::new());
    let (global_messages_tx, global_messages_rx) = mpsc::channel::<Msg>(100);
    let (identity_tx, mut identity_rx) = mpsc::channel::<(Identity, Sender<Msg>)>(32);

    let connected_clients_clone = connected_clients.clone();
    tokio::spawn(async move {
        while let Some((identity, sender)) = identity_rx.recv().await {
            connected_clients_clone.insert(identity.user_id, sender);
        }
    });

    let connected_clients_clone = connected_clients.clone();
    tokio::spawn(async move {
        handle_global_message_channel(global_messages_rx, connected_clients_clone).await;
    });

    loop {
        let (stream, _) = listener
            .accept()
            .await
            .expect("Cannot receive any messages from the port.");
        let (local_message_sender, local_message_receiver) = mpsc::channel(32);
        let identity_tx_clone = identity_tx.clone();
        let global_messages_tx_clone = global_messages_tx.clone();

        tokio::spawn(async move {
            let (read, write) = stream.into_split();

            let mut reader = FramedRead::new(read, LengthDelimitedCodec::new());
            let mut writer = FramedWrite::new(write, LengthDelimitedCodec::new());

            if let Err(authentication_error) = authenticate_client(
                &mut reader,
                &mut writer,
                identity_tx_clone,
                local_message_sender,
            )
            .await
            {
                eprintln!("{:?}", authentication_error);
                return;
            };

            if let Err(error) = handle_connection(
                &mut reader,
                &mut writer,
                global_messages_tx_clone,
                local_message_receiver,
            )
            .await
            {
                eprintln!("{:?}", error);
            }
        });
    }
}

async fn handle_connection(
    reader: &mut FramedRead<OwnedReadHalf, LengthDelimitedCodec>,
    writer: &mut FramedWrite<OwnedWriteHalf, LengthDelimitedCodec>,
    global_message_tx: mpsc::Sender<Msg>,
    mut local_message_receiver: mpsc::Receiver<Msg>,
) -> Result<()> {
    loop {
        tokio::select! {
            Some(encoded_message) = reader.next() => {
                let msg = Msg::decode(encoded_message?)
                    .context("Could not decode new message")?;
                println!("{:?}", msg.content);
                global_message_tx.send(msg).await
                    .context("Could not send message to global message channel")?;
            }
            Some(new_message) = local_message_receiver.recv() => {
                writer.send(new_message.encode_to_vec().into()).await?;
            }
            else => break,
        }
    }

    Ok(())
}

async fn authenticate_client(
    reader: &mut FramedRead<OwnedReadHalf, LengthDelimitedCodec>,
    writer: &mut FramedWrite<OwnedWriteHalf, LengthDelimitedCodec>,
    identity_channel: mpsc::Sender<(Identity, mpsc::Sender<Msg>)>,
    local_message_channel: mpsc::Sender<Msg>,
) -> Result<()> {
    // TODO: Needs a timeout
    let client_identity = reader
        .next()
        .await
        .context("Connection closed")?
        .context("Did not receive user identity")?;

    let decoded_identity = Identity::decode(client_identity)
        .context("The received payload for client identity is invalid")?;

    identity_channel
        .send((decoded_identity, local_message_channel))
        .await
        .context("Cannot pass decoded identity to the identity channel")?;

    let acknowledgement = IdentityAcknowledgement {
        is_acknowledged: true,
    };

    writer
        .send(acknowledgement.encode_to_vec().into())
        .await
        .context("Cannot send identity acknowledgement to client")?;

    Ok(())
}
