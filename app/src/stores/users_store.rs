use anyhow::Result;

use crate::user_details::Identity;

#[derive(Clone)]
pub struct UsersStore {
    pub store: Vec<Identity>,
}

impl UsersStore {
    pub fn new(users: Vec<Identity>) -> Result<UsersStore> {
        Ok(UsersStore { store: users })
    }

    pub fn get_all_users(&self) -> Vec<Identity> {
        self.store.clone()
    }

    pub fn set_users(&mut self, users: Vec<Identity>) {
        self.store = users;
    }

    pub fn get_next_user(&mut self, user: Identity) -> Option<Identity> {
        let users = self.get_all_users();
        let index_of_given_user = users.iter().position(|u| u.user_id == user.user_id)?;
        Some(users.get(index_of_given_user + 1).cloned()?)
    }

    pub fn get_previous_user(&mut self, user: Identity) -> Option<Identity> {
        let users = self.get_all_users();
        let index_of_given_user = users.iter().position(|u| u.user_id == user.user_id)?;
        Some(users.get(index_of_given_user - 1).cloned()?)
    }
}
