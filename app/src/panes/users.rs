use ratatui::{
    Frame,
    crossterm::event::{KeyCode, KeyEvent},
    layout::Rect,
    style::{Color, Style},
    widgets::{Block, Borders, List, ListItem},
};

use crate::panes::Pane;
use crate::{app::App, user_details::Identity};

pub fn render(frame: &mut Frame, app: &App, area: Rect) {
    let mut border_color = Color::White;
    if let true = matches!(app.selected_pane, Pane::USERS) {
        border_color = Color::Green;
    }
    let users: Vec<ListItem> = app
        .users_store
        .get_all_users()
        .iter()
        .filter(|user| user.user_id != app.get_user_id())
        .map(|user| format_user(user.clone(), app))
        .collect();

    frame.render_widget(
        List::new(users).block(
            Block::new()
                .borders(Borders::ALL)
                .border_type(ratatui::widgets::BorderType::Rounded)
                .border_style(Style::default().fg(border_color))
                .title("Groups and users"),
        ),
        area,
    );
}

fn format_user(user: Identity, app: &App) -> ListItem<'static> {
    let mut style = Style::default().fg(Color::Green);

    if app
        .get_currently_chatting_user()
        .map(|currently_chatting_user| currently_chatting_user.user_id == user.user_id)
        .unwrap_or(false)
    {
        style = style.bg(Color::Blue);
    }

    ListItem::new(user.user_name.clone()).style(style)
}

pub async fn handle_user_input(event: KeyEvent, app: &mut App<'_>) {
    match event.code {
        KeyCode::Char('l') => {
            app.selected_pane = Pane::CHAT;
        }
        KeyCode::Char('j') => {
            app.selected_pane = Pane::SETTINGS;
        }
        KeyCode::Tab => {
            app.select_next_user_chat();
        }
        KeyCode::BackTab => {
            app.select_previous_user_chat();
        }
        _ => {}
    }
}
