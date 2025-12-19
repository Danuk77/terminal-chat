use sqlx::{Pool, Postgres};

pub struct MessagesRepository {
    connection_pool: Pool<Postgres>,
}

impl MessagesRepository {
    pub fn new(connection_pool: Pool<Postgres>) -> MessagesRepository {
        MessagesRepository {
            connection_pool: connection_pool,
        }
    }
}
