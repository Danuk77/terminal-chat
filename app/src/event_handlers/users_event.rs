use crate::{stores::users_store::UsersStore, user_details::Users};

pub async fn handle_event(users: Users, users_store: &mut UsersStore) {
    for user in &users.users {
        println!("{:?}", user);
    }

    users_store.set_users(users.users);
}
