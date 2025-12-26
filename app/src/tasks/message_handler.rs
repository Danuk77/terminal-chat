use tokio::sync::mpsc;
use tokio::task::JoinHandle;

use crate::{messages::Msg, stores::message_store::MessageStore};

/// Spawns a message handler task that receives new messages from other users and stores them in
/// a MessageStore
///
/// # Arguments
/// * `message_receiver` – A Msg channel that receives new messages
/// * `message_store` – The message store to store the new messages in
///
/// # Returns
/// A tuple containing:
/// - A [`JoinHandle`] for the spawned listener task.
pub fn spawn_message_handler(
    mut message_receiver: mpsc::Receiver<Msg>,
    message_store: MessageStore,
) -> JoinHandle<()> {
    tokio::spawn(async move {
        while let Some(new_message) = message_receiver.recv().await {
            if let Err(error) = message_store.insert_new_message(new_message) {
                eprintln!(
                    "Error while inserting new message into message store: {:?}",
                    error
                );
            }
        }
    })
}
