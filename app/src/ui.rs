use ratatui::{
    Frame,
    layout::{Constraint, Layout},
};

use crate::app::App;
use crate::panes;

pub fn render_chat_page(frame: &mut Frame, app: &mut App) {
    let config_and_chat = Layout::default()
        .direction(ratatui::layout::Direction::Horizontal)
        .constraints([Constraint::Ratio(1, 5), Constraint::Ratio(5, 1)])
        .split(frame.area());

    let users_and_settings = Layout::default()
        .direction(ratatui::layout::Direction::Vertical)
        .constraints([Constraint::Ratio(3, 1), Constraint::Ratio(1, 3)])
        .split(config_and_chat[0]);

    panes::chat::render(frame, app, config_and_chat[1]);
    panes::users::render(frame, app, users_and_settings[0]);
    panes::settings::render(frame, app, users_and_settings[1]);
}
