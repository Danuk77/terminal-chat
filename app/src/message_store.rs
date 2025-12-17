extern crate r2d2;
extern crate r2d2_sqlite;
extern crate rusqlite;

use std::sync::Arc;

use dashmap::DashMap;
use r2d2::Pool;
use r2d2_sqlite::SqliteConnectionManager;

use crate::schemas::Msg;

#[derive(Clone)]
pub struct MessageStore {
    store: Pool<SqliteConnectionManager>,
}

impl MessageStore {
    // TODO: Run the migrations
    pub fn new() -> MessageStore {
        let connection_manager = SqliteConnectionManager::file("db/db.db");
        let connection_pool = r2d2::Pool::new(connection_manager)
            .expect("Could not create a database connection pool");

        MessageStore {
            store: connection_pool,
        }
    }

    // TODO: Fix
    pub fn insert_new_message(&self, user_id: u32, new_message: Msg) {
        //self.store
        //    .entry(user_id)
        //    .or_insert_with(Vec::new)
        //    .push(new_message)
    }

    // TODO: Fix
    pub fn get_messages_for_user(&self, user_id: u32) -> Vec<Msg> {
        [].to_vec()
        //self.store
        //    .get(&user_id)
        //    .map(|m| m.clone())
        //    .unwrap_or_default()
    }
}
