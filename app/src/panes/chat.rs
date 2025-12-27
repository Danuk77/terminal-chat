use crate::{app::App, messages::Msg};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, Borders, List, ListItem},
};

const INSERT_BOX_X_PERCENTAGE: u16 = 50;
const INSERT_BOX_Y_PERCENTAGE: u16 = 10;

pub fn render(frame: &mut Frame, app: &mut App, area: Rect) {
    let current_user = app.get_currently_chatting_user();

    let messages = current_user
        .clone()
        .map(|user| app.get_messages_for_user(user.user_id).unwrap_or_default())
        .unwrap_or_default();

    let username = current_user.map(|u| u.user_name).unwrap_or_default();

    let items: Vec<ListItem> = messages
        .into_iter()
        .map(|msg| format_message(&msg, &username, app))
        .collect();

    let chat = List::new(items).block(
        Block::new()
            .borders(Borders::ALL)
            .border_type(ratatui::widgets::BorderType::Rounded)
            .border_style(Style::default().fg(Color::Green))
            .title("Chat"),
    );

    frame.render_widget(chat, area);

    if app.get_insert_mode() {
        render_insert_message_box(app, area, frame);
    }
}

fn format_message(message: &Msg, username: &str, app: &App) -> ListItem<'static> {
    let (color, sender) = if app.get_user_id() == message.sender_id {
        (Color::Cyan, "you")
    } else {
        (Color::Magenta, username)
    };

    ListItem::from(format!(
        "{} ({}): {}",
        sender, message.timestamp, message.content
    ))
    .style(color)
}

fn render_insert_message_box(app: &mut App, area: Rect, frame: &mut Frame) {
    let insert_box_vertical_layout = Layout::vertical([
        Constraint::Percentage((100 - INSERT_BOX_Y_PERCENTAGE) / 2),
        Constraint::Percentage(INSERT_BOX_Y_PERCENTAGE),
        Constraint::Percentage((100 - INSERT_BOX_Y_PERCENTAGE) / 2),
    ])
    .split(area);

    let insert_box_layout = Layout::horizontal([
        Constraint::Percentage((100 - INSERT_BOX_X_PERCENTAGE) / 2),
        Constraint::Percentage(INSERT_BOX_X_PERCENTAGE),
        Constraint::Percentage((100 - INSERT_BOX_X_PERCENTAGE) / 2),
    ])
    .split(insert_box_vertical_layout[1])[1];

    let _ = &app.text_area.set_block(
        Block::new()
            .borders(Borders::ALL)
            .border_style(Style::default().fg(Color::Blue))
            .title("Enter new message"),
    );

    frame.render_widget(&app.text_area, insert_box_layout);
}
