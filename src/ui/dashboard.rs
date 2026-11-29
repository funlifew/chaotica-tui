//! Primary navigation, live-state badge, and keyboard command bar.

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Block, Padding, Paragraph},
};

use crate::app::App;
use crate::physics::attractor::Attractor;

use super::widgets::{key, status};

pub fn header(frame: &mut Frame, area: Rect, app: &App) {
    let theme = app.theme();
    let block = Block::default()
        .style(Style::default().bg(theme.surface))
        .padding(Padding::new(1, 1, 1, 1));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let (state, color) = status(app);
    let system = app.simulation.attractor;
    let wide = inner.width >= 98;
    let medium = inner.width >= 72;
    let cols = Layout::horizontal([
        Constraint::Min(20),
        Constraint::Length(if wide {
            45
        } else if medium {
            27
        } else {
            10
        }),
    ])
    .split(inner);

    let mut title = vec![
        Span::styled(
            " CHAOTICA ",
            Style::default()
                .fg(theme.background)
                .bg(theme.accent)
                .bold(),
        ),
        Span::styled(
            format!("  {:02}/{:02}  ", system.index() + 1, Attractor::ALL.len()),
            Style::default().fg(theme.muted),
        ),
        Span::styled(system.name(), Style::default().fg(theme.text).bold()),
    ];
    if wide {
        title.insert(
            1,
            Span::styled("  DYNAMICS STUDIO", Style::default().fg(theme.muted)),
        );
    }
    frame.render_widget(Paragraph::new(Line::from(title)), cols[0]);

    let mut right = vec![];
    if wide {
        right.push(Span::styled(
            format!("v{}  /  ", env!("CARGO_PKG_VERSION")),
            Style::default().fg(theme.muted),
        ));
    }
    if medium {
        right.push(Span::styled(
            format!("{}  ·  ", theme.name),
            Style::default().fg(theme.accent),
        ));
    }
    right.push(Span::styled(
        format!("● {state}"),
        Style::default().fg(color).bold(),
    ));
    frame.render_widget(Paragraph::new(Line::from(right)).right_aligned(), cols[1]);
}

pub fn footer(frame: &mut Frame, area: Rect, app: &App) {
    let theme = app.theme();
    let wide = area.width >= 100;
    let first = if wide {
        [
            key("Tab/S", "Systems", theme),
            key("Space", "Pause", theme),
            key("E", "Equations", theme),
            key("L/T", "Themes", theme),
            key("H", "Help", theme),
            key("Q", "Quit", theme),
        ]
        .concat()
    } else {
        [
            key("Tab", "System", theme),
            key("Space", "Pause", theme),
            key("H", "Help", theme),
            key("Q", "Quit", theme),
        ]
        .concat()
    };
    let second = if wide {
        [
            key("Arrows", "Orbit", theme),
            key("V", "View", theme),
            key("+/-", "Zoom", theme),
            key("P", "Param", theme),
            key("J/K", "Edit", theme),
            key("F", "Focus", theme),
        ]
        .concat()
    } else {
        [
            key("Arrows", "Orbit", theme),
            key("T", "Theme", theme),
            key("E", "Eq", theme),
            key("F", "Focus", theme),
        ]
        .concat()
    };
    frame.render_widget(
        Paragraph::new(vec![Line::from(first), Line::from(second)])
            .style(Style::default().bg(theme.background))
            .centered(),
        area,
    );
}
