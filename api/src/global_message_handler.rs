use tokio::sync::mpsc::Receiver;

use crate::{
    connected_clients_store::ConnectedClientsStore, messages::Msg, repositories::MessageRepository,
};

// TODO: Add docstrings

pub async fn handle_global_message_channel(
    mut global_message_receiver: Receiver<Msg>,
    connected_clients_store: ConnectedClientsStore,
    message_repository: MessageRepository,
) {
    while let Some(message) = global_message_receiver.recv().await {
        if let Err(error) = message_repository.store_message(message.clone()).await {
            eprintln!("{:?}", error);
            continue;
        }

        if let Some(channel) =
            connected_clients_store.get_message_queue_for_connected_client(&message.receiver_id)
        {
            if let Err(error) = (*channel).send(message).await {
                eprintln!("{:?}", error);
            }
        }
    }
}
