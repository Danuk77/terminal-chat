use crate::panes::Pane;
use ratatui::crossterm::event::{KeyCode, KeyEvent};
use std::sync::mpsc;

use crate::app::App;
use crate::panes;

pub fn handle_events(
    events_queue: &mut mpsc::Receiver<KeyEvent>,
    app: &mut App,
) -> Result<bool, String> {
    match events_queue.try_recv() {
        Ok(event) => handle_event(event, app),
        Err(mpsc::TryRecvError::Empty) => Ok(false),
        Err(mpsc::TryRecvError::Disconnected) => Err("Queue disconnected".to_string()),
    }
}

fn handle_event(event: KeyEvent, app: &mut App) -> Result<bool, String> {
    if event.code == KeyCode::Char('q') || event.code == KeyCode::Char('Q') {
        return Ok(true);
    }

    match app.selected_pane {
        Pane::CHAT => {
            panes::chat::handle_events(event, app);
        }
        Pane::USERS => {
            panes::users::handle_events(event, app);
        }
        Pane::SETTINGS => {
            panes::settings::handle_events(event, app);
        }
    }
    Ok(false)
}
