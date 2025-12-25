use std::error::Error;
use std::sync::atomic::Ordering;

mod messages {
    include!(concat!(env!("OUT_DIR"), "/message.rs"));
}
mod auth {
    include!(concat!(env!("OUT_DIR"), "/auth.rs"));
}
mod general {
    include!(concat!(env!("OUT_DIR"), "/general.rs"));
}
mod user_details {
    include!(concat!(env!("OUT_DIR"), "/user_details.rs"));
}
mod events {
    include!(concat!(env!("OUT_DIR"), "/events.rs"));
}

mod app;
mod authentication;
mod client;
mod event_handlers;
mod message_store;
mod panes;
mod parser;
mod tasks;
mod terminal;
mod ui;
mod user_input_handler;

use crate::app::App;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let mut terminal = terminal::setup_terminal()?;
    let mut app = App::new().await?;
    app.run(&mut terminal).await?;
    terminal::restore_terminal(terminal)?;
    Ok(())
}
