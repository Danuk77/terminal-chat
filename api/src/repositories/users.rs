use anyhow::Result;
use sqlx::{Pool, Postgres};

use crate::user_details::Identity;

pub struct UserRepository {
    connection_pool: Pool<Postgres>,
}

impl UserRepository {
    pub fn new(connection_pool: Pool<Postgres>) -> UserRepository {
        UserRepository {
            connection_pool: connection_pool,
        }
    }

    pub async fn get_user_details(&self, user_id: String) -> Result<Identity> {
        let user = sqlx::query!("SELECT * from users WHERE user_id = $1", user_id)
            .fetch_one(&self.connection_pool)
            .await?;

        Ok(Identity {
            user_id: user.user_id,
            user_name: user.username,
        })
    }
}
