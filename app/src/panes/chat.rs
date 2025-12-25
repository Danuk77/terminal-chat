use crate::panes::Pane;
use crate::{app::App, messages::Msg};
use ratatui::{
    Frame,
    crossterm::event::{KeyCode, KeyEvent},
    layout::{Constraint, Layout, Rect},
    style::{Color, Style},
    widgets::{Block, Borders, List, ListItem},
};

const INSERT_BOX_X_PERCENTAGE: u16 = 50;
const INSERT_BOX_Y_PERCENTAGE: u16 = 10;

pub fn render(frame: &mut Frame, app: &mut App, area: Rect) {
    let mut border_color = Color::White;
    if let true = matches!(app.selected_pane, Pane::CHAT) {
        border_color = Color::Green;
    }

    // TODO: We need to render saying failed to load messages
    let messages_with_user = app
        .get_messages_for_user(app.get_user_id())
        .unwrap_or([].to_vec());

    let messages_to_render: Vec<ListItem> = messages_with_user
        .iter()
        .map(|message| format_message(message.clone(), &app))
        .collect();

    let chat = List::new(messages_to_render).block(
        Block::new()
            .borders(Borders::ALL)
            .border_type(ratatui::widgets::BorderType::Rounded)
            .border_style(Style::default().fg(border_color))
            .title("Chat"),
    );

    frame.render_widget(chat, area);

    if app.get_insert_mode() {
        render_insert_message_box(app, area, frame);
    }
}

fn format_message(message: Msg, app: &App) -> ListItem<'static> {
    let mut text_color = Color::Magenta;
    let mut sender_name = message.sender_id.to_string();
    if app.get_user_id() == message.sender_id {
        text_color = Color::Cyan;
        sender_name = "you".to_string();
    }

    ListItem::from(format!(
        "{} ({}): {}",
        sender_name, message.timestamp, message.content
    ))
    .style(text_color)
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

pub async fn handle_user_input(event: KeyEvent, app: &mut App<'_>) {
    match app.get_insert_mode() {
        true => {
            if event.code == KeyCode::Esc {
                app.toggle_insert_mode();
                return;
            }

            if event.code == KeyCode::Enter {
                if let Err(error) = app.send_new_message().await {
                    eprintln!("{:?}", error);
                }
                app.toggle_insert_mode();
                return;
            }

            app.text_area.input(event);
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
