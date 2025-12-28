use tokio::sync::mpsc::Receiver;

use crate::{
    connected_clients_store::ConnectedClientsStore, messages::Msg, repositories::MessageRepository,
};

/// Spawns an asynchronous task that listens to a channel which receives all incomming messages
/// from clients. The received messages are then persisted in the database and transmitted to a
/// local message channel which sends that data to the relevant client (if the client is
/// online)
///
/// Errors are logged to stderr; the task exits gracefully.
///
/// # Arguments
/// * `global_message_receiver` - A receiver half of a channel that receives new messages from all
/// clients
/// * `connected_clients_store` - Shared store of connected clients
/// * `message_repository` - A repository used for storing messages in the database
pub fn spawn_global_message_handler_task(
    mut global_message_receiver: Receiver<Msg>,
    connected_clients_store: ConnectedClientsStore,
    message_repository: MessageRepository,
) {
    tokio::spawn(async move {
        while let Some(message) = global_message_receiver.recv().await {
            if let Err(err) = message_repository.store_message(message.clone()).await {
                eprintln!("failed to store message: {:?}", err);
                continue;
            }

            let Some(channel) = connected_clients_store
                .get_message_queue_for_connected_client(&message.receiver_id)
            else {
                continue;
            };

            if let Err(err) = channel.send(message).await {
                eprintln!("failed to send message: {:?}", err);
            }
        }
    });
}
