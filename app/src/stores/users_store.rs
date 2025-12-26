use anyhow::Result;
use prost::{Message, bytes::BytesMut};

use crate::user_details::{Identity, Users};

#[derive(Clone)]
pub struct UsersStore {
    pub store: Vec<Identity>,
}

impl UsersStore {
    pub fn new(users: BytesMut) -> Result<UsersStore> {
        let users = Users::decode(users)?.users;
        Ok(UsersStore { store: users })
    }

    pub fn get_all_users(&self) -> Vec<Identity> {
        self.store.clone()
    }

    pub fn set_users(&mut self, users: Vec<Identity>) {
        self.store = users;
    }
}
