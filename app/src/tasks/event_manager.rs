use prost::Message;
use prost::bytes::BytesMut;
use tokio::sync::mpsc::Receiver;
use tokio::task::JoinHandle;

use crate::event_handlers::users_event;
use crate::events::{Event, event};
use crate::stores::users_store::UsersStore;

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
/// TODO: Needs fixing
pub fn spawn_event_manager(
    mut event_receiver: Receiver<BytesMut>,
    mut users_store: UsersStore,
) -> JoinHandle<()> {
    tokio::spawn(async move {
        while let Some(event) = event_receiver.recv().await {
            if let Ok(decoded_event) = Event::decode(event) {
                match decoded_event.event {
                    Some(event::Event::ServerDisconnect(server_remote_disconnect)) => {
                        println!("{:?}", server_remote_disconnect.reason);
                        break;
                    }
                    Some(event::Event::Users(users)) => {
                        users_event::handle_event(users, &mut users_store).await;
                    }
                    _ => {}
                }
            }
        }
    })
}
