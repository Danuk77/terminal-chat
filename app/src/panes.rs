use ratatui::{Frame, crossterm::event::KeyEvent, layout::Rect};

pub mod chat;
pub mod controls;
pub mod settings;
pub mod users;

pub enum Pane {
    CHAT,
    USERS,
    SETTINGS,
}

pub trait ControllablePane {
    fn render(frame: &mut Frame, area: Rect);
    fn handle_events(event: KeyEvent);
}
