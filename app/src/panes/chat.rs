use ratatui::{
    Frame,
    crossterm::event::KeyEvent,
    layout::Rect,
    widgets::{Block, Borders, Paragraph},
};

use crate::{app::App, panes::ControllablePane};

struct ChatPane {
    app: Box<App>
}

impl ChatPane {
    pub fn new(app: Box<App>) -> ChatPane {
        ChatPane { app }
    }
}

impl ControllablePane for ChatPane {
    fn render(frame: &mut Frame, area: Rect) {
        frame.render_widget(
            Paragraph::new("chat").block(
                Block::new()
                    .borders(Borders::ALL)
                    .border_type(ratatui::widgets::BorderType::Rounded)
                    .title("Chat"),
            ),
            area,
        );
    }
    fn handle_events(event: KeyEvent) {}
}
