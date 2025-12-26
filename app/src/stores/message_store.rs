use anyhow::{Context, Result};
use r2d2::Pool;
use r2d2_sqlite::SqliteConnectionManager;
use rusqlite::params;

use crate::messages::Msg;

mod embedded {
    use refinery::embed_migrations;
    embed_migrations!("db/migrations");
}

#[derive(Clone)]
pub struct MessageStore {
    pub store: Pool<SqliteConnectionManager>,
}

impl MessageStore {
    pub fn new(connection_pool: Pool<SqliteConnectionManager>) -> MessageStore {
        MessageStore {
            store: connection_pool,
        }
    }

    pub fn insert_new_message(&self, new_message: Msg) -> Result<()> {
        let connection = self
            .store
            .get()
            .context("Could not get connection from connection pool")?;

        connection.execute(
            "INSERT INTO messages 
            (message_id, sender_id, receiver_id, content, timestamp) 
            VALUES (?, ?, ?, ?, ?)",
            params![
                &new_message.message_id,
                &new_message.sender_id,
                &new_message.receiver_id,
                &new_message.content,
                &new_message.timestamp,
            ],
        )?;

        Ok(())
    }

    // TODO: We probably should have a local cache instead of reading straight from the db
    pub fn get_messages_for_user(&self, user_id: String) -> Result<Vec<Msg>> {
        let connection = self
            .store
            .get()
            .context("Could not get connection from connection pool")?;

        let mut statement =
            connection.prepare("SELECT * FROM messages where sender_id=? or receiver_id=?")?;
        let messages = statement
            .query_map(params![user_id, user_id], |message| {
                Ok(Msg {
                    message_id: message.get(0)?,
                    sender_id: message.get(1)?,
                    receiver_id: message.get(2)?,
                    content: message.get(3)?,
                    timestamp: message.get(4)?,
                })
            })?
            .collect::<Result<Vec<Msg>, rusqlite::Error>>()?;

        Ok(messages)
    }
}
