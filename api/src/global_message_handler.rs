use std::sync::Arc;

use dashmap::DashMap;
use tokio::sync::mpsc::{Receiver, Sender};

use crate::schemas::Msg;

// TODO: Add docstrings

pub async fn handle_global_message_channel(
    mut global_message_receiver: Receiver<Msg>,
    connected_clients_map: Arc<DashMap<u32, Sender<Msg>>>,
) {
    while let Some(message) = global_message_receiver.recv().await {
        match connected_clients_map.get(&message.receiver_id) {
            Some(channel) => {
                if let Err(error) = channel.value().send(message).await {
                    eprintln!("{:?}", error);
                }
            }
            None => eprintln!("The specified user is not online"),
        }
    }
}
