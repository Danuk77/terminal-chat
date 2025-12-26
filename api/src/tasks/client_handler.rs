use anyhow::{Context, Result};
use futures::{SinkExt, StreamExt};
use prost::Message;
use tokio::{
    net::{
        TcpStream,
        tcp::{OwnedReadHalf, OwnedWriteHalf},
    },
    sync::mpsc::{self, Sender},
    task::JoinHandle,
};
use tokio_util::codec::{FramedRead, FramedWrite, LengthDelimitedCodec};

use crate::{
    authentication::client_authentication::authenticate_client,
    connected_clients_store::ConnectedClientsStore,
    general::ServerRemoteDisconnect,
    messages::Msg,
    repositories::UserRepository,
    server_requests::UsersRequest,
    tasks::{spawn_message_receiver_task, spawn_message_sender_task},
    user_details::Users,
};

/// Spawns a task that authenticates a client, registers it, and handles
/// bidirectional message flow.
///
/// Errors are logged to stderr; the task exits gracefully.
///
/// # Arguments
/// * `stream` - Accepted TCP connection
/// * `connected_clients_store` - Shared store of connected clients
/// * `global_message_tx` - Channel for forwarding received messages globally
///
/// # Returns
/// A JoinHandle for the spawned task
pub fn spawn_client_handler_task(
    stream: TcpStream,
    connected_clients_store: ConnectedClientsStore,
    global_message_tx: Sender<Msg>,
    user_repository: UserRepository,
) -> JoinHandle<()> {
    tokio::spawn(async move {
        let (read, write) = stream.into_split();

        let mut reader = FramedRead::new(read, LengthDelimitedCodec::new());
        let mut writer = FramedWrite::new(write, LengthDelimitedCodec::new());

        let (local_message_sender, local_message_receiver) = mpsc::channel(32);

        let user = match authenticate_client(&mut reader, &mut writer).await {
            Ok(user) => user,
            Err(err) => {
                eprintln!("{:?}", err);
                return;
            }
        };

        if let Err(error) = handle_users_request(&mut reader, &mut writer, user_repository).await {
            send_disconnection_signal_to_client(error, &mut writer).await;
            return;
        }

        let receiver_task = spawn_message_receiver_task(reader, global_message_tx);

        if let Err(err) =
            connected_clients_store.add_new_client(user.user_id.clone(), local_message_sender)
        {
            send_disconnection_signal_to_client(err, &mut writer).await;
            return;
        }

        let sender_task = spawn_message_sender_task(writer, local_message_receiver);

        // TODO: How should the errors be handled here?
        let _ = receiver_task.await;
        connected_clients_store.remove_client(user.user_id);
        let _ = sender_task.abort();
    })
}

async fn send_disconnection_signal_to_client(
    disconnection_error: anyhow::Error,
    writer: &mut FramedWrite<OwnedWriteHalf, LengthDelimitedCodec>,
) {
    eprintln!("{:?}", disconnection_error);
    let remote_diconnection_response = ServerRemoteDisconnect {
        reason: disconnection_error.to_string(),
    };
    let _ = writer
        .send(remote_diconnection_response.encode_to_vec().into())
        .await;
}

async fn handle_users_request(
    reader: &mut FramedRead<OwnedReadHalf, LengthDelimitedCodec>,
    writer: &mut FramedWrite<OwnedWriteHalf, LengthDelimitedCodec>,
    user_repository: UserRepository,
) -> Result<()> {
    let users_request = reader
        .next()
        .await
        .context("Did not receive users request from client")??;
    UsersRequest::decode(users_request)?;

    let users = Users {
        users: user_repository.list_all_users().await?,
    };
    writer.send(users.encode_to_vec().into()).await?;
    Ok(())
}
