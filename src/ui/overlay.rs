//! Discoverable system and palette pickers, equation details, and help.

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Style, Stylize},
    text::{Line, Span},
    widgets::{Clear, List, ListItem, ListState, Paragraph, Wrap},
};

use crate::{
    app::{App, Overlay},
    physics::attractor::Attractor,
    render::theme::{THEMES, Theme},
};

use super::widgets::{formula_lines, key, panel};

pub fn draw(frame: &mut Frame, app: &App) {
    match app.overlay {
        Overlay::None => {}
        Overlay::Systems { cursor } => systems(frame, app, cursor),
        Overlay::Themes { cursor } => themes(frame, app, cursor),
        Overlay::Equations => equations(frame, app),
        Overlay::Help => help(frame, app),
    }
}

fn center(area: Rect, width: u16, height: u16) -> Rect {
    let width = width.min(area.width.saturating_sub(2));
    let height = height.min(area.height.saturating_sub(2));
    Rect::new(
        area.x + (area.width - width) / 2,
        area.y + (area.height - height) / 2,
        width,
        height,
    )
}

fn modal(frame: &mut Frame, width: u16, height: u16, title: &str, theme: &Theme) -> Rect {
    let area = center(frame.area(), width, height);
    let block = panel(title, theme).border_style(Style::default().fg(theme.accent));
    let inner = block.inner(area);
    frame.render_widget(Clear, area);
    frame.render_widget(block, area);
    inner
}

fn picker_footer(frame: &mut Frame, area: Rect, theme: &Theme) {
    frame.render_widget(
        Paragraph::new(Line::from(
            [
                key("↑/↓", "Browse", theme),
                key("Enter", "Select", theme),
                key("Esc", "Close", theme),
            ]
            .concat(),
        )),
        area,
    );
}

fn systems(frame: &mut Frame, app: &App, cursor: usize) {
    let theme = app.theme();
    let area = modal(
        frame,
        82,
        Attractor::ALL.len() as u16 + 6,
        " SYSTEM LIBRARY ",
        theme,
    );
    let sections = Layout::vertical([
        Constraint::Length(2),
        Constraint::Min(1),
        Constraint::Length(1),
    ])
    .split(area);
    frame.render_widget(
        Paragraph::new(vec![
            Line::styled(
                format!("{} autonomous flows", Attractor::ALL.len()),
                Style::default().fg(theme.text).bold(),
            ),
            Line::styled(
                "Explore a different phase portrait.",
                Style::default().fg(theme.muted),
            ),
        ]),
        sections[0],
    );

    let wide = sections[1].width >= 68;
    let columns = Layout::horizontal([
        Constraint::Length(if wide { 24 } else { sections[1].width }),
        Constraint::Min(0),
    ])
    .split(sections[1]);

    let items: Vec<_> = Attractor::ALL
        .iter()
        .map(|system| {
            ListItem::new(Line::from(vec![
                Span::styled(
                    format!("{:02} ", system.index() + 1),
                    Style::default().fg(theme.muted),
                ),
                Span::raw(system.name()),
                Span::styled(
                    if *system == app.simulation.attractor {
                        "  ✓"
                    } else {
                        ""
                    },
                    Style::default().fg(theme.good),
                ),
            ]))
        })
        .collect();
    let list = List::new(items)
        .style(Style::default().fg(theme.text))
        .highlight_style(Style::default().fg(theme.accent).bg(theme.raised).bold())
        .highlight_symbol("› ");
    let mut state = ListState::default().with_selected(Some(cursor));
    frame.render_stateful_widget(list, columns[0], &mut state);

    if wide {
        let spec = Attractor::ALL[cursor].spec();
        let mut lines = vec![
            Line::styled(spec.name, Style::default().fg(theme.accent).bold()),
            Line::raw(spec.description),
            Line::raw(""),
        ];
        for (variable, equation) in ["dx/dt", "dy/dt", "dz/dt"].into_iter().zip(spec.equations) {
            lines.push(Line::raw(format!("{variable} = {equation}")));
        }
        lines.extend([
            Line::raw(""),
            Line::styled(
                format!("{} parameters  ·  dt = {}", spec.parameters.len(), spec.dt),
                Style::default().fg(theme.muted),
            ),
        ]);
        frame.render_widget(
            Paragraph::new(lines)
                .style(Style::default().fg(theme.text))
                .wrap(Wrap { trim: false })
                .block(panel(" DETAILS ", theme)),
            columns[1],
        );
    }
    picker_footer(frame, sections[2], theme);
}

fn themes(frame: &mut Frame, app: &App, cursor: usize) {
    let theme = app.theme();
    let area = modal(
        frame,
        64,
        THEMES.len() as u16 + 6,
        " PALETTE STUDIO ",
        theme,
    );
    let sections = Layout::vertical([
        Constraint::Length(2),
        Constraint::Min(1),
        Constraint::Length(1),
    ])
    .split(area);
    frame.render_widget(
        Paragraph::new(vec![
            Line::styled("Make the lab yours", Style::default().fg(theme.text).bold()),
            Line::styled(
                "Complete UI and trajectory palettes.",
                Style::default().fg(theme.muted),
            ),
        ]),
        sections[0],
    );

    let items: Vec<_> = THEMES
        .iter()
        .enumerate()
        .map(|(index, palette)| {
            let mut spans = vec![
                Span::styled(
                    format!("{:02}  ", index + 1),
                    Style::default().fg(theme.muted),
                ),
                Span::raw(format!("{:<12}", palette.name)),
            ];
            for color in [
                palette.background,
                palette.surface,
                palette.accent,
                palette.trail[1],
                palette.trail[3],
                palette.trail[4],
            ] {
                spans.push(Span::styled("██", Style::default().fg(color)));
                spans.push(Span::raw(" "));
            }
            if index == app.theme_index {
                spans.push(Span::styled(" ✓", Style::default().fg(theme.good)));
            }
            ListItem::new(Line::from(spans))
        })
        .collect();
    let mut state = ListState::default().with_selected(Some(cursor));
    frame.render_stateful_widget(
        List::new(items)
            .style(Style::default().fg(theme.text))
            .highlight_style(Style::default().bg(theme.raised).bold())
            .highlight_symbol("› "),
        sections[1],
        &mut state,
    );
    picker_footer(frame, sections[2], theme);
}

fn equations(frame: &mut Frame, app: &App) {
    let theme = app.theme();
    let spec = app.simulation.attractor.spec();
    let area = modal(frame, 78, 19, " EQUATION INSPECTOR ", theme);
    let mut lines = vec![
        Line::styled(spec.name, Style::default().fg(theme.accent).bold()),
        Line::raw(spec.description),
        Line::raw(""),
    ];
    lines.extend(formula_lines(app));
    lines.push(Line::raw(""));
    lines.push(Line::styled(
        "DEFAULT PARAMETERS",
        Style::default().fg(theme.muted).bold(),
    ));
    let params = spec
        .parameters
        .iter()
        .map(|p| format!("{} = {:.6}", p.name, p.default))
        .collect::<Vec<_>>()
        .join("   ");
    lines.push(Line::raw(params));
    lines.extend([
        Line::raw(""),
        Line::styled("INITIAL CONDITION", Style::default().fg(theme.muted).bold()),
        Line::raw(format!(
            "(x, y, z) = ({}, {}, {})",
            spec.initial.x, spec.initial.y, spec.initial.z
        )),
        Line::raw(format!(
            "Integrator: classical RK4  •  fixed dt = {}",
            spec.dt
        )),
        Line::raw(""),
        Line::from(key("Esc / Enter", "Close", theme).to_vec()),
    ]);
    frame.render_widget(
        Paragraph::new(lines)
            .style(Style::default().fg(theme.text))
            .wrap(Wrap { trim: false }),
        area,
    );
}

fn help(frame: &mut Frame, app: &App) {
    let theme = app.theme();
    let area = modal(frame, 76, 20, " COMMAND REFERENCE ", theme);
    let commands = [
        ("SYSTEMS", "Tab / Shift+Tab", "Next / previous system"),
        ("", "S  /  E", "System library / equations"),
        ("TIME", "Space  /  [ ]", "Pause / speed"),
        ("", "R  /  D", "Reset / default parameters"),
        ("CAMERA", "Arrows  /  + -", "Orbit / zoom"),
        ("", "A  /  C", "Auto rotate / reset view"),
        ("", "V  /  1–4", "Cycle / set 3D, XY, XZ, YZ"),
        ("DISPLAY", "T  /  Shift+T", "Next / previous theme"),
        ("", "L", "Palette studio"),
        ("", "G  /  F  /  M", "Grid / focus / auto fit"),
        ("", ",  /  .", "Shorter / longer trail"),
        ("PARAMS", "P  /  Shift+P", "Next / previous parameter"),
        ("", "J  /  K", "Decrease / increase"),
        ("OTHER", "H  /  ?", "Open / close this help"),
        ("", "Esc  /  Q", "Close / quit"),
    ];
    let compact = area.width < 65;
    let mut lines = vec![Line::styled(
        "Keyboard-first exploration",
        Style::default().fg(theme.accent).bold(),
    )];
    for (group, shortcut, action) in commands {
        if compact {
            lines.push(Line::from(vec![
                Span::styled(format!("{shortcut:<17}"), Style::default().fg(theme.accent)),
                Span::raw(action),
            ]));
        } else {
            lines.push(Line::from(vec![
                Span::styled(
                    format!("{group:<10}"),
                    Style::default().fg(theme.muted).bold(),
                ),
                Span::styled(format!("{shortcut:<19}"), Style::default().fg(theme.accent)),
                Span::raw(action),
            ]));
        }
    }
    frame.render_widget(
        Paragraph::new(lines).style(Style::default().fg(theme.text)),
        area,
    );
}
