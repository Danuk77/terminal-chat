use futures::StreamExt;
use prost::Message;
use tokio::net::tcp::OwnedReadHalf;
use tokio::task::JoinHandle;
use tokio_util::codec::{FramedRead, LengthDelimitedCodec};

use crate::general::ServerRemoteDisconnect;
use crate::message_store::MessageStore;
use crate::messages::Msg;

/// Spawns an asynchronous task that receives messages from the server sent to the user by other
/// users
///
/// The task also checks for remote server disconnects, at which point it terminates.
///
/// # Arguments
/// * `reader` – Framed reader for incoming network messages.
/// * `message_store` – Store used to persist decoded messages.
///
/// # Returns
/// A [`JoinHandle`] for the spawned task.
pub fn spawn_message_receiver_task(
    mut reader: FramedRead<OwnedReadHalf, LengthDelimitedCodec>,
    message_store: MessageStore,
) -> JoinHandle<()> {
    tokio::spawn(async move {
        while let Some(Ok(new_message)) = reader.next().await {
            if let Ok(disconnect) = ServerRemoteDisconnect::decode(new_message.clone()) {
                eprintln!("{:?}", disconnect);
                break;
            }

            if let Ok(msg) = Msg::decode(new_message) {
                let _ = message_store.insert_new_message(msg);
            }
        }
    })
}
