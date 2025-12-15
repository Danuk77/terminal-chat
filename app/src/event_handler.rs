use crate::panes::Pane;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, mpsc};
use std::time::Duration;

use crate::app::App;
use crate::panes;

pub fn poll_events(
    sender: mpsc::Sender<KeyEvent>,
    should_shutdown: Arc<AtomicBool>,
) -> Result<(), Box<dyn std::error::Error>> {
    while !should_shutdown.load(Ordering::Relaxed) {
        if event::poll(Duration::from_millis(100))? {
            if let Event::Key(key) = event::read()? {
                if key.kind == event::KeyEventKind::Press {
                    sender.send(key)?;
                }
            }
        }
    }
    Ok(())
}

pub async fn handle_events(
    events_queue: &mut mpsc::Receiver<KeyEvent>,
    app: &mut App<'_>,
) -> Result<bool, String> {
    match events_queue.try_recv() {
        Ok(event) => handle_event(event, app).await,
        Err(mpsc::TryRecvError::Empty) => Ok(false),
        Err(mpsc::TryRecvError::Disconnected) => Err("Queue disconnected".to_string()),
    }
}

async fn handle_event(event: KeyEvent, app: &mut App<'_>) -> Result<bool, String> {
    if !app.get_insert_mode() && event.code == KeyCode::Char('q') {
        return Ok(true);
    }

    match app.selected_pane {
        Pane::CHAT => {
            panes::chat::handle_events(event, app).await;
        }
        Pane::USERS => {
            panes::users::handle_events(event, app).await;
        }
        Pane::SETTINGS => {
            panes::settings::handle_events(event, app).await;
        }
    }
    Ok(false)
}
