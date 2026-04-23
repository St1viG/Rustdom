use crossterm::event::{KeyCode, KeyEvent};

pub enum GameAction {
    Quit,
    Confirm,
    MoveUp,
    MoveDown,
    MoveLeft,
    MoveRight,
    SelectMove(u8),
    Parry,
    OpenMoves,
    Cancel,
}

pub fn map_key_event(key: KeyEvent) -> Option<GameAction> {
    match key.code {
        KeyCode::Char('q') => Some(GameAction::Quit),
        KeyCode::Enter => Some(GameAction::Confirm),
        KeyCode::Up | KeyCode::Char('w') => Some(GameAction::MoveUp),
        KeyCode::Down | KeyCode::Char('s') => Some(GameAction::MoveDown),
        KeyCode::Left | KeyCode::Char('a') => Some(GameAction::MoveLeft),
        KeyCode::Right | KeyCode::Char('d') => Some(GameAction::MoveRight),
        KeyCode::Char('1') => Some(GameAction::SelectMove(0)),
        KeyCode::Char('2') => Some(GameAction::SelectMove(1)),
        KeyCode::Char('3') => Some(GameAction::SelectMove(2)),
        KeyCode::Char('4') => Some(GameAction::SelectMove(3)),
        KeyCode::Char(' ') => Some(GameAction::Parry),
        KeyCode::Char('m') => Some(GameAction::OpenMoves),
        KeyCode::Esc => Some(GameAction::Cancel),
        _ => None,
    }
}
