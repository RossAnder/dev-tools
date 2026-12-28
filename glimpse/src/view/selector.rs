//! The flow selector overlay.

use ratatui::Frame;
use ratatui::layout::{Constraint, Rect};
use ratatui::text::{Line, Span};
use ratatui::widgets::{Clear, Paragraph};

use super::{Place, place};
use crate::app::App;
use crate::flows::FlowEntry;

/// The slug under the selector cursor, if a flow is there.
#[cfg(test)]
pub(crate) fn selected_slug(app: &App) -> Option<&str> {
    let flow = app.selector_entries().get(app.selector_cursor).copied()?;
    Some(flow.slug.as_str())
}

fn row(app: &App, i: usize, flow: &FlowEntry) -> Line<'static> {
    let cursor = if i == app.selector_cursor { "▸" } else { " " };
    let current = if app.is_current(flow) { "●" } else { " " };
    let line = Line::from(vec![
        Span::styled(cursor, app.theme.selection_mark),
        Span::styled(current, app.theme.in_progress),
        Span::raw(format!(" {}  ", flow.slug)),
        Span::styled(flow.status.clone(), app.theme.status(&flow.status)),
        Span::styled(format!("  {}", flow.updated), app.theme.secondary),
    ]);
    if i == app.selector_cursor {
        line.style(app.theme.selection)
    } else {
        line
    }
}

/// The flow rows, or one "no flows found" line. Also the line index of the cursor entry
/// and, per line, whether it is an entry.
fn rows(app: &App) -> (Vec<Line<'static>>, Option<usize>, Vec<bool>) {
    let entries = app.selector_entries();
    if entries.is_empty() {
        let none = Line::from(Span::styled("no flows found", app.theme.secondary));
        return (vec![none], None, vec![false]);
    }
    let cursor_line = (app.selector_cursor < entries.len()).then_some(app.selector_cursor);
    let is_entry = vec![true; entries.len()];
    let lines = entries
        .into_iter()
        .enumerate()
        .map(|(i, flow)| row(app, i, flow))
        .collect();
    (lines, cursor_line, is_entry)
}

pub(crate) fn render(frame: &mut Frame, area: Rect, app: &mut App) {
    let auto = if app.auto_flow { "on" } else { "off" };
    let (all, cursor_line, is_entry) = rows(app);
    let widest = all.iter().map(Line::width).max().unwrap_or(0);
    let avail = usize::from(area.height.saturating_sub(2));
    let overflow = all.len() > avail;
    let mut lines: Vec<Line> = if overflow {
        let view = avail.saturating_sub(2).max(1);
        let start = place(0, cursor_line, all.len(), view, Place::Jump);
        let end = (start + view).min(all.len());
        app.selector_page = is_entry[start..end].iter().filter(|e| **e).count().max(1);
        let marker = |text: &str, shown: bool| {
            if shown {
                Line::styled(text.to_string(), app.theme.secondary)
            } else {
                Line::raw("")
            }
        };
        let mut window = vec![marker("↑ more", start > 0)];
        window.extend(all[start..end].iter().cloned());
        window.push(marker("↓ more", end < all.len()));
        window
    } else {
        app.selector_page = is_entry.iter().filter(|e| **e).count().max(1);
        all
    };
    let title = format!(" flows · auto-follow {auto} ");
    let width = (widest.max(super::text_width(&title)) + 4) as u16;
    let height = lines.len() as u16 + 2;
    let rect = area.centered(
        Constraint::Length(width.min(area.width)),
        Constraint::Length(height.min(area.height)),
    );
    frame.render_widget(Clear, rect);
    let block = super::panel::block(&title, &app.theme);
    let inner = block.inner(rect);
    frame.render_widget(block, rect);
    frame.render_widget(Paragraph::new(std::mem::take(&mut lines)), inner);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::model::fixture;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;
    use std::time::SystemTime;

    fn flow(slug: &str, updated: &str) -> FlowEntry {
        FlowEntry {
            slug: slug.to_string(),
            status: "in-progress".to_string(),
            updated: updated.to_string(),
            tasks_mtime: SystemTime::UNIX_EPOCH,
        }
    }

    fn draw(app: &mut App) -> Vec<String> {
        let mut terminal = Terminal::new(TestBackend::new(60, 10)).expect("terminal");
        terminal
            .draw(|frame| render(frame, frame.area(), app))
            .expect("draw");
        let buffer = terminal.backend().buffer().clone();
        (0..10)
            .map(|y| {
                (0..60)
                    .map(|x| buffer[(x, y)].symbol().to_string())
                    .collect::<String>()
            })
            .collect()
    }

    fn app() -> App {
        let mut app = App::new(fixture(), &Config::default());
        app.flows = vec![flow("other", "2026-09-02"), flow("demo-flow", "2026-09-01")];
        app.selector_open = true;
        app
    }

    #[test]
    fn it_lists_flows_marking_the_current_one_and_the_cursor() {
        let mut app = app();
        app.selector_cursor = 0;
        let text = draw(&mut app).join("\n");
        assert!(text.contains("other"), "{text}");
        assert!(text.contains("2026-09-02"), "{text}");
        assert!(text.contains("▸  other"), "cursor row: {text}");
        assert!(text.contains(" ● demo-flow"), "current flow marked: {text}");
        assert!(text.contains("auto-follow off"), "{text}");
        assert_eq!(selected_slug(&app), Some("other"));

        app.auto_flow = true;
        assert!(draw(&mut app).join("\n").contains("auto-follow on"));
    }

    #[test]
    fn a_long_list_draws_the_window_around_the_cursor() {
        let mut app = app();
        app.flows = (0..40)
            .map(|i| flow(&format!("flow-{i:02}"), "2026-09-01"))
            .collect();
        app.selector_cursor = 30;
        let text = draw(&mut app).join("\n");
        assert!(text.contains("▸"), "cursor row drawn: {text}");
        assert!(text.contains("flow-30"), "{text}");
        assert!(text.contains("↑ more") && text.contains("↓ more"), "{text}");
        assert!(app.selector_page > 1 && app.selector_page < 10, "page");
    }

    #[test]
    fn an_empty_list_says_so() {
        let mut app = app();
        app.flows.clear();
        assert_eq!(selected_slug(&app), None);
        assert!(draw(&mut app).join("\n").contains("no flows found"));
    }
}
