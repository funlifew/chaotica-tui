//! Responsive dashboard, inspector, plot, and modal overlays.

mod dashboard;
mod inspector;
mod overlay;
mod plot;
mod widgets;

use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::{Style, Stylize},
    text::Line,
    widgets::{Block, Paragraph, Wrap},
};

use crate::app::{App, Overlay};

pub const MIN_WIDTH: u16 = 56;
pub const MIN_HEIGHT: u16 = 20;

pub fn draw(frame: &mut Frame, app: &App) {
    let area = frame.area();
    let theme = app.theme();
    frame.render_widget(
        Block::default().style(Style::default().bg(theme.background)),
        area,
    );

    if area.width < MIN_WIDTH || area.height < MIN_HEIGHT {
        frame.render_widget(
            Paragraph::new(vec![
                Line::styled("CHAOTICA", Style::default().fg(theme.accent).bold()),
                Line::raw(""),
                Line::raw(format!("Resize to {MIN_WIDTH} × {MIN_HEIGHT} or larger.")),
                Line::raw("Q  Quit"),
            ])
            .style(Style::default().fg(theme.text).bg(theme.background))
            .centered()
            .wrap(Wrap { trim: true }),
            area,
        );
        return;
    }

    let outer = Layout::vertical([
        Constraint::Length(3),
        Constraint::Min(10),
        Constraint::Length(2),
    ])
    .margin(1)
    .split(area);

    dashboard::header(frame, outer[0], app);
    dashboard::footer(frame, outer[2], app);

    let body = outer[1];
    if app.focus_mode || body.width < 98 || body.height < 28 {
        plot::draw(frame, body, app);
    } else {
        let sidebar_width = if body.width >= 138 { 42 } else { 38 };
        let columns = Layout::horizontal([
            Constraint::Min(40),
            Constraint::Length(1),
            Constraint::Length(sidebar_width),
        ])
        .split(body);
        plot::draw(frame, columns[0], app);
        inspector::draw(frame, columns[2], app);
    }

    if app.overlay != Overlay::None {
        overlay::draw(frame, app);
    }
}
