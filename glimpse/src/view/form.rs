//! The form overlay, drawn as a centred modal over the active view.

use ratatui::Frame;
use ratatui::layout::{Constraint, Position, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Clear, List, ListItem, ListState, Paragraph};
use tui_input::Input;

use super::text_width;
use crate::form::{Field, Form};
use crate::theme::Theme;

const INDENT: u16 = 2;
const MIN_WIDTH: usize = 40;
const MAX_WIDTH: usize = 72;

fn widest(form: &Form) -> usize {
    let fields = form.fields.iter().map(|field| {
        let (options, mark) = match field {
            Field::Select { options, .. } => (options.as_slice(), "▸ "),
            Field::Multi { options, .. } => (options.as_slice(), "[x] "),
            Field::Text { .. } => (&[][..], ""),
        };
        let lead = usize::from(INDENT) + text_width(mark);
        let options = options.iter().map(|o| lead + text_width(o)).max();
        (text_width(field.label()) + 2).max(options.unwrap_or(0))
    });
    let prompt = form.prompt.iter().map(|p| text_width(p));
    let title = std::iter::once(text_width(&form.title) + 2);
    fields.chain(prompt).chain(title).max().unwrap_or(0)
}

fn body_height(field: &Field) -> u16 {
    let rows = match field {
        Field::Text { .. } => 1,
        Field::Select { options, open, .. } => {
            if *open {
                options.len()
            } else {
                1
            }
        }
        Field::Multi { options, .. } => options.len().max(1),
    };
    rows as u16
}

fn height(form: &Form) -> u16 {
    let prompt = form.prompt.as_ref().map_or(0, |_| 2);
    let fields: u16 = form.fields.iter().map(|f| 1 + body_height(f)).sum();
    let error = form.error.as_ref().map_or(0, |_| 1);
    prompt + fields + error + 2
}

fn slice(inner: Rect, y: u16, rows: u16) -> Rect {
    Rect::new(inner.x, inner.y.saturating_add(y), inner.width, rows).intersection(inner)
}

fn row_style(theme: &Theme, current: bool) -> Style {
    if current {
        theme.selection
    } else {
        Style::default()
    }
}

/// Draws `input` right of `prefix` columns in `rect` and returns where the
/// terminal cursor belongs.
fn draw_input(frame: &mut Frame, rect: Rect, prefix: u16, input: &Input) -> Position {
    let field = Rect::new(
        rect.x.saturating_add(prefix),
        rect.y,
        rect.width.saturating_sub(prefix).max(1),
        rect.height,
    )
    .intersection(rect);
    let scroll = input.visual_scroll(usize::from(field.width.saturating_sub(1)));
    frame.render_widget(
        Paragraph::new(input.value()).scroll((0, scroll as u16)),
        field,
    );
    let col = input.visual_cursor().saturating_sub(scroll) as u16;
    Position::new(
        field
            .x
            .saturating_add(col)
            .min(rect.right().saturating_sub(1)),
        field.y,
    )
}

fn draw_field(
    frame: &mut Frame,
    rect: Rect,
    field: &Field,
    focused: bool,
    theme: &Theme,
) -> Option<Position> {
    let body = Rect::new(
        rect.x.saturating_add(INDENT),
        rect.y,
        rect.width.saturating_sub(INDENT),
        rect.height,
    );
    match field {
        Field::Text { input, .. } => focused.then_some(draw_input(frame, body, 0, input)),
        Field::Select {
            options,
            cursor,
            open,
            ..
        } => {
            if *open {
                let items: Vec<ListItem> =
                    options.iter().map(|o| ListItem::new(o.as_str())).collect();
                let list = List::new(items)
                    .highlight_style(theme.selection)
                    .highlight_symbol("▸ ");
                let mut state = ListState::default().with_selected(Some(*cursor));
                frame.render_stateful_widget(list, body, &mut state);
                return None;
            }
            let shown = options.get(*cursor).map_or("", String::as_str);
            frame.render_widget(
                Paragraph::new(Line::from(vec![
                    Span::styled("▾ ", theme.secondary),
                    Span::raw(shown.to_owned()),
                ])),
                body,
            );
            None
        }
        Field::Multi {
            options,
            checked,
            cursor,
            ..
        } => {
            let items: Vec<ListItem> = options
                .iter()
                .zip(checked)
                .map(|(option, on)| {
                    let mark = if *on { "[x]" } else { "[ ]" };
                    ListItem::new(format!("{mark} {option}"))
                })
                .collect();
            let list = List::new(items).highlight_style(row_style(theme, true));
            let mut state = ListState::default().with_selected(focused.then_some(*cursor));
            frame.render_stateful_widget(list, body, &mut state);
            None
        }
    }
}

fn is_required(field: &Field) -> bool {
    match field {
        Field::Text { required, .. }
        | Field::Select { required, .. }
        | Field::Multi { required, .. } => *required,
    }
}

pub(crate) fn render(frame: &mut Frame, area: Rect, form: &Form, theme: &Theme) {
    let width = (widest(form) + 4).clamp(MIN_WIDTH, MAX_WIDTH) as u16;
    let rect = area.centered(
        Constraint::Length(width.min(area.width)),
        Constraint::Length(height(form).min(area.height)),
    );
    frame.render_widget(Clear, rect);
    let title = format!(" {} ", form.title);
    let block = super::panel::block(&title, theme);
    let inner = block.inner(rect);
    frame.render_widget(block, rect);

    let mut y = 0u16;
    if let Some(prompt) = &form.prompt {
        frame.render_widget(Paragraph::new(prompt.as_str()), slice(inner, y, 1));
        y += 2;
    }
    let mut cursor = None;
    for (i, field) in form.fields.iter().enumerate() {
        let focused = i == form.focus;
        let style = if focused {
            theme.form_focus
        } else {
            theme.form_label
        };
        let mark = if is_required(field) { " *" } else { "" };
        frame.render_widget(
            Paragraph::new(Span::styled(format!("{}{mark}", field.label()), style)),
            slice(inner, y, 1),
        );
        y += 1;
        let rows = body_height(field);
        let at = draw_field(frame, slice(inner, y, rows), field, focused, theme);
        cursor = cursor.or(at);
        y += rows;
    }
    if let Some(error) = &form.error {
        frame.render_widget(
            Paragraph::new(Span::styled(error.as_str(), theme.form_error)),
            slice(inner, y, 1),
        );
    }
    if let Some(at) = cursor
        && form.active_input().is_some()
        && inner.contains(at)
    {
        frame.set_cursor_position(at);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::form::Field;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    const W: u16 = 60;
    const H: u16 = 24;

    fn draw(form: &Form) -> (Vec<String>, Position) {
        draw_in(form, W)
    }

    fn draw_in(form: &Form, width: u16) -> (Vec<String>, Position) {
        let mut terminal = Terminal::new(TestBackend::new(width, H)).expect("terminal");
        terminal
            .draw(|frame| render(frame, frame.area(), form, &Theme::default()))
            .expect("draw");
        let buffer = terminal.backend().buffer().clone();
        let rows = (0..H)
            .map(|y| {
                (0..width)
                    .map(|x| buffer[(x, y)].symbol().to_string())
                    .collect()
            })
            .collect();
        (rows, terminal.get_cursor_position().expect("cursor"))
    }

    fn options(names: &[&str]) -> Vec<String> {
        names.iter().map(|s| (*s).to_owned()).collect()
    }

    #[test]
    fn a_multi_cursor_at_the_end_is_drawn() {
        let names: Vec<String> = (0..20).map(|i| format!("opt{i}")).collect();
        let mut form = Form::new("t", vec![Field::multi("m", names)]);
        if let Field::Multi { cursor, .. } = &mut form.fields[0] {
            *cursor = 19;
        }
        let (rows, _) = draw(&form);
        let text = rows.join("\n");
        assert!(text.contains("[ ] opt19"), "{text}");
    }

    #[test]
    fn a_double_width_option_fits_the_form() {
        let option = "選".repeat(30);
        let form = Form::new("t", vec![Field::multi("m", options(&[&option]))]);
        let (rows, _) = draw_in(&form, 100);
        // The buffer holds a blank cell after each double-width character.
        let shown = rows.join("\n").replace(' ', "");
        assert!(shown.contains(&format!("[]{option}")), "{shown}");
    }

    #[test]
    fn a_form_shows_its_fields_and_error() {
        let mut form = Form::new(
            "defer",
            vec![
                Field::text("reason").required().with_value(&["ab"]),
                Field::select("severity", options(&["critical", "warning"])).opened(),
                Field::multi("tags", options(&["x", "y"])).with_value(&["y"]),
            ],
        )
        .with_prompt("Why defer?");
        form.error = Some("reason is required".to_owned());
        let (rows, cursor) = draw(&form);
        let text = rows.join("\n");
        assert!(text.contains("defer"), "{text}");
        assert!(text.contains("Why defer?"), "{text}");
        assert!(text.contains("reason *"), "required mark: {text}");
        assert!(text.contains("▸ critical"), "open dropdown cursor: {text}");
        assert!(text.contains("warning"), "{text}");
        assert!(text.contains("[ ] x"), "{text}");
        assert!(text.contains("[x] y"), "checked box: {text}");
        assert!(text.contains("reason is required"), "error line: {text}");
        let typed = rows
            .iter()
            .position(|r| r.contains("ab"))
            .expect("value row");
        assert_eq!(usize::from(cursor.y), typed, "cursor on the input row");
    }
}
