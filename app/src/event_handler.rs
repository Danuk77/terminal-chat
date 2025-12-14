use crate::panes::Pane;
use ratatui::crossterm::event::{self, Event, KeyCode, KeyEvent};
use std::sync::mpsc;

use crate::app::App;
use crate::panes;

pub fn poll_events(sender: mpsc::Sender<KeyEvent>) -> Result<(), Box<dyn std::error::Error>> {
    while let Event::Key(key) = event::read()? {
        if key.kind == event::KeyEventKind::Press {
            sender.send(key)?;
            // TODO: This should not break when in insert mode
            if key.code == KeyCode::Char('q') || key.code == KeyCode::Char('Q') {
                break;
            }
        }
    }
    Ok(())
}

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
