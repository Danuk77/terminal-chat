use std::error::Error;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::thread;

mod messages {
    include!(concat!(env!("OUT_DIR"), "/message.rs"));
}
mod auth {
    include!(concat!(env!("OUT_DIR"), "/auth.rs"));
}
mod general {
    include!(concat!(env!("OUT_DIR"), "/general.rs"));
}

mod app;
mod authentication;
mod client;
mod event_handler;
mod message_store;
mod panes;
mod parser;
mod tasks;
mod terminal;
mod ui;

use crate::app::App;
use crate::event_handler::spawn_input_thread;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let mut terminal = terminal::setup_terminal()?;
    let mut app = App::new().await?;

    let ((input_thread_close_flag, input_thread), input_receiver) = spawn_input_thread()?;
    app.run(&mut terminal, input_receiver).await?;

    input_thread_close_flag.store(true, Ordering::Relaxed);
    input_thread.join().unwrap();

    terminal::restore_terminal(terminal)?;

    Ok(())
}
