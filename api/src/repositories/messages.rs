use anyhow::Result;
use sqlx::{Pool, Postgres};

use crate::messages::Msg;

#[derive(Clone)]
pub struct MessageRepository {
    connection_pool: Pool<Postgres>,
}

impl MessageRepository {
    pub fn new(connection_pool: Pool<Postgres>) -> MessageRepository {
        MessageRepository {
            connection_pool: connection_pool,
        }
    }

    pub async fn store_message(&self, message: Msg) -> Result<()> {
        let mut transaction = self.connection_pool.begin().await?;
        sqlx::query!(
            "INSERT INTO messages 
            (message_id, sender_id, receiver_id, content, timestamp) 
            VALUES 
            ($1, $2, $3, $4, $5)",
            message.message_id,
            message.sender_id,
            message.receiver_id,
            message.content,
            message.timestamp
        )
        .execute(&mut *transaction)
        .await?;
        transaction.commit().await?;
        Ok(())
    }
}
