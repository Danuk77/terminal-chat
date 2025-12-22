use std::result::Result::Ok;
use std::sync::mpsc;

use anyhow::{Context, Result};
use ratatui::{Terminal, crossterm::event::KeyEvent, prelude::Backend, style::Style};
use tui_textarea::TextArea;
use uuid;

use crate::message_store::MessageStore;
use crate::{
    client::Client, event_handler::handle_events, messages::Msg, panes::Pane, ui::render_ui,
};
use chrono;

pub struct App<'a> {
    pub selected_pane: Pane,
    insert_mode: bool,
    pub text_area: TextArea<'a>,
    pub messages: MessageStore,
    pub client: Client,
    user_id: i32,
}

impl<'a> App<'a> {
    pub async fn new() -> Result<App<'a>> {
        let message_store = MessageStore::new();
        let cloned_message_store = message_store.clone();
        let client = Client::new("0.0.0.0:3456".to_string(), cloned_message_store).await?;
        Ok(App {
            selected_pane: Pane::USERS,
            insert_mode: false,
            text_area: {
                let mut text_area = TextArea::default();
                text_area.set_cursor_line_style(Style::default());
                text_area
            },
            messages: message_store,
            user_id: 1,
            client,
        })
    }

    pub fn get_user_id(self: &Self) -> i32 {
        self.user_id
    }

    pub fn toggle_insert_mode(&mut self) {
        self.insert_mode = !self.insert_mode;
    }

    pub fn get_insert_mode(self: &Self) -> bool {
        self.insert_mode
    }

    pub fn get_messages_for_user(&self, user_id: i32) -> Result<Vec<Msg>> {
        Ok(self.messages.get_messages_for_user(user_id)?)
    }

    pub async fn send_new_message(self: &mut Self) -> Result<()> {
        let new_message = self.text_area.lines().join(" ");
        let parsed_new_message = Msg {
            message_id: uuid::Uuid::new_v4().to_string(),
            sender_id: 1,
            receiver_id: 1,
            content: new_message,
            timestamp: chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Secs, true),
        };
        self.messages
            .insert_new_message(parsed_new_message.clone())?;
        self.client
            .send_message(parsed_new_message)
            .await
            .context("Cannot send message to server")?;

        self.text_area = TextArea::default();
        self.text_area.set_cursor_line_style(Style::default());

        Ok(())
    }

    pub async fn run<B: Backend>(
        self: &mut Self,
        terminal: &mut Terminal<B>,
        mut events_queue: mpsc::Receiver<KeyEvent>,
    ) -> Result<(), String> {
        loop {
            terminal
                .draw(|frame| render_ui(frame, self))
                .map_err(|e| e.to_string())?;

            // NOTE: True denotes an exit event
            if let Ok(true) = handle_events(&mut events_queue, self).await {
                return Ok(());
            }
        }
    }
}
