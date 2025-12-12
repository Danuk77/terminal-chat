use ratatui::Terminal;
use ratatui::backend::{Backend, CrosstermBackend};
use ratatui::crossterm::event::{
    self, DisableMouseCapture, EnableMouseCapture, Event, KeyCode, KeyEvent,
};
use ratatui::crossterm::execute;
use ratatui::crossterm::terminal;
use std::error::Error;
use std::io;
use std::sync::mpsc;
use std::thread;

mod app;
mod event_handler;
mod panes;
mod ui;

use crate::app::App;
use crate::event_handler::handle_events;
use crate::ui::render_ui;

fn main() -> Result<(), Box<dyn Error>> {
    terminal::enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, terminal::EnterAlternateScreen, EnableMouseCapture)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let mut app = App::new();
    let (sender, receiver) = mpsc::channel();
    let io_thread = thread::spawn(move || {
        let _ = poll_events(sender);
    });
    run_app(&mut terminal, &mut app, receiver)?;
    io_thread.join().expect("Cannot safely stop io thread");
    terminal::disable_raw_mode()?;
    execute!(
        terminal.backend_mut(),
        terminal::LeaveAlternateScreen,
        DisableMouseCapture
    )?;
    terminal.show_cursor()?;
    Ok(())
}

fn run_app<B: Backend>(
    terminal: &mut Terminal<B>,
    app: &mut App,
    mut events_queue: mpsc::Receiver<KeyEvent>,
) -> Result<(), String> {
    loop {
        terminal
            .draw(|frame| render_ui(frame, app))
            .map_err(|e| e.to_string())?;

        // NOTE: True denotes an exit event
        if let Ok(true) = handle_events(&mut events_queue, app) {
            return Ok(());
        }
    }
}

fn poll_events(sender: mpsc::Sender<KeyEvent>) -> Result<(), Box<dyn std::error::Error>> {
    while let Event::Key(key) = event::read()? {
        if key.kind == event::KeyEventKind::Press {
            sender.send(key)?;
            if key.code == KeyCode::Char('q') || key.code == KeyCode::Char('Q') {
                break;
            }
        }
    }
    Ok(())
}
