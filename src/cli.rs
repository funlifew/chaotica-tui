//! Dependency-free command line interface and a headless release smoke test.

use std::{env, io};

use chaotica_tui::{
    app::App,
    physics::{attractor::Attractor, simulation::MAX_TRAIL_LENGTH},
    render::theme::{THEMES, theme_by_slug},
    ui,
};
use ratatui::{Terminal, backend::TestBackend};

use crate::terminal;

const HELP: &str = "CHAOTICA — a terminal studio for chaotic dynamical systems

Usage: chaotica-tui [--system <slug>] [--theme <slug>] [--paused]

Options:
  --system <slug>    Start with a particular dynamical system
  --theme <slug>     Choose a color palette
  --paused           Start with the simulation paused
  --list-systems     List available system slugs
  --list-themes      List available theme slugs
  --self-test        Exercise every system and theme without a terminal
  -V, --version      Print the version
  -h, --help         Show this guide

Inside the application, press H for all keyboard controls.
";

pub fn run() -> io::Result<()> {
    let mut args = env::args().skip(1);
    let mut system = Attractor::Lorenz;
    let mut theme = 0;
    let mut paused = false;
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--help" | "-h" => {
                print!("{HELP}");
                return Ok(());
            }
            "--version" | "-V" => {
                println!("chaotica-tui {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--list-systems" => {
                for system in Attractor::ALL {
                    println!("{:<16} {}", system.spec().slug, system.name());
                }
                return Ok(());
            }
            "--list-themes" => {
                for theme in THEMES {
                    println!("{:<12} {}", theme.slug, theme.name);
                }
                return Ok(());
            }
            "--self-test" => return self_test(),
            "--system" => {
                let value = args
                    .next()
                    .ok_or_else(|| invalid("--system requires a slug"))?;
                system = Attractor::from_slug(&value).ok_or_else(|| {
                    invalid(format!("unknown system '{value}'; use --list-systems"))
                })?;
            }
            "--theme" => {
                let value = args
                    .next()
                    .ok_or_else(|| invalid("--theme requires a slug"))?;
                theme = theme_by_slug(&value).ok_or_else(|| {
                    invalid(format!("unknown theme '{value}'; use --list-themes"))
                })?;
            }
            "--paused" => paused = true,
            _ => return Err(invalid(format!("unknown option '{arg}'; use --help"))),
        }
    }

    let mut app = App::with_system(system, theme);
    app.paused |= paused;
    terminal::run(app)
}

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidInput, message.into())
}

fn self_test() -> io::Result<()> {
    let mut terminal = Terminal::new(TestBackend::new(120, 40))?;
    for system in Attractor::ALL {
        let mut app = App::with_system(system, system.index() % THEMES.len());
        app.simulation.update(50_000);
        if app.simulation.unstable
            || !app.simulation.position.is_finite()
            || app.simulation.trajectory.len() != MAX_TRAIL_LENGTH
        {
            return Err(io::Error::other(format!(
                "{} failed the integration check",
                system.name()
            )));
        }
        terminal.draw(|frame| ui::draw(frame, &app))?;
        println!("OK   {:<16} RK4 + dashboard", system.name());
    }
    let mut app = App::default();
    for (index, _) in THEMES.iter().enumerate() {
        app.theme_index = index;
        terminal.draw(|frame| ui::draw(frame, &app))?;
    }
    println!(
        "Self-test passed: {} systems, {} themes.",
        Attractor::ALL.len(),
        THEMES.len()
    );
    Ok(())
}
