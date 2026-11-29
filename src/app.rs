//! Interaction state, independent of terminal I/O and widget implementation.

use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

use crate::{
    physics::{
        attractor::Attractor,
        simulation::{MAX_TRAIL_LENGTH, Simulation},
    },
    render::{
        camera::{Camera, Projection},
        theme::{THEMES, Theme},
    },
};

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub enum Overlay {
    #[default]
    None,
    Help,
    Equations,
    Systems {
        cursor: usize,
    },
    Themes {
        cursor: usize,
    },
}

const TRAIL_INCREMENT: usize = 2_500;
const MIN_VISIBLE_TRAIL: usize = TRAIL_INCREMENT;

pub struct App {
    pub simulation: Simulation,
    pub camera: Camera,
    pub running: bool,
    pub paused: bool,
    pub auto_rotate: bool,
    pub steps_per_frame: usize,
    pub selected_parameter: usize,
    pub trail_length: usize,
    pub show_grid: bool,
    pub focus_mode: bool,
    pub auto_fit: bool,
    pub theme_index: usize,
    pub overlay: Overlay,
}

impl Default for App {
    fn default() -> Self {
        Self::with_system(Attractor::Lorenz, 0)
    }
}

impl App {
    pub fn with_system(attractor: Attractor, theme_index: usize) -> Self {
        let simulation = Simulation::seeded(attractor);
        let paused = simulation.unstable;
        Self {
            simulation,
            camera: Camera::with_pose(attractor.spec().camera),
            running: true,
            paused,
            auto_rotate: false,
            steps_per_frame: 20,
            selected_parameter: 0,
            trail_length: 7_500,
            show_grid: true,
            focus_mode: false,
            auto_fit: true,
            theme_index: theme_index % THEMES.len(),
            overlay: Overlay::None,
        }
    }

    pub fn visible_samples(&self) -> usize {
        self.simulation.trajectory.len().min(self.trail_length)
    }

    pub fn theme(&self) -> &'static Theme {
        &THEMES[self.theme_index]
    }

    pub fn select_system(&mut self, attractor: Attractor) {
        self.simulation = Simulation::seeded(attractor);
        self.selected_parameter = 0;
        self.reset_camera();
        self.paused = self.simulation.unstable;
    }

    pub fn update(&mut self) {
        if !self.paused {
            self.simulation.update(self.steps_per_frame);
            self.paused = self.simulation.unstable;
        }
        if self.auto_rotate {
            self.camera.rotate(0.006, 0.0);
        }
    }

    pub fn reset_camera(&mut self) {
        self.camera = Camera::with_pose(self.simulation.attractor.spec().camera);
    }

    pub fn handle_key(&mut self, key: KeyEvent) {
        let code = match key.code {
            KeyCode::Char(c) => KeyCode::Char(c.to_ascii_lowercase()),
            code => code,
        };
        let shifted = key.modifiers.contains(KeyModifiers::SHIFT)
            || matches!(key.code, KeyCode::Char(c) if c.is_ascii_uppercase());

        if code == KeyCode::Char('q')
            || (code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL))
        {
            self.running = false;
            return;
        }

        if self.overlay != Overlay::None {
            self.handle_overlay(code);
            return;
        }

        match code {
            KeyCode::Esc => self.running = false,
            KeyCode::Char(' ') if !self.simulation.unstable => self.paused = !self.paused,
            KeyCode::BackTab => self.select_system(self.simulation.attractor.previous()),
            KeyCode::Tab if shifted => self.select_system(self.simulation.attractor.previous()),
            KeyCode::Tab => self.select_system(self.simulation.attractor.next()),
            KeyCode::Char('s') => {
                self.overlay = Overlay::Systems {
                    cursor: self.simulation.attractor.index(),
                };
            }
            KeyCode::Char('l') => {
                self.overlay = Overlay::Themes {
                    cursor: self.theme_index,
                };
            }
            KeyCode::Char('h' | '?') => self.overlay = Overlay::Help,
            KeyCode::Char('e') => self.overlay = Overlay::Equations,
            KeyCode::Char('r') => {
                self.simulation.reset();
                self.paused = false;
            }
            KeyCode::Char('d') => {
                self.simulation.restore_parameters();
                self.paused = false;
            }
            KeyCode::Char('c') => self.reset_camera(),
            KeyCode::Char('a') => self.auto_rotate = !self.auto_rotate,
            KeyCode::Char('v') => {
                self.auto_rotate = false;
                self.camera.set_projection(
                    self.camera.projection.next(),
                    self.simulation.attractor.spec().camera,
                );
            }
            KeyCode::Char('1'..='4') => {
                let view = match code {
                    KeyCode::Char('2') => Projection::Xy,
                    KeyCode::Char('3') => Projection::Xz,
                    KeyCode::Char('4') => Projection::Yz,
                    _ => Projection::Orbit,
                };
                self.auto_rotate = false;
                self.camera
                    .set_projection(view, self.simulation.attractor.spec().camera);
            }
            KeyCode::Left => self.camera.rotate(-0.08, 0.0),
            KeyCode::Right => self.camera.rotate(0.08, 0.0),
            KeyCode::Up => self.camera.rotate(0.0, 0.08),
            KeyCode::Down => self.camera.rotate(0.0, -0.08),
            KeyCode::Char('+' | '=') => self.camera.zoom_in(),
            KeyCode::Char('-') => self.camera.zoom_out(),
            KeyCode::Char(']') => self.steps_per_frame = (self.steps_per_frame + 5).min(200),
            KeyCode::Char('[') => {
                self.steps_per_frame = self.steps_per_frame.saturating_sub(5).max(1)
            }
            KeyCode::Char('.') => {
                self.trail_length = (self.trail_length + TRAIL_INCREMENT).min(MAX_TRAIL_LENGTH);
            }
            KeyCode::Char(',') => {
                self.trail_length = self
                    .trail_length
                    .saturating_sub(TRAIL_INCREMENT)
                    .max(MIN_VISIBLE_TRAIL);
            }
            KeyCode::Char('p') => {
                let count = self.simulation.parameters.len();
                self.selected_parameter =
                    (self.selected_parameter + if shifted { count - 1 } else { 1 }) % count;
            }
            KeyCode::Char('j' | 'k') => {
                let direction = if code == KeyCode::Char('j') {
                    -1.0
                } else {
                    1.0
                };
                self.simulation
                    .adjust_parameter(self.selected_parameter, direction);
                self.paused = false;
            }
            KeyCode::Char('g') => self.show_grid = !self.show_grid,
            KeyCode::Char('f') => self.focus_mode = !self.focus_mode,
            KeyCode::Char('m') => self.auto_fit = !self.auto_fit,
            KeyCode::Char('t') => {
                let count = THEMES.len();
                self.theme_index = (self.theme_index + if shifted { count - 1 } else { 1 }) % count;
            }
            _ => {}
        }
    }

    fn handle_overlay(&mut self, code: KeyCode) {
        if code == KeyCode::Esc {
            self.overlay = Overlay::None;
            return;
        }

        match self.overlay {
            Overlay::Systems { cursor } => {
                if code == KeyCode::Enter {
                    self.select_system(Attractor::ALL[cursor]);
                    self.overlay = Overlay::None;
                } else {
                    self.overlay = Overlay::Systems {
                        cursor: picker_cursor(cursor, Attractor::ALL.len(), code),
                    };
                }
            }
            Overlay::Themes { cursor } => {
                if code == KeyCode::Enter {
                    self.theme_index = cursor;
                    self.overlay = Overlay::None;
                } else {
                    self.overlay = Overlay::Themes {
                        cursor: picker_cursor(cursor, THEMES.len(), code),
                    };
                }
            }
            Overlay::Help | Overlay::Equations
                if matches!(code, KeyCode::Enter | KeyCode::Char('h' | '?' | 'e')) =>
            {
                self.overlay = Overlay::None;
            }
            _ => {}
        }
    }
}

fn picker_cursor(cursor: usize, count: usize, code: KeyCode) -> usize {
    match code {
        KeyCode::Down | KeyCode::Char('j') => (cursor + 1) % count,
        KeyCode::Up | KeyCode::Char('k') => (cursor + count - 1) % count,
        KeyCode::Home => 0,
        KeyCode::End => count - 1,
        _ => cursor,
    }
}
