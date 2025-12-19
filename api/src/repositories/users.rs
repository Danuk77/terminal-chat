use sqlx::{Pool, Postgres};

pub struct UsersRepository {
    connection_pool: Pool<Postgres>,
}

impl UsersRepository {
    pub fn new(connection_pool: Pool<Postgres>) -> UsersRepository {
        UsersRepository {
            connection_pool: connection_pool,
        }
    }
}
