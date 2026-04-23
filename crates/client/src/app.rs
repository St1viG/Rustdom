pub enum Screen {
    MainMenu,
    Map,
    MoveManagement,
    Battle,
    PostBattle,
    Victory,
}

pub struct App {
    pub screen: Screen,
    pub should_quit: bool,
}

impl App {
    pub fn new() -> Self {
        Self {
            screen: Screen::MainMenu,
            should_quit: false,
        }
    }
}
