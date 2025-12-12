use std::sync::mpsc;

use ratatui::{Terminal, crossterm::event::KeyEvent, prelude::Backend};

use crate::{event_handler::handle_events, panes::Pane, ui::render_ui};

pub struct App {
    pub selected_pane: Pane,
}

impl App {
    pub fn new() -> App {
        App {
            selected_pane: Pane::USERS,
        }
    }
}

pub fn run_app<B: Backend>(
    terminal: &mut Terminal<B>,
    app: &mut App,
    mut events_queue: mpsc::Receiver<KeyEvent>,
) -> Result<(), String> {
    loop {
        terminal
            .draw(|frame| render_ui(frame, app))
            .map_err(|e| e.to_string())?;

        // NOTE: True denotes an exit event
        if let Ok(true) = handle_events(&mut events_queue, app) {
            return Ok(());
        }
    }
}
