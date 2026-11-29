//! Small, consistently styled dashboard components.

use ratatui::{
    style::{Color, Style, Stylize},
    text::{Line, Span},
    widgets::{Block, BorderType, Borders, Padding},
};

use crate::{app::App, render::theme::Theme};

pub fn panel<'a>(title: impl Into<Line<'a>>, theme: &Theme) -> Block<'a> {
    Block::default()
        .title(title)
        .borders(Borders::ALL)
        .border_type(BorderType::Rounded)
        .border_style(Style::default().fg(theme.border))
        .title_style(Style::default().fg(theme.accent).bold())
        .style(Style::default().fg(theme.text).bg(theme.surface))
        .padding(Padding::horizontal(1))
}

pub fn status(app: &App) -> (&'static str, Color) {
    let theme = app.theme();
    if app.simulation.unstable {
        ("UNSTABLE", theme.error)
    } else if app.paused {
        ("PAUSED", theme.warning)
    } else {
        ("LIVE", theme.good)
    }
}

pub fn key<'a>(key: &'a str, label: &'a str, theme: &Theme) -> [Span<'a>; 2] {
    [
        Span::styled(
            format!(" {key} "),
            Style::default().bg(theme.raised).fg(theme.accent).bold(),
        ),
        Span::styled(format!(" {label}  "), Style::default().fg(theme.muted)),
    ]
}

pub fn metric(label: &str, value: impl Into<String>, color: Color, theme: &Theme) -> Line<'static> {
    Line::from(vec![
        Span::styled(format!("{label:<8}"), Style::default().fg(theme.muted)),
        Span::styled(value.into(), Style::default().fg(color).bold()),
    ])
}

pub fn formula_lines(app: &App) -> Vec<Line<'static>> {
    app.simulation
        .attractor
        .spec()
        .equations
        .iter()
        .zip(["dx/dt", "dy/dt", "dz/dt"])
        .map(|(&equation, variable)| {
            Line::from(vec![
                Span::styled(
                    format!("{variable} = "),
                    Style::default().fg(app.theme().accent),
                ),
                Span::styled(equation, Style::default().fg(app.theme().text)),
            ])
        })
        .collect()
}
