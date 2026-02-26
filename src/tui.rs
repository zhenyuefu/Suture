use std::{
    io::{self, Stdout},
    time::Duration,
};

use crossterm::{
    event::{self, Event, KeyEventKind},
    execute,
    terminal::{EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode},
};
use ratatui::prelude::*;

use crate::{
    app::App,
    model::{AppAction, AppExit},
    ui::{draw, handle_key},
};

pub fn run_tui(app: &mut App) -> io::Result<AppExit> {
    enable_raw_mode()?;

    let mut stdout = io::stdout();
    if let Err(err) = execute!(stdout, EnterAlternateScreen) {
        let _ = disable_raw_mode();
        return Err(err);
    }

    let backend = CrosstermBackend::new(stdout);
    let mut terminal: Terminal<CrosstermBackend<Stdout>> = match Terminal::new(backend) {
        Ok(terminal) => terminal,
        Err(err) => {
            let _ = disable_raw_mode();
            let mut restore_stdout = io::stdout();
            let _ = execute!(restore_stdout, LeaveAlternateScreen);
            return Err(err);
        }
    };

    let run_result: io::Result<AppExit> = (|| {
        loop {
            terminal.draw(|frame| draw(frame, app))?;

            if event::poll(Duration::from_millis(120))? {
                if let Event::Key(key) = event::read()? {
                    if key.kind != KeyEventKind::Press {
                        continue;
                    }

                    match handle_key(app, key)? {
                        AppAction::Continue => {}
                        AppAction::Exit(reason) => return Ok(reason),
                    }
                }
            }
        }
    })();

    let restore_result: io::Result<()> = (|| {
        disable_raw_mode()?;
        execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
        terminal.show_cursor()?;
        Ok(())
    })();

    match (run_result, restore_result) {
        (Ok(reason), Ok(())) => Ok(reason),
        (Err(err), _) => Err(err),
        (Ok(_), Err(err)) => Err(err),
    }
}
