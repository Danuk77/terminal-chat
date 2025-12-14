use crate::app::App;
use crate::panes::Pane;
use ratatui::{
    Frame,
    crossterm::event::{KeyCode, KeyEvent},
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, Borders},
};

pub fn render(frame: &mut Frame, app: &mut App, area: Rect) {
    let mut border_color = Color::White;
    if let true = matches!(app.selected_pane, Pane::CHAT) {
        border_color = Color::Green;
    }

    frame.render_widget(
        Block::new()
            .borders(Borders::ALL)
            .border_type(ratatui::widgets::BorderType::Rounded)
            .border_style(Style::default().fg(border_color))
            .title("Chat"),
        area,
    );

    if app.get_insert_mode() {
        render_insert_message_box(app, area, frame);
    }
}

fn render_insert_message_box(app: &mut App, area: Rect, frame: &mut Frame) {
    let insert_box_vertical_layout = Layout::vertical([
        Constraint::Percentage((100 - 30) / 2),
        Constraint::Percentage(30),
        Constraint::Percentage((100 - 30) / 2),
    ])
    .split(area);

    let insert_box_layout = Layout::horizontal([
        Constraint::Percentage((100 - 30) / 2),
        Constraint::Percentage(30),
        Constraint::Percentage((100 - 30) / 2),
    ])
    .split(insert_box_vertical_layout[1])[1];

    let _ = &app.text_area.set_block(
        Block::new()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Red))
            .title("Enter new message"),
    );

    frame.render_widget(&app.text_area, insert_box_layout);
}

pub fn handle_events(event: KeyEvent, app: &mut App) {
    match app.get_insert_mode() {
        true => {
            if event.code == KeyCode::Esc {
                app.toggle_insert_mode();
                return;
            }

            if event.code == KeyCode::Enter {
                app.update_new_message_buffer(app.text_area.lines().join(" "));
                app.toggle_insert_mode();
                return;
            }

            app.text_area.input(event);
            // TODO: Populate the insert buffer with the characters
            //app.update_new_message_buffer();
        }

        false => match event.code {
            KeyCode::Char('h') => {
                app.selected_pane = Pane::USERS;
            }
            KeyCode::Char('i') => {
                app.toggle_insert_mode();
            }
            _ => {}
        },
    }
}
