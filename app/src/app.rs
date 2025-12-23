use clap::Parser;
use std::result::Result::Ok;
use std::sync::mpsc;

use anyhow::{Context, Result};
use ratatui::{Terminal, crossterm::event::KeyEvent, prelude::Backend, style::Style};
use tui_textarea::TextArea;
use uuid;

use crate::authentication::authenticate_user;
use crate::message_store::MessageStore;
use crate::parser::Args;
use crate::{
    client::Client, event_handler::handle_events, messages::Msg, panes::Pane, ui::render_chat_page,
};
use chrono;

pub struct App<'a> {
    pub selected_pane: Pane,
    insert_mode: bool,
    pub text_area: TextArea<'a>,
    pub messages: MessageStore,
    pub client: Client,
    user_id: String,
}

impl<'a> App<'a> {
    pub async fn new() -> Result<App<'a>> {
        let cli_arguments = Args::parse();
        let token = authenticate_user(cli_arguments.username, cli_arguments.password).await?;
        let message_store = MessageStore::new();
        let cloned_message_store = message_store.clone();
        let client = Client::new(
            "0.0.0.0:3456".to_string(),
            cloned_message_store,
            token.access_token,
        )
        .await?;
        Ok(App {
            selected_pane: Pane::USERS,
            insert_mode: false,
            text_area: {
                let mut text_area = TextArea::default();
                text_area.set_cursor_line_style(Style::default());
                text_area
            },
            messages: message_store,
            user_id: "a".to_string(),
            client,
        })
    }

    pub fn get_user_id(self: &Self) -> String {
        self.user_id.clone()
    }

    pub fn toggle_insert_mode(&mut self) {
        self.insert_mode = !self.insert_mode;
    }

    pub fn get_insert_mode(self: &Self) -> bool {
        self.insert_mode
    }

    pub fn get_messages_for_user(&self, user_id: String) -> Result<Vec<Msg>> {
        Ok(self.messages.get_messages_for_user(user_id)?)
    }

    pub async fn send_new_message(self: &mut Self) -> Result<()> {
        let new_message = self.text_area.lines().join(" ");
        let parsed_new_message = Msg {
            message_id: uuid::Uuid::new_v4().to_string(),
            sender_id: self.user_id.to_string(),
            receiver_id: "2".to_string(),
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
                .draw(|frame| render_chat_page(frame, self))
                .map_err(|e| e.to_string())?;

            // NOTE: True denotes an exit event
            if let Ok(true) = handle_events(&mut events_queue, self).await {
                return Ok(());
            }
        }
    }
}
