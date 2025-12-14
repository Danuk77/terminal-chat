use std::sync::mpsc;

use ratatui::{Terminal, crossterm::event::KeyEvent, prelude::Backend};
use tui_textarea::TextArea;

use crate::{event_handler::handle_events, panes::Pane, ui::render_ui};

pub struct App<'a> {
    pub selected_pane: Pane,
    insert_mode: bool,
    pub new_message_buffer: String,
    pub text_area: TextArea<'a>
}

impl<'a> App<'a> {
    pub fn new() -> App<'a> {
        App {
            selected_pane: Pane::USERS,
            insert_mode: false,
            new_message_buffer: "".to_string(),
            text_area: TextArea::default()
        }
    }
    pub fn toggle_insert_mode(&mut self) {
        self.insert_mode = !self.insert_mode;
        self.new_message_buffer = "".to_string()
    }

    pub fn get_insert_mode(self: &Self) -> bool {
        self.insert_mode
    }

    pub fn update_new_message_buffer(self: &mut Self, new_message: String) {
        self.new_message_buffer = new_message;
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
