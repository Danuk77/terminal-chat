use std::io::Stdout;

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
mod server_requests {
    include!(concat!(env!("OUT_DIR"), "/server_requests.rs"));
}

mod app;
mod authentication;
mod client;
mod connection_pool;
mod event_handlers;
mod migrations;
mod panes;
mod parser;
mod stores;
mod tasks;
mod terminal;
mod ui;
mod user_input_handler;

use anyhow::Result;
use ratatui::{Terminal, prelude::CrosstermBackend};

use crate::app::App;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut terminal = terminal::setup_terminal()?;
    let result = run_app(&mut terminal).await;
    terminal::restore_terminal(terminal)?;

    result?;
    Ok(())
}

async fn run_app(
    terminal: &mut Terminal<CrosstermBackend<Stdout>>,
) -> Result<(), Box<dyn std::error::Error>> {
    let mut app = App::new().await?;
    app.run(terminal).await?;
    Ok(())
}
