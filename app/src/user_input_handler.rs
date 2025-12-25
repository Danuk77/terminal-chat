use crate::panes::Pane;
use anyhow::Result;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
use std::sync::{Arc, mpsc};
use std::thread::{self, JoinHandle};
use std::time::Duration;

use crate::app::App;
use crate::panes;

pub fn spawn_input_thread() -> Result<((Arc<AtomicBool>, JoinHandle<()>), Receiver<KeyEvent>)> {
    let (input_transmitter, input_receiver) = mpsc::channel();
    let should_ui_thread_close = Arc::new(AtomicBool::new(false));
    let should_ui_thread_close_clone = should_ui_thread_close.clone();

    let input_thread = thread::spawn(move || {
        while !should_ui_thread_close_clone.load(Ordering::Relaxed) {
            if let Ok(true) = event::poll(Duration::from_millis(100)) {
                if let Ok(Event::Key(key)) = event::read() {
                    if key.kind == event::KeyEventKind::Press {
                        let _ = input_transmitter.send(key);
                    }
                }
            }
        }
    });

    Ok(((should_ui_thread_close, input_thread), input_receiver))
}

pub async fn handle_user_input(
    app: &mut App<'_>,
) -> Result<bool, String> {
    match app.input_receiver.try_recv() {
        Ok(input) => handle_input(input, app).await,
        Err(mpsc::TryRecvError::Empty) => Ok(false),
        Err(mpsc::TryRecvError::Disconnected) => Err("Queue disconnected".to_string()),
    }
}

async fn handle_input(input: KeyEvent, app: &mut App<'_>) -> Result<bool, String> {
    if !app.get_insert_mode() && input.code == KeyCode::Char('q') {
        return Ok(true);
    }

    match app.selected_pane {
        Pane::CHAT => {
            panes::chat::handle_user_input(input, app).await;
        }
        Pane::USERS => {
            panes::users::handle_user_input(input, app).await;
        }
        Pane::SETTINGS => {
            panes::settings::handle_user_input(input, app).await;
        }
    }
    Ok(false)
}
