//! Crossterm input and reliable terminal setup/teardown.

use std::{
    io::{self, IsTerminal},
    time::{Duration, Instant},
};

use chaotica_tui::{app::App, ui};
use crossterm::event::{self, Event, KeyEventKind};
use ratatui::DefaultTerminal;

const FRAME_DURATION: Duration = Duration::from_millis(16);

pub fn run(mut app: App) -> io::Result<()> {
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return Err(io::Error::other(
            "an interactive terminal is required; try --help or --self-test",
        ));
    }
    let mut terminal = match ratatui::try_init() {
        Ok(terminal) => terminal,
        Err(error) => {
            let _ = ratatui::try_restore();
            return Err(error);
        }
    };
    let result = run_loop(&mut terminal, &mut app);

    // Always restore the cursor and terminal, even when input or drawing fails.
    let cursor = terminal.show_cursor();
    let restore = ratatui::try_restore();
    result.and(cursor).and(restore)
}

fn run_loop(terminal: &mut DefaultTerminal, app: &mut App) -> io::Result<()> {
    let mut last_frame = Instant::now();
    terminal.draw(|frame| ui::draw(frame, app))?;

    while app.running {
        let timeout = FRAME_DURATION.saturating_sub(last_frame.elapsed());
        let mut redraw = false;
        if event::poll(timeout)? {
            match event::read()? {
                Event::Key(key)
                    if matches!(key.kind, KeyEventKind::Press | KeyEventKind::Repeat) =>
                {
                    app.handle_key(key);
                    redraw = true;
                }
                Event::Resize(_, _) => redraw = true,
                _ => {}
            }
        }

        if !app.running {
            break;
        }
        if last_frame.elapsed() >= FRAME_DURATION {
            app.update();
            last_frame = Instant::now();
            redraw = true;
        }
        if redraw {
            terminal.draw(|frame| ui::draw(frame, app))?;
        }
    }
    Ok(())
}
