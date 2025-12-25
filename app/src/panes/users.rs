use ratatui::{
    Frame,
    crossterm::event::{KeyCode, KeyEvent},
    layout::Rect,
    style::{Color, Style},
    widgets::{Block, Borders},
};

use crate::app::App;
use crate::panes::Pane;

pub fn render(frame: &mut Frame, app: &App, area: Rect) {
    let mut border_color = Color::White;
    if let true = matches!(app.selected_pane, Pane::USERS) {
        border_color = Color::Green;
    }

    frame.render_widget(
        Block::new()
            .borders(Borders::ALL)
            .border_type(ratatui::widgets::BorderType::Rounded)
            .border_style(Style::default().fg(border_color))
            .title("Groups and users"),
        area,
    );
}

pub async fn handle_user_input(event: KeyEvent, app: &mut App<'_>) {
    match event.code {
        KeyCode::Char('l') => {
            app.selected_pane = Pane::CHAT;
        }
        KeyCode::Char('j') => {
            app.selected_pane = Pane::SETTINGS;
        }
        _ => {}
    }
}
