use futures::StreamExt;
use prost::{Message, bytes::BytesMut};
use tokio::{net::tcp::OwnedReadHalf, sync::mpsc, task::JoinHandle};
use tokio_util::codec::{FramedRead, LengthDelimitedCodec};

use crate::messages::Msg;

/// Spawns an asynchronous task that receives messages from the server.
/// Any new messages from other users are sent to a messages channel, and any other
/// events sent from the backend server is sent to an events channel
///
/// # Arguments
/// * `reader` – Framed reader for incoming network messages.
///
/// # Returns
/// A tuple containing:
/// - A [`JoinHandle`] for the spawned listener task.
/// - An [`mpsc::Receiver<Msg>`] for decoded user messages.
/// - An [`mpsc::Receiver<BytesMut>`] for non-message events or undecodable frames.
pub fn spawn_server_listener_task(
    mut reader: FramedRead<OwnedReadHalf, LengthDelimitedCodec>,
) -> (
    JoinHandle<()>,
    mpsc::Receiver<Msg>,
    mpsc::Receiver<BytesMut>,
) {
    let (event_sender, event_receiver) = mpsc::channel::<BytesMut>(100);
    let (message_sender, message_receiver) = mpsc::channel::<Msg>(100);

    let message_receiver_task = tokio::spawn(async move {
        while let Some(Ok(new_message)) = reader.next().await {
            if let Ok(msg) = Msg::decode(new_message.clone()) {
                if let Err(error) = message_sender.send(msg).await {
                    eprintln!("{:?}", error);
                }
            } else {
                if let Err(error) = event_sender.send(new_message).await {
                    eprintln!("{:?}", error);
                }
            }
        }
    });

    (message_receiver_task, message_receiver, event_receiver)
}
