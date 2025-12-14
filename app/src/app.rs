use std::sync::mpsc;

use ratatui::{Terminal, crossterm::event::KeyEvent, prelude::Backend, style::Style};
use tui_textarea::TextArea;

use crate::{event_handler::handle_events, panes::Pane, ui::render_ui};

pub struct App<'a> {
    pub selected_pane: Pane,
    insert_mode: bool,
    pub text_area: TextArea<'a>,
    // TODO: This needs to be substituted with a separate struct that has a database connection
    pub messages: Vec<String>,
}

impl<'a> App<'a> {
    pub fn new() -> App<'a> {
        App {
            selected_pane: Pane::USERS,
            insert_mode: false,
            text_area: {
                let mut text_area = TextArea::default();
                text_area.set_cursor_line_style(Style::default());
                text_area
            },
            messages: ["This is the first message".to_string()].to_vec(),
        }
    }
    pub fn toggle_insert_mode(&mut self) {
        self.insert_mode = !self.insert_mode;
    }

    pub fn get_insert_mode(self: &Self) -> bool {
        self.insert_mode
    }

    pub fn send_new_message(self: &mut Self) {
        self.messages.push(self.text_area.lines().join(" "));
        self.text_area = TextArea::default();
        self.text_area.set_cursor_line_style(Style::default());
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
