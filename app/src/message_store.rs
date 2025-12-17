use std::sync::Arc;

use anyhow::Result;
use dashmap::DashMap;

use crate::schemas::Msg;

#[derive(Clone)]
pub struct MessageStore {
    store: Arc<DashMap<u32, Vec<Msg>>>,
}

impl MessageStore {
    pub fn new() -> MessageStore {
        MessageStore {
            store: Arc::new(DashMap::new()),
        }
    }

    pub fn insert_new_message(&self, user_id: u32, new_message: Msg) {
        self.store
            .entry(user_id)
            .or_insert_with(Vec::new)
            .push(new_message)
    }

    pub fn get_messages_for_user(&self, user_id: u32) -> Vec<Msg> {
        self.store
            .get(&user_id)
            .map(|m| m.clone())
            .unwrap_or_default()
    }
}
