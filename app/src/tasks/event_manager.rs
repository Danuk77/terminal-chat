use prost::Message;
use prost::bytes::BytesMut;
use tokio::sync::mpsc::Receiver;
use tokio::task::JoinHandle;

use crate::events::{Event, event};

/// Spawns a centralised event handler that handles all events in the application (Includes server
/// emitted events and client side events)
///
/// # Arguments
/// * `message_receiver` – A Msg channel that receives new messages
/// * `message_store` – The message store to store the new messages in
///
/// # Returns
/// A tuple containing:
/// - A [`JoinHandle`] for the spawned listener task.
pub fn spawn_event_manager(mut event_receiver: Receiver<BytesMut>) -> JoinHandle<()> {
    tokio::spawn(async move {
        while let Some(event) = event_receiver.recv().await {
            if let Ok(decoded_event) = Event::decode(event) {
                match decoded_event.event {
                    Some(event::Event::ServerDisconnect(server_remote_disconnect)) => {
                        break;
                    }
                    Some(event::Event::Users(users)) => {}
                    Some(event::Event::IdentityRequestError(identity_request_error)) => {}
                    _ => {}
                }
            }
        }
    })
}
