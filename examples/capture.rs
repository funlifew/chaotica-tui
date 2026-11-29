//! Export actual Ratatui TestBackend cells for reproducible documentation media.
//!
//! cargo run --release --locked --example capture -- target/media-capture
//! Optional arguments: a system slug, followed by a frame count (for previews).

use std::{
    env,
    f64::consts::TAU,
    fs::{self, File},
    io::{self, BufWriter, Write},
    path::Path,
};

use chaotica_tui::{
    app::{App, Overlay},
    physics::attractor::Attractor,
    render::theme::{THEMES, Theme},
    ui,
};
use ratatui::{
    Terminal,
    backend::TestBackend,
    style::{Color, Modifier},
};

const WIDTH: u16 = 136;
const HEIGHT: u16 = 44;
const FRAMES: u16 = 60; // 4 seconds at 15 fps.

fn rgb(color: Color, fallback: Color) -> [u8; 3] {
    match (color, fallback) {
        (Color::Rgb(r, g, b), _) | (_, Color::Rgb(r, g, b)) => [r, g, b],
        _ => [0, 0, 0],
    }
}

fn write_cells(
    out: &mut impl Write,
    terminal: &Terminal<TestBackend>,
    theme: &Theme,
) -> io::Result<()> {
    for cell in terminal.backend().buffer().content() {
        let symbol = cell.symbol().as_bytes();
        let len =
            u8::try_from(symbol.len()).map_err(|_| io::Error::other("cell symbol too long"))?;
        out.write_all(&rgb(cell.fg, theme.text))?;
        out.write_all(&rgb(cell.bg, theme.background))?;
        out.write_all(&[u8::from(cell.modifier.contains(Modifier::BOLD)), len])?;
        out.write_all(symbol)?;
    }
    Ok(())
}

fn capture(path: &Path, mut app: App, width: u16, height: u16, frames: u16) -> io::Result<()> {
    let mut terminal = Terminal::new(TestBackend::new(width, height))?;
    let mut out = BufWriter::new(File::create(path)?);
    out.write_all(b"CHAO1")?;
    for field in [width, height, frames] {
        out.write_all(&field.to_le_bytes())?;
    }

    for index in 0..frames {
        if index > 0 {
            // Sample the real simulation while continuously orbiting the camera.
            for _ in 0..4 {
                app.update();
            }
            app.camera.rotate(TAU / f64::from(frames), 0.0);
        }
        terminal.draw(|frame| ui::draw(frame, &app))?;
        write_cells(&mut out, &terminal, app.theme())?;
    }
    out.flush()?;
    println!("Captured {} ({frames} frames)", path.display());
    Ok(())
}

fn main() -> io::Result<()> {
    let mut args = env::args().skip(1);
    let destination = args.next().unwrap_or_else(|| "target/media-capture".into());
    let destination = Path::new(&destination);
    let selected = args.next();
    let frames = args
        .next()
        .map(|value| value.parse::<u16>())
        .transpose()
        .map_err(|_| io::Error::other("frame count must be a positive integer"))?
        .unwrap_or(FRAMES)
        .max(1);
    fs::create_dir_all(destination)?;

    let systems = if let Some(slug) = &selected {
        vec![Attractor::from_slug(slug).ok_or_else(|| io::Error::other("invalid system slug"))?]
    } else {
        Attractor::ALL.to_vec()
    };

    for system in systems {
        let spec = system.spec();
        let app = App::with_system(system, system.index() % THEMES.len());
        capture(
            &destination.join(format!("{}.chao", spec.slug)),
            app,
            WIDTH,
            HEIGHT,
            frames,
        )?;
    }

    if selected.is_none() {
        let app = App {
            overlay: Overlay::Systems {
                cursor: Attractor::Dadras.index(),
            },
            ..App::default()
        };
        capture(
            &destination.join("system-library.chao"),
            app,
            WIDTH,
            HEIGHT,
            1,
        )?;

        let mut app = App::with_system(Attractor::Rossler, 1);
        app.overlay = Overlay::Themes { cursor: 3 };
        capture(
            &destination.join("palette-studio.chao"),
            app,
            WIDTH,
            HEIGHT,
            1,
        )?;

        let mut app = App::with_system(Attractor::Aizawa, 3);
        app.overlay = Overlay::Equations;
        capture(
            &destination.join("equation-inspector.chao"),
            app,
            WIDTH,
            HEIGHT,
            1,
        )?;

        let app = App::with_system(Attractor::Thomas, 2);
        capture(&destination.join("compact.chao"), app, 80, 25, 1)?;
    }
    Ok(())
}
