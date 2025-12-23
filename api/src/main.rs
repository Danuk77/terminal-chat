use anyhow::{Context, Result};
use futures::{SinkExt, StreamExt};
use prost::Message;
use sqlx::postgres::PgPoolOptions;
use tokio::{
    net::{
        TcpListener,
        tcp::{OwnedReadHalf, OwnedWriteHalf},
    },
    sync::mpsc,
};
use tokio_util::codec::{FramedRead, FramedWrite, LengthDelimitedCodec};

mod messages {
    include!(concat!(env!("OUT_DIR"), "/message.rs"));
}
mod auth {
    include!(concat!(env!("OUT_DIR"), "/auth.rs"));
}
mod user_details {
    include!(concat!(env!("OUT_DIR"), "/user_details.rs"));
}
mod authentication;
mod connected_clients_store;
mod global_message_handler;
mod migrations;
mod repositories;

use crate::repositories::{MessageRepository, UserRepository};
use crate::{global_message_handler::handle_global_message_channel, migrations::CONNECTION_STRING};
use authentication::client_authentication::authenticate_client;
use connected_clients_store::ConnectedClientsStore;
use messages::Msg;
use migrations::run_migrations;

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("0.0.0.0:3456").await.expect(
        "The specified port number is already used. Please specify a different port number",
    );

    run_migrations().await.unwrap();
    let connection_pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(CONNECTION_STRING)
        .await
        .unwrap();

    let user_repository = UserRepository::new(connection_pool.clone());
    let messages_repository = MessageRepository::new(connection_pool.clone());
    let connected_clients_store = ConnectedClientsStore::new();

    let (global_messages_tx, global_messages_rx) = mpsc::channel::<Msg>(100);

    let connected_clients_store_clone = connected_clients_store.clone();
    let message_repository_clone = messages_repository.clone();
    tokio::spawn(async move {
        handle_global_message_channel(
            global_messages_rx,
            connected_clients_store_clone,
            message_repository_clone,
        )
        .await;
    });

    loop {
        let connected_clients_store_clone = connected_clients_store.clone();
        let (stream, _) = listener
            .accept()
            .await
            .expect("Cannot receive any messages from the port.");
        let (local_message_sender, local_message_receiver) = mpsc::channel(32);
        let global_messages_tx_clone = global_messages_tx.clone();

        tokio::spawn(async move {
            let (read, write) = stream.into_split();

            let mut reader = FramedRead::new(read, LengthDelimitedCodec::new());
            let mut writer = FramedWrite::new(write, LengthDelimitedCodec::new());

            let user = match authenticate_client(&mut reader, &mut writer).await {
                Ok(authenticated_user) => authenticated_user,
                Err(error) => {
                    eprintln!("{:?}", error);
                    return;
                }
            };

            if let Err(error) = connected_clients_store_clone
                .add_new_client(user.user_id.clone(), local_message_sender)
            {
                eprintln!("{:?}", error);
                return;
            }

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

            connected_clients_store_clone.remove_client(user.user_id);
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
