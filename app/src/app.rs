use clap::Parser;
use futures::StreamExt;
use prost::Message;
use std::result::Result::Ok;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
use std::thread;
use tokio::net::tcp::OwnedReadHalf;
use tokio::task;
use tokio_util::codec::{FramedRead, LengthDelimitedCodec};

use anyhow::{Context, Result, anyhow};
use ratatui::{Terminal, crossterm::event::KeyEvent, prelude::Backend, style::Style};
use tui_textarea::TextArea;
use uuid;

use crate::authentication::authenticate_user;
use crate::connection_pool::create_connection_pool;
use crate::migrations::run_migrations;
use crate::parser::Args;
use crate::stores::message_store::MessageStore;
use crate::stores::users_store::UsersStore;
use crate::tasks::{spawn_event_manager, spawn_message_handler, spawn_server_listener_task};
use crate::user_details::{Identity, Users};
use crate::user_input_handler::spawn_input_thread;
use crate::{
    client::Client, messages::Msg, panes::Pane, ui::render_chat_page,
    user_input_handler::handle_user_input,
};
use chrono;

pub struct App<'a> {
    insert_mode: bool,
    user_id: String,
    currently_chatting_user: Option<Identity>,
    pub selected_pane: Pane,
    pub text_area: TextArea<'a>,
    pub client: Client,

    pub messages: MessageStore,
    pub users_store: UsersStore,

    pub server_listener: task::JoinHandle<()>,
    pub message_handler: task::JoinHandle<()>,
    pub event_manager: task::JoinHandle<()>,

    pub input_thread: Option<thread::JoinHandle<()>>,
    pub input_receiver: Receiver<KeyEvent>,
    pub input_thread_close_flag: Arc<AtomicBool>,
}

impl<'a> App<'a> {
    pub async fn new() -> Result<App<'a>> {
        let cli_arguments = Args::parse();
        let token = authenticate_user(cli_arguments.username, cli_arguments.password).await?;
        let user_id = token.get_claims()?.claims.sub;

        let db_location = format!("db/{}", user_id.clone());
        run_migrations(&db_location)?;
        let connection_pool = create_connection_pool(&db_location);

        let (input_close_flag, input_thread, input_receiver) = spawn_input_thread()?;

        let (mut client, mut reader) =
            Client::new(cli_arguments.server_address, token.access_token).await?;

        let users_store =
            Self::load_initial_users(&mut client, &mut reader, user_id.clone()).await?;
        let currently_chatting_user = users_store.get_all_users().first().cloned();

        let (server_listener, message_receiver, event_receiver) =
            spawn_server_listener_task(reader);

        let message_store = MessageStore::new(connection_pool);
        let message_handler = spawn_message_handler(message_receiver, message_store.clone());
        let event_manager = spawn_event_manager(event_receiver, users_store.clone());

        Ok(App {
            selected_pane: Pane::USERS,
            insert_mode: false,
            text_area: Self::create_text_area(),
            messages: message_store,
            user_id,
            client,
            server_listener,
            message_handler,
            event_manager,
            input_thread: Some(input_thread),
            input_receiver,
            input_thread_close_flag: input_close_flag,
            users_store,
            currently_chatting_user: currently_chatting_user,
        })
    }

    async fn load_initial_users(
        client: &mut Client,
        reader: &mut FramedRead<OwnedReadHalf, LengthDelimitedCodec>,
        client_user_id: String,
    ) -> Result<UsersStore> {
        client.request_users().await?;

        let users_data = reader
            .next()
            .await
            .ok_or_else(|| anyhow!("Connection closed before receiving users"))??;
        let users = Users::decode(users_data)?;
        let users: Vec<Identity> = users
            .users
            .iter()
            .filter(|user| user.user_id != client_user_id)
            .cloned()
            .collect();

        UsersStore::new(users)
    }

    fn create_text_area() -> TextArea<'a> {
        let mut text_area = TextArea::default();
        text_area.set_cursor_line_style(Style::default());
        text_area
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

    pub fn get_currently_chatting_user(&self) -> Option<Identity> {
        self.currently_chatting_user.clone()
    }

    pub fn select_next_user_chat(&mut self) -> Option<()> {
        let next_user = self
            .users_store
            .get_next_user(self.currently_chatting_user.clone()?)
            .clone()?;

        self.currently_chatting_user = Some(next_user);
        Some(())
    }
    pub fn select_previous_user_chat(&mut self) -> Option<()> {
        let next_user = self
            .users_store
            .get_previous_user(self.currently_chatting_user.clone()?)
            .clone()?;

        self.currently_chatting_user = Some(next_user);
        Some(())
    }

    pub async fn send_new_message(self: &mut Self) -> Result<()> {
        let currently_chatting_user = self
            .currently_chatting_user
            .clone()
            .context("No user selected for chat")?;
        let new_message = self.text_area.lines().join(" ");
        let parsed_new_message = Msg {
            message_id: uuid::Uuid::new_v4().to_string(),
            sender_id: self.user_id.to_string(),
            receiver_id: currently_chatting_user.user_id,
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
    ) -> Result<(), String> {
        loop {
            terminal
                .draw(|frame| render_chat_page(frame, self))
                .map_err(|e| e.to_string())?;

            // NOTE: True denotes an exit event
            if let Ok(true) = handle_user_input(self).await {
                break;
            }

            // NOTE: This happens when the server issues a remote connection close message
            if self.event_manager.is_finished() {
                break;
            }
        }

        self.close();
        Ok(())
    }

    fn close(&mut self) {
        self.input_thread_close_flag.store(true, Ordering::Relaxed);
        self.input_thread
            .take()
            .expect("The input thread is already dropped. This should not happen")
            .join()
            .expect("Cannot join the input thread");
        self.server_listener.abort();
        self.message_handler.abort();
        self.event_manager.abort();
    }
}
