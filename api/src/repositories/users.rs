use anyhow::Result;
use sqlx::{Pool, Postgres};

use crate::user_details::Identity;

#[derive(Clone)]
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

    pub async fn list_all_users(&self) -> Result<Vec<Identity>> {
        let users_record = sqlx::query!("SELECT * from users")
            .fetch_all(&self.connection_pool)
            .await?;

        let users: Vec<Identity> = users_record
            .into_iter()
            .map(|user| Identity {
                user_name: user.username,
                user_id: user.user_id,
            })
            .collect();

        Ok(users)
    }
}
