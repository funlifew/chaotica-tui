//! Live phase-space canvas. Projection, clipping and age colors are distinct.

use ratatui::{
    Frame,
    layout::{Constraint, Layout, Rect},
    style::{Style, Stylize},
    symbols::Marker,
    text::{Line, Span},
    widgets::{
        Paragraph,
        canvas::{Canvas, Line as CanvasLine, Points},
    },
};

use crate::{app::App, render::viewport::Viewport};

use super::widgets::panel;

pub fn draw(frame: &mut Frame, area: Rect, app: &App) {
    let theme = app.theme();
    let simulation = &app.simulation;
    let spec = simulation.attractor.spec();

    let block = panel(" 01 / PHASE SPACE ", theme)
        .style(Style::default().fg(theme.text).bg(theme.background));
    let inner = block.inner(area);
    frame.render_widget(block, area);

    let sections = Layout::vertical([
        Constraint::Length(2),
        Constraint::Min(3),
        Constraint::Length(2),
    ])
    .split(inner);
    let plot_area = sections[1];

    let header = Line::from(vec![
        Span::styled(
            simulation.attractor.name(),
            Style::default().fg(theme.text).bold(),
        ),
        Span::styled("  /  ", Style::default().fg(theme.border)),
        Span::styled(spec.description, Style::default().fg(theme.muted)),
    ]);
    let selected = &spec.parameters[app.selected_parameter];
    let selected_value = simulation.parameters[app.selected_parameter];
    let subheading = if app.simulation.unstable {
        Line::styled(
            "Diverged — R reset / D restore defaults",
            Style::default().fg(theme.error).bold(),
        )
    } else {
        Line::from(vec![
            Span::styled(
                format!("t = {:.2}", simulation.time),
                Style::default().fg(theme.accent),
            ),
            Span::styled(
                format!(
                    "   dt = {:.3}   {} = {:.4}",
                    simulation.dt, selected.name, selected_value
                ),
                Style::default().fg(theme.muted),
            ),
        ])
    };
    frame.render_widget(Paragraph::new(vec![header, subheading]), sections[0]);

    let aspect =
        (f64::from(plot_area.width.max(1)) * 0.5 / f64::from(plot_area.height.max(1))).max(0.1);
    let projector = app.camera.projector(spec.center);
    let projected: Vec<_> = simulation
        .trajectory
        .iter()
        .skip(simulation.trajectory.len() - app.visible_samples())
        .map(|&point| projector.project(point))
        .collect();
    let view = Viewport::new(
        &projected,
        spec.radius,
        aspect,
        app.camera.zoom,
        app.auto_fit,
    );
    let canvas = Canvas::default()
        .background_color(theme.background)
        .marker(Marker::Braille)
        .x_bounds(view.x)
        .y_bounds(view.y)
        .paint(|ctx| {
            if app.show_grid {
                for i in 1..8 {
                    let fraction = f64::from(i) / 8.0;
                    let x = view.x[0] + view.width() * fraction;
                    let y = view.y[0] + view.height() * fraction;
                    ctx.draw(&CanvasLine {
                        x1: x,
                        y1: view.y[0],
                        x2: x,
                        y2: view.y[1],
                        color: theme.grid,
                    });
                    ctx.draw(&CanvasLine {
                        x1: view.x[0],
                        y1: y,
                        x2: view.x[1],
                        y2: y,
                        color: theme.grid,
                    });
                }
                ctx.layer();
            }

            let count = projected.len();
            for (index, pair) in projected.windows(2).enumerate() {
                let age = index * theme.trail.len() / count;
                if let Some((start, end)) = view.clip(pair[0], pair[1]) {
                    ctx.draw(&CanvasLine {
                        x1: start.0,
                        y1: start.1,
                        x2: end.0,
                        y2: end.1,
                        color: theme.trail[age],
                    });
                }
            }
            if let Some(&head) = projected.last()
                && view.contains(head)
            {
                ctx.draw(&Points {
                    coords: &[head],
                    color: theme.head,
                });
            }
        });
    if plot_area.width > 1 && plot_area.height > 1 {
        frame.render_widget(canvas, plot_area);
    }

    let mut legend = vec![Span::styled("Older  ", Style::default().fg(theme.muted))];
    for color in theme.trail {
        legend.push(Span::styled("━━", Style::default().fg(color)));
    }
    legend.push(Span::styled("  Newer  ", Style::default().fg(theme.muted)));
    legend.push(Span::styled("●", Style::default().fg(theme.head)));
    legend.push(Span::styled(" head", Style::default().fg(theme.muted)));
    let view_info = Line::styled(
        format!(
            "{}   /   {}   /   {:.2}×   /   {:>5} samples",
            app.camera.projection.label(),
            if app.auto_fit {
                "Auto fit"
            } else {
                "Manual fit"
            },
            app.camera.zoom,
            app.visible_samples(),
        ),
        Style::default().fg(theme.muted),
    );
    frame.render_widget(
        Paragraph::new(vec![Line::from(legend), view_info]),
        sections[2],
    );
}
