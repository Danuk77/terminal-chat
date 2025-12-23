use std::sync::Arc;

use anyhow::{Result, anyhow};
use dashmap::{DashMap, mapref::one::Ref};
use tokio::sync::mpsc::Sender;

use crate::messages::Msg;

#[derive(Clone)]
pub struct ConnectedClientsStore {
    clients: Arc<DashMap<String, Sender<Msg>>>,
}

impl ConnectedClientsStore {
    pub fn new() -> ConnectedClientsStore {
        ConnectedClientsStore {
            clients: Arc::new(DashMap::new()),
        }
    }

    pub fn add_new_client(&self, user_id: String, sender_channel: Sender<Msg>) -> Result<()> {
        if self.clients.contains_key(&user_id) {
            return Err(anyhow!("The user is already connected to the server"));
        }
        self.clients.insert(user_id, sender_channel);
        Ok(())
    }

    pub fn remove_client(&self, user_id: String) {
        if let None = self.clients.remove(&user_id) {
            println!(
                "Attempt to remove connected user {:?} failed. They are not connected to the server",
                user_id
            );
        }
    }

    pub fn get_message_queue_for_connected_client(
        &self,
        user_id: &String,
    ) -> Option<Ref<'_, String, Sender<Msg>>> {
        self.clients.get(user_id)
    }
}
