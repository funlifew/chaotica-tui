use std::collections::HashSet;

use chaotica_tui::{
    app::{App, Overlay},
    physics::attractor::Attractor,
    render::{
        camera::Projection,
        theme::{THEMES, theme_by_slug},
    },
    ui,
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};
use ratatui::{Terminal, backend::TestBackend};

fn press(app: &mut App, key: KeyCode) {
    app.handle_key(KeyEvent::new(key, KeyModifiers::NONE));
}

fn screenshot(app: &App, width: u16, height: u16) -> String {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| ui::draw(frame, app)).unwrap();
    terminal
        .backend()
        .buffer()
        .content()
        .chunks(usize::from(width))
        .map(|row| row.iter().map(|cell| cell.symbol()).collect::<String>())
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn keyboard_can_select_and_cycle_all_systems() {
    let mut app = App::default();
    for system in Attractor::ALL {
        assert_eq!(app.simulation.attractor, system);
        press(&mut app, KeyCode::Tab);
    }
    assert_eq!(app.simulation.attractor, Attractor::Lorenz);
    press(&mut app, KeyCode::BackTab);
    assert_eq!(app.simulation.attractor, Attractor::SprottB);
    press(&mut app, KeyCode::Char('s'));
    press(&mut app, KeyCode::Home);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.simulation.attractor, Attractor::Rossler);
    assert_eq!(app.selected_parameter, 0);
    assert_eq!(app.overlay, Overlay::None);
}

#[test]
fn theme_picker_and_theme_cycle_cover_complete_palettes() {
    let mut app = App::default();
    let mut names = HashSet::new();
    for (index, theme) in THEMES.iter().enumerate() {
        assert_eq!(app.theme().slug, theme.slug);
        assert_eq!(theme_by_slug(theme.slug), Some(index));
        assert!(names.insert(theme.name));
        press(&mut app, KeyCode::Char('t'));
    }
    assert_eq!(app.theme_index, 0);
    app.handle_key(KeyEvent::new(KeyCode::Char('T'), KeyModifiers::SHIFT));
    assert_eq!(app.theme().name, "Paper");
    press(&mut app, KeyCode::Char('l'));
    press(&mut app, KeyCode::Home);
    press(&mut app, KeyCode::Down);
    press(&mut app, KeyCode::Enter);
    assert_eq!(app.theme().name, "Nebula");
}

#[test]
fn keyboard_pause_reset_view_and_modes() {
    let mut app = App::default();
    press(&mut app, KeyCode::Char(' '));
    let before = app.simulation.time;
    app.update();
    assert!(app.paused);
    assert_eq!(app.simulation.time, before);
    press(&mut app, KeyCode::Char('3'));
    assert_eq!(app.camera.projection, Projection::Xz);
    press(&mut app, KeyCode::Right);
    assert_eq!(app.camera.projection, Projection::Orbit);
    press(&mut app, KeyCode::Char('f'));
    press(&mut app, KeyCode::Char('g'));
    press(&mut app, KeyCode::Char('m'));
    assert!(app.focus_mode && !app.show_grid && !app.auto_fit);
    press(&mut app, KeyCode::Char('r'));
    assert!(!app.paused);
    assert_eq!(app.simulation.time, 0.0);
}

#[test]
fn all_systems_render_real_braille_and_inspector() {
    for system in Attractor::ALL {
        let mut app = App::with_system(system, system.index() % THEMES.len());
        app.show_grid = false;
        let image = screenshot(&app, 120, 40);
        assert!(image.contains(system.name()));
        assert!(image.contains("EQUATIONS"));
        assert!(image.contains("STATE VECTOR"));
        let dots = image
            .chars()
            .filter(|&c| ('\u{2801}'..='\u{28ff}').contains(&c))
            .count();
        assert!(dots > 50, "{} has no visible trail/grid", system.name());
    }
}

#[test]
fn every_palette_and_terminal_size_renders() {
    let mut app = App::with_system(Attractor::Aizawa, 0);
    for index in 0..THEMES.len() {
        app.theme_index = index;
        let mut terminal = Terminal::new(TestBackend::new(120, 40)).unwrap();
        terminal.draw(|frame| ui::draw(frame, &app)).unwrap();
        assert_eq!(
            terminal.backend().buffer()[(0, 0)].bg,
            app.theme().background
        );
    }
    for (width, height) in [(120, 40), (100, 35), (80, 24), (56, 20), (30, 8), (1, 1)] {
        let _ = screenshot(&app, width, height);
    }
}

#[test]
fn overlays_render_and_escape_closes_without_quitting() {
    let mut app = App::default();
    for (key, title) in [
        ('s', "SYSTEM LIBRARY"),
        ('l', "PALETTE STUDIO"),
        ('e', "EQUATION INSPECTOR"),
        ('h', "COMMAND REFERENCE"),
    ] {
        press(&mut app, KeyCode::Char(key));
        assert!(screenshot(&app, 120, 40).contains(title));
        assert!(screenshot(&app, 56, 20).contains(title));
        press(&mut app, KeyCode::Esc);
        assert_eq!(app.overlay, Overlay::None);
        assert!(app.running);
    }
    press(&mut app, KeyCode::Esc);
    assert!(!app.running);
}

#[test]
fn speed_and_parameter_controls_are_bounded() {
    let mut app = App::default();
    for _ in 0..100 {
        press(&mut app, KeyCode::Char(']'));
    }
    assert_eq!(app.steps_per_frame, 200);
    for _ in 0..100 {
        press(&mut app, KeyCode::Char('['));
    }
    assert_eq!(app.steps_per_frame, 1);
    for _ in 0..app.simulation.parameters.len() {
        press(&mut app, KeyCode::Char('p'));
    }
    assert_eq!(app.selected_parameter, 0);
    press(&mut app, KeyCode::Char('k'));
    assert!((app.simulation.parameters[0] - 10.5).abs() < 1e-12);
    press(&mut app, KeyCode::Char('d'));
    assert_eq!(
        app.simulation.parameters,
        Attractor::Lorenz.default_parameters()
    );
}

#[test]
fn trail_window_is_adjustable_and_history_remains_bounded() {
    let mut app = App::default();
    assert_eq!(app.visible_samples(), 7_500);
    for _ in 0..100 {
        press(&mut app, KeyCode::Char('.'));
    }
    assert_eq!(app.visible_samples(), 15_000);
    for _ in 0..100 {
        press(&mut app, KeyCode::Char(','));
    }
    assert_eq!(app.visible_samples(), 2_500);
    assert_eq!(app.simulation.trajectory.len(), 15_000);
}
