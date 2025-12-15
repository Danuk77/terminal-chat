use std::sync::mpsc;

use ratatui::{Terminal, crossterm::event::KeyEvent, prelude::Backend, style::Style};
use tui_textarea::TextArea;

use crate::{
    client::Client, event_handler::handle_events, panes::Pane, schemas::Msg, ui::render_ui,
};
use chrono;

pub struct App<'a> {
    pub selected_pane: Pane,
    insert_mode: bool,
    pub text_area: TextArea<'a>,
    // TODO: This needs to be substituted with a separate struct that has a database connection
    pub messages: Vec<Msg>,
    pub client: Client,
    user_id: u32,
}

impl<'a> App<'a> {
    pub fn new(tcp_client: Client) -> App<'a> {
        App {
            selected_pane: Pane::USERS,
            insert_mode: false,
            text_area: {
                let mut text_area = TextArea::default();
                text_area.set_cursor_line_style(Style::default());
                text_area
            },
            messages: Vec::new(),
            client: tcp_client,
            user_id: 1,
        }
    }

    pub fn get_user_id(self: &Self) -> u32 {
        self.user_id
    }

    pub fn toggle_insert_mode(&mut self) {
        self.insert_mode = !self.insert_mode;
    }

    pub fn get_insert_mode(self: &Self) -> bool {
        self.insert_mode
    }

    pub async fn send_new_message(self: &mut Self) {
        let new_message = self.text_area.lines().join(" ");
        let parsed_new_message = Msg {
            sender_id: 1,
            receiver_id: 2,
            content: new_message,
            timestamp: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        };
        self.messages.push(parsed_new_message.clone());
        self.client.send_message(parsed_new_message).await;

        self.text_area = TextArea::default();
        self.text_area.set_cursor_line_style(Style::default());
    }
}

pub async fn run_app<B: Backend>(
    terminal: &mut Terminal<B>,
    app: &mut App<'_>,
    mut events_queue: mpsc::Receiver<KeyEvent>,
) -> Result<(), String> {
    loop {
        terminal
            .draw(|frame| render_ui(frame, app))
            .map_err(|e| e.to_string())?;

        // NOTE: True denotes an exit event
        if let Ok(true) = handle_events(&mut events_queue, app).await {
            return Ok(());
        }
    }
}
