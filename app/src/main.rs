use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::crossterm::event::{DisableMouseCapture, EnableMouseCapture};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal;
use std::error::Error;
use std::io;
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
mod ui;
mod tasks;

use crate::app::App;
use crate::event_handler::poll_events;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    let mut app = App::new().await?;
    terminal::enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, terminal::EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let (sender, receiver) = mpsc::channel();
    let should_ui_thread_close = Arc::new(AtomicBool::new(false));
    let should_ui_thread_close_clone = should_ui_thread_close.clone();
    let io_thread = thread::spawn(move || {
        let _ = poll_events(sender, should_ui_thread_close_clone.clone());
    });

    app.run(&mut terminal, receiver).await?;

    should_ui_thread_close.store(true, Ordering::Relaxed);
    io_thread.join().expect("Cannot safely stop io thread");

    terminal::disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        terminal::LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;
    Ok(())
}
