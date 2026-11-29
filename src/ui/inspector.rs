//! System equations, editable parameters, numerical telemetry and view state.

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Paragraph, Wrap},
};

use crate::{
    app::App,
    physics::{attractor::Attractor, simulation::MAX_TRAIL_LENGTH},
};

use super::widgets::{formula_lines, metric, panel};

pub fn draw(frame: &mut Frame, area: Rect, app: &App) {
    let equation_height = if app.simulation.attractor == Attractor::Aizawa {
        7
    } else {
        6
    };
    let sections = Layout::vertical([
        Constraint::Length(equation_height),
        Constraint::Length(app.simulation.parameters.len() as u16 + 2),
        Constraint::Length(7),
        Constraint::Min(6),
    ])
    .split(area);

    equations(frame, sections[0], app);
    parameters(frame, sections[1], app);
    state(frame, sections[2], app);
    view(frame, sections[3], app);
}

fn equations(frame: &mut Frame, area: Rect, app: &App) {
    let theme = app.theme();
    frame.render_widget(
        Paragraph::new(formula_lines(app))
            .wrap(Wrap { trim: false })
            .block(panel(" 02 / EQUATIONS ", theme)),
        area,
    );
}

fn parameters(frame: &mut Frame, area: Rect, app: &App) {
    let theme = app.theme();
    let sim = &app.simulation;
    let block = panel(" 03 / PARAMETERS  [P/J/K] ", theme);
    let value_width = usize::from(block.inner(area).width.saturating_sub(7));

    let lines: Vec<_> = sim
        .attractor
        .parameters()
        .iter()
        .enumerate()
        .map(|(index, def)| {
            let selected = index == app.selected_parameter;
            let value = sim.parameters[index];
            let changed = (value - def.default).abs() > 1e-12;
            let text = format!(
                "{} {:<3} {:>width$.5} {}",
                if selected { "›" } else { " " },
                def.name,
                value,
                if changed { "*" } else { " " },
                width = value_width.saturating_sub(2),
            );
            let style = if selected {
                Style::default().fg(theme.accent).bg(theme.raised).bold()
            } else {
                Style::default().fg(theme.text)
            };
            Line::styled(text, style)
        })
        .collect();
    frame.render_widget(Paragraph::new(lines).block(block), area);
}

fn state(frame: &mut Frame, area: Rect, app: &App) {
    let theme = app.theme();
    let sim = &app.simulation;
    let lines = vec![
        metric(
            "x",
            format!("{:+.6}", sim.position.x),
            theme.trail[4],
            theme,
        ),
        metric("y", format!("{:+.6}", sim.position.y), theme.accent, theme),
        metric("z", format!("{:+.6}", sim.position.z), theme.text, theme),
        metric("Time", format!("{:.3}", sim.time), theme.text, theme),
        metric("Step", format!("{:.4} · RK4", sim.dt), theme.text, theme),
    ];
    frame.render_widget(
        Paragraph::new(lines).block(panel(" 04 / STATE VECTOR ", theme)),
        area,
    );
}

fn view(frame: &mut Frame, area: Rect, app: &App) {
    let theme = app.theme();
    let samples = app.visible_samples();
    let filled = (app.trail_length * 12 / MAX_TRAIL_LENGTH).min(12);
    let trail = Line::from(vec![
        Span::styled("Trail   ", Style::default().fg(theme.muted)),
        Span::styled("━".repeat(filled), Style::default().fg(theme.accent)),
        Span::styled("━".repeat(12 - filled), Style::default().fg(theme.border)),
        Span::styled(format!(" {samples}"), Style::default().fg(theme.text)),
    ]);

    let mut lines = vec![
        metric(
            "View",
            format!(
                "{} · {:.2}×",
                app.camera.projection.label(),
                app.camera.zoom
            ),
            theme.text,
            theme,
        ),
        metric(
            "Rate",
            format!("{} steps/frame", app.steps_per_frame),
            theme.accent,
            theme,
        ),
        Line::from(vec![
            Span::styled("Grid ", Style::default().fg(theme.muted)),
            Span::styled(
                if app.show_grid { "on" } else { "off" },
                Style::default().fg(theme.text),
            ),
            Span::styled("  Fit ", Style::default().fg(theme.muted)),
            Span::styled(
                if app.auto_fit { "auto" } else { "manual" },
                Style::default().fg(theme.text),
            ),
            Span::styled("  ", Style::default()),
            Span::styled(
                if app.auto_rotate { "↻" } else { "•" },
                Style::default().fg(theme.accent),
            ),
        ]),
        trail,
    ];
    let block = panel(" 05 / VIEW SETTINGS ", theme);
    let height = block.inner(area).height;
    if height >= 7 {
        lines.extend([
            metric(
                "Yaw",
                format!("{:.1}°", app.camera.yaw.to_degrees()),
                theme.text,
                theme,
            ),
            metric(
                "Pitch",
                format!("{:+.1}°", app.camera.pitch.to_degrees()),
                theme.text,
                theme,
            ),
            metric(
                "Rotate",
                if app.auto_rotate {
                    "Automatic"
                } else {
                    "Manual"
                },
                theme.text,
                theme,
            ),
        ]);
    }
    if height >= 10 {
        lines.extend([
            Line::raw(""),
            Line::styled("TRAIL WINDOW", Style::default().fg(theme.muted).bold()),
            Line::styled(", / .  Shorter / longer", Style::default().fg(theme.accent)),
        ]);
    }
    if height >= 12 {
        lines.extend([
            Line::styled("G  Toggle grid   M  Fit", Style::default().fg(theme.muted)),
            Line::styled("H  All commands", Style::default().fg(theme.muted)),
        ]);
    }
    frame.render_widget(Paragraph::new(lines).block(block), area);
}
