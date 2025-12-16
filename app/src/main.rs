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

pub mod schemas {
    include!(concat!(env!("OUT_DIR"), "/schemas.rs"));
}
mod app;
mod client;
mod event_handler;
mod panes;
mod ui;

use crate::app::{App, run_app};
use crate::client::Client;
use crate::event_handler::poll_events;

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    terminal::enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, terminal::EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let (sender, receiver) = mpsc::channel();
    let client = Client::new("0.0.0.0:3456".to_string()).await?;
    let mut app = App::new(client);
    let should_ui_thread_close = Arc::new(AtomicBool::new(false));
    let should_ui_thread_close_clone = should_ui_thread_close.clone();
    let io_thread = thread::spawn(move || {
        let _ = poll_events(sender, should_ui_thread_close_clone.clone());
    });

    run_app(&mut terminal, &mut app, receiver).await?;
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
