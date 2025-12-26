use sqlx::postgres::PgPoolOptions;
use tokio::{net::TcpListener, sync::mpsc};

mod messages {
    include!(concat!(env!("OUT_DIR"), "/message.rs"));
}
mod auth {
    include!(concat!(env!("OUT_DIR"), "/auth.rs"));
}
mod user_details {
    include!(concat!(env!("OUT_DIR"), "/user_details.rs"));
}
mod general {
    include!(concat!(env!("OUT_DIR"), "/general.rs"));
}
mod server_requests {
    include!(concat!(env!("OUT_DIR"), "/server_requests.rs"));
}
mod authentication;
mod connected_clients_store;
mod migrations;
mod repositories;
mod tasks;

use crate::migrations::CONNECTION_STRING;
use crate::repositories::{MessageRepository, UserRepository};
use crate::tasks::{spawn_client_handler_task, spawn_global_message_handler_task};
use connected_clients_store::ConnectedClientsStore;
use messages::Msg;
use migrations::run_migrations;

#[tokio::main]
async fn main() {
    let listener = TcpListener::bind("0.0.0.0:3456").await.expect(
        "The specified port number is already used. Please specify a different port number",
    );

    run_migrations().await.unwrap();
    let connection_pool = PgPoolOptions::new()
        .max_connections(10)
        .connect(CONNECTION_STRING)
        .await
        .unwrap();

    let user_repository = UserRepository::new(connection_pool.clone());
    let messages_repository = MessageRepository::new(connection_pool.clone());

    let connected_clients_store = ConnectedClientsStore::new();
    let (global_messages_tx, global_messages_rx) = mpsc::channel::<Msg>(100);
    let _ = spawn_global_message_handler_task(
        global_messages_rx,
        connected_clients_store.clone(),
        messages_repository,
    );

    loop {
        let (stream, _) = listener
            .accept()
            .await
            .expect("Cannot receive any messages from the port.");

        spawn_client_handler_task(
            stream,
            connected_clients_store.clone(),
            global_messages_tx.clone(),
            user_repository.clone()
        );
    }
}
