use std::io;

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::{
    app::App,
    model::{AppAction, AppExit},
};

pub fn handle_key(app: &mut App, key: KeyEvent) -> io::Result<AppAction> {
    match key.code {
        KeyCode::Char('q') => return Ok(AppAction::Exit(AppExit::Quit)),
        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
            return Ok(AppAction::Exit(AppExit::Quit));
        }
        KeyCode::Up | KeyCode::Char('k') => app.move_up(),
        KeyCode::Down | KeyCode::Char('j') => app.move_down(),
        KeyCode::PageUp => app.page_up(app.viewport_rows),
        KeyCode::PageDown => app.page_down(app.viewport_rows),
        KeyCode::Home | KeyCode::Char('g') => app.jump_top(),
        KeyCode::End | KeyCode::Char('G') => app.jump_bottom(),
        KeyCode::Char('h') | KeyCode::Char('1') => app.select_left(),
        KeyCode::Char('l') | KeyCode::Char('2') => app.select_right(),
        KeyCode::Char('b') | KeyCode::Char('3') => app.select_both(),
        KeyCode::Char('n') => app.next_conflict(),
        KeyCode::Char('p') => app.prev_conflict(),
        KeyCode::Char('w') => {
            let saved = app.save_and_exit()?;
            return Ok(AppAction::Exit(saved));
        }
        _ => {}
    }

    Ok(AppAction::Continue)
}
