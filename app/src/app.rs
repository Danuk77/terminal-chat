use crate::panes::Pane;

pub struct App {
    pub selected_pane: Pane,
}

impl App {
    pub fn new() -> App {
        App {
            selected_pane: Pane::USERS,
        }
    }
}
