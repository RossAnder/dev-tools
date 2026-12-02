//! The key-hint footer, fitted to the pane's width.
//!
//! Each state lists its hints most useful first, and that order is their priority: a
//! narrow pane drops hints from the end, never cuts one, and marks the drop with `…`.
//! Outside the modals the row always ends with the pinned search, copy and select-text
//! hints and `? keys`, which go only after every other hint. [`HintMode`] picks one row, up to
//! [`FULL_ROWS`] wrapped rows, or none. A live notice takes the last row's place and
//! never changes the height; with no row, it draws over the body's last row.
//! Only after a `v` release, not whenever capture is off, `mouse released · v to capture`
//! takes the first hint's place, and is the one row hidden mode shows.

use std::time::Instant;

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::text::{Line, Span};
use ratatui::widgets::{Clear, Paragraph};

use super::text_width;
use crate::actions::Overlay;
use crate::app::App;
use crate::config::{Density, HintMode, ViewKind};
use crate::surface::Surface;

/// Rows full mode may wrap to.
const FULL_ROWS: usize = 3;

const SEPARATOR: &str = " · ";

#[derive(Debug, Clone)]
struct Hint {
    /// Text drawn as a notice ahead of the key, as in `mouse released · v to capture`.
    lead: Option<&'static str>,
    key: &'static str,
    label: String,
}

impl Hint {
    fn new(key: &'static str, label: impl Into<String>) -> Hint {
        Hint {
            lead: None,
            key,
            label: label.into(),
        }
    }

    fn released() -> Hint {
        Hint {
            lead: Some("mouse released"),
            key: "v",
            label: "to capture".to_string(),
        }
    }

    fn ellipsis() -> Hint {
        Hint::new("…", "")
    }

    fn width(&self) -> usize {
        let lead = self
            .lead
            .map_or(0, |lead| text_width(lead) + text_width(SEPARATOR));
        let label = if self.label.is_empty() {
            0
        } else {
            1 + text_width(&self.label)
        };
        lead + text_width(self.key) + label
    }

    fn push_spans(&self, app: &App, spans: &mut Vec<Span<'static>>) {
        if let Some(lead) = self.lead {
            spans.push(Span::styled(lead, app.theme.notice));
            spans.push(Span::styled(SEPARATOR, app.theme.key_separator));
        }
        if self.label.is_empty() {
            spans.push(Span::styled(self.key, app.theme.key_separator));
            return;
        }
        spans.push(Span::styled(self.key, app.theme.key));
        spans.push(Span::styled(
            format!(" {}", self.label),
            app.theme.key_label,
        ));
    }
}

/// Rows the footer takes at `width`, from the hints alone: a notice never changes it,
/// since the body's size feeds the diagram fit and the list pages.
pub(crate) fn height(app: &App, width: u16) -> u16 {
    u16::try_from(hint_lines(app, width).len()).unwrap_or(u16::MAX)
}

/// Draws into `area`, or, when it has no row and a notice is live, over the last row
/// of `body`.
pub(crate) fn render(frame: &mut Frame, area: Rect, body: Rect, app: &App, now: Instant) {
    let lines = lines(app, area.width, now);
    let area = if area.height == 0 && !lines.is_empty() && body.height > 0 {
        let row = Rect {
            y: body.bottom() - 1,
            height: 1,
            ..body
        };
        frame.render_widget(Clear, row);
        row
    } else {
        area
    };
    frame.render_widget(Paragraph::new(lines), area);
}

/// The hint rows with a live notice in the last one's place, or as the only row when
/// there are none.
fn lines(app: &App, width: u16, now: Instant) -> Vec<Line<'static>> {
    let mut rows = hint_lines(app, width);
    if let Some(notice) = app.live_notice(now) {
        let notice = Line::from(Span::styled(notice.to_string(), app.theme.notice));
        match rows.last_mut() {
            Some(last) => *last = notice,
            None => rows.push(notice),
        }
    }
    rows
}

fn hint_lines(app: &App, width: u16) -> Vec<Line<'static>> {
    let (mut hints, tail) = hints(app);
    let tail = tail.as_slice();
    let released = app.capture_released && !app.mouse_captured;
    if released {
        if hints.is_empty() {
            hints.push(Hint::released());
        } else {
            hints[0] = Hint::released();
        }
    }
    let rows = match app.hints {
        HintMode::Hidden if !released => return Vec::new(),
        HintMode::Hidden => vec![vec![Hint::released()]],
        HintMode::Short => fit(&hints, tail, usize::from(width), 1),
        HintMode::Full => fit(&hints, tail, usize::from(width), FULL_ROWS),
    };
    rows.iter().map(|row| line(app, row)).collect()
}

fn line(app: &App, row: &[Hint]) -> Line<'static> {
    let mut spans = Vec::with_capacity(row.len() * 3);
    for (i, hint) in row.iter().enumerate() {
        if i > 0 {
            spans.push(Span::styled(SEPARATOR, app.theme.key_separator));
        }
        hint.push_spans(app, &mut spans);
    }
    Line::from(spans)
}

/// The longest priority prefix of `hints` that wraps into `max_rows` rows of `width`
/// with the pinned `tail` last, and `…` before the tail when any hint was dropped. Once
/// every unpinned hint is gone the tail drops from its front, its last hint going last;
/// when not even that fits, it is drawn alone and the pane's edge cuts it.
fn fit(hints: &[Hint], tail: &[Hint], width: usize, max_rows: usize) -> Vec<Vec<Hint>> {
    let with = |kept: &[Hint], dropped: bool, tail: &[Hint]| -> Vec<Hint> {
        let mut row = kept.to_vec();
        if dropped {
            row.push(Hint::ellipsis());
        }
        row.extend_from_slice(tail);
        row
    };
    let all = wrap(&with(hints, false, tail), width);
    if all.len() <= max_rows {
        return all;
    }
    for kept in (0..hints.len()).rev() {
        let rows = wrap(&with(&hints[..kept], true, tail), width);
        if rows.len() <= max_rows {
            return rows;
        }
    }
    for from in 1..tail.len() {
        let rows = wrap(&with(&[], true, &tail[from..]), width);
        if rows.len() <= max_rows {
            return rows;
        }
    }
    match tail.last() {
        Some(last) => vec![vec![last.clone()]],
        None => vec![vec![Hint::ellipsis()]],
    }
}

/// Greedy rows: each hint goes on the current row while it and a separator fit, else
/// starts the next one.
fn wrap(hints: &[Hint], width: usize) -> Vec<Vec<Hint>> {
    let gap = text_width(SEPARATOR);
    let mut rows: Vec<Vec<Hint>> = Vec::new();
    let mut used = 0;
    for hint in hints {
        let w = hint.width();
        match rows.last_mut() {
            Some(row) if used + gap + w <= width => {
                row.push(hint.clone());
                used += gap + w;
            }
            _ => {
                rows.push(vec![hint.clone()]);
                used = w;
            }
        }
    }
    rows
}

/// The current state's hints in priority order, and the hints pinned after them, which
/// truncation drops only once every other hint is gone: `/ search` on an item surface,
/// `y/Y copy`, `v select text` while capture is on, and `? keys` last, everywhere but the
/// modals, whose keys go to the modal.
fn hints(app: &App) -> (Vec<Hint>, Vec<Hint>) {
    let on_off = |flag: bool| if flag { "on" } else { "off" };
    let compact = app.resolved_density == Density::Compact;
    if let Some(overlay) = &app.overlay {
        let hints = match overlay {
            Overlay::Prompt { .. } => vec![
                Hint::new("enter", "open id or keep filter"),
                Hint::new("esc", "cancel"),
            ],
            Overlay::Menu { .. } | Overlay::Form { .. } => vec![
                Hint::new("tab", "next field"),
                Hint::new("enter", "choose/submit"),
                Hint::new("esc", "cancel"),
            ],
        };
        return (hints, Vec::new());
    }
    if app.links.is_some() {
        let hints = vec![
            Hint::new("j/k", "move"),
            Hint::new("enter", "open"),
            Hint::new("esc", "close"),
        ];
        return (hints, Vec::new());
    }
    if app.legend_open {
        return (vec![Hint::new("?", "close legend")], Vec::new());
    }
    if app.theme_picker.is_some() {
        let hints = vec![
            Hint::new("j/k", "preview"),
            Hint::new("enter", "keep"),
            Hint::new("esc", "revert"),
        ];
        return (hints, Vec::new());
    }
    if app.selector_open {
        let hints = vec![
            Hint::new("j/k", "move"),
            Hint::new("enter", "switch"),
            Hint::new("a", format!("auto-follow {}", on_off(app.auto_flow))),
            Hint::new("esc", "close"),
        ];
        return (hints, Vec::new());
    }
    let mut hints = if app.details_open && compact {
        vec![
            Hint::new("J/K", "scroll"),
            Hint::new("hjkl", "move"),
            Hint::new("enter", "close"),
            Hint::new("t", "activity"),
        ]
    } else if app.surface != Surface::Tasks {
        surface_hints(app, compact)
    } else if compact {
        vec![
            Hint::new("enter", "details"),
            Hint::new("tab", "view"),
            Hint::new("d", "density"),
            Hint::new("q", "back"),
            Hint::new("hjkl", "move"),
        ]
    } else {
        tasks_hints(app)
    };
    hints.push(Hint::new("H", "hints"));
    let mut pinned = Vec::new();
    if app.current_items().is_some() {
        pinned.push(Hint::new("/", "search"));
    }
    let copies = matches!(app.surface, Surface::Tasks | Surface::Inbox | Surface::Plan)
        || app.current_items().is_some();
    if copies {
        pinned.push(Hint::new("y/Y", "copy"));
    }
    if app.mouse_captured {
        pinned.push(Hint::new("v", "select text"));
    }
    pinned.push(Hint::new("?", "keys"));
    (hints, pinned)
}

fn tasks_hints(app: &App) -> Vec<Hint> {
    let on_off = |flag: bool| if flag { "on" } else { "off" };
    let details = if !app.details_open {
        "details"
    } else if !app.details_fullscreen {
        "full-screen"
    } else {
        "close details"
    };
    let mut hints = vec![
        Hint::new("hjkl", "move"),
        Hint::new("tab", "view"),
        Hint::new("enter", details),
    ];
    if app.details_open {
        hints.push(Hint::new("J/K", "scroll"));
    }
    hints.extend([
        Hint::new("b", "links"),
        Hint::new("o", "orient"),
        Hint::new("|", "split"),
        Hint::new("t", "activity"),
        Hint::new("f", format!("follow {}", on_off(app.follow))),
    ]);
    if app.view == ViewKind::Diagram {
        hints.push(Hint::new(
            "i",
            format!("implied {}", on_off(app.show_implied)),
        ));
    }
    hints.extend([
        Hint::new("s", "flows"),
        Hint::new("d", "density"),
        Hint::new("q", "back"),
    ]);
    hints
}

/// An item surface's hints; Esc reads "clear marks" while any are set, since that is
/// what it does first.
fn surface_hints(app: &App, compact: bool) -> Vec<Hint> {
    if app.surface == Surface::Inbox {
        return inbox_hints(app, compact);
    }
    if app.surface == Surface::Plan {
        return plan_hints(compact);
    }
    let Some(state) = app.current_items() else {
        return vec![
            Hint::new("1-7", "surface"),
            Hint::new("s", "flows"),
            Hint::new("q", "back"),
        ];
    };
    let mut hints = vec![
        Hint::new("j/k", "move"),
        Hint::new("space", "mark"),
        Hint::new("enter", "details"),
    ];
    if !state.marks.is_empty() {
        hints.push(Hint::new(
            "esc",
            format!("clear {} marks", state.marks.len()),
        ));
    }
    hints.push(Hint::new("m", "actions"));
    if compact {
        hints.extend([Hint::new("g", "group"), Hint::new("q", "back")]);
        return hints;
    }
    match app.surface {
        Surface::Review | Surface::Optimise => hints.push(Hint::new("e", "classify")),
        Surface::Backlog => hints.extend([Hint::new("e", "tier"), Hint::new("P", "queue")]),
        _ => {}
    }
    hints.extend([
        Hint::new("b", "links"),
        Hint::new("r", "request"),
        Hint::new("n", "capture"),
        Hint::new("u", "undo"),
        Hint::new("V", "mark all"),
        Hint::new("g", "group"),
        Hint::new("S", "sort"),
        Hint::new("c", "closed"),
        Hint::new("1-7", "surface"),
        Hint::new("s", "flows"),
        Hint::new("q", "back"),
    ]);
    hints
}

/// The read-only Plan list offers moves, its section jumps, details and links; none of
/// the item surfaces' marks, menus or edits.
fn plan_hints(compact: bool) -> Vec<Hint> {
    let mut hints = vec![
        Hint::new("j/k", "move"),
        Hint::new("tab", "section"),
        Hint::new("enter", "details"),
        Hint::new("b", "links"),
        Hint::new("bksp", "back"),
    ];
    if !compact {
        hints.insert(1, Hint::new("PgUp/Dn", "page"));
        hints.push(Hint::new("1-7", "surface"));
    }
    hints
}

/// Enter answers the cursor question, opens the record a needs-you row targets, and opens
/// details on any other record; `w` shows only while the cursor is on a record the user may
/// withdraw.
fn inbox_hints(app: &App, compact: bool) -> Vec<Hint> {
    let inbox = &app.inbox;
    let enter = if inbox.cursor_question().is_some() {
        "answer"
    } else if inbox.cursor_need().is_some() {
        "open"
    } else {
        "details"
    };
    let mut hints = vec![Hint::new("j/k", "move"), Hint::new("enter", enter)];
    if inbox.cursor_withdrawable().is_some() {
        hints.push(Hint::new("w", "withdraw"));
    }
    hints.push(Hint::new("n", "capture"));
    hints.push(Hint::new("c", "closed"));
    if !compact {
        hints.extend([Hint::new("1-7", "surface"), Hint::new("s", "flows")]);
    }
    hints.push(Hint::new("q", "back"));
    hints
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::Action;
    use crate::config::Config;
    use crate::model::fixture;

    fn app() -> App {
        App::new(fixture(), &Config::default())
    }

    fn text(lines: &[Line<'_>]) -> Vec<String> {
        lines
            .iter()
            .map(|line| line.spans.iter().map(|s| s.content.as_ref()).collect())
            .collect()
    }

    /// Every hint the Tasks surface can show, as drawn, plus the ellipsis.
    fn whole_hints(app: &App) -> Vec<String> {
        let (hints, tail) = hints(app);
        let mut all: Vec<String> = hints
            .iter()
            .chain(tail.iter())
            .map(|hint| text(&[line(app, std::slice::from_ref(hint))]).remove(0))
            .collect();
        all.push("…".to_string());
        all
    }

    #[test]
    fn short_hints_fit_the_width_whole_and_end_with_keys() {
        let app = app();
        let whole = whole_hints(&app);
        for width in [60u16, 110, 200] {
            let rows = text(&lines(&app, width, Instant::now()));
            assert_eq!(rows.len(), 1, "{width}: {rows:?}");
            let row = &rows[0];
            assert!(row.ends_with("? keys"), "{width}: {row:?}");
            assert!(text_width(row) <= usize::from(width), "{width}: {row:?}");
            for part in row.split(SEPARATOR) {
                assert!(whole.iter().any(|h| h == part), "{width}: {part:?} cut");
            }
        }
        let narrow = &text(&lines(&app, 60, Instant::now()))[0];
        assert!(
            narrow.ends_with("… · y/Y copy · v select text · ? keys"),
            "{narrow:?}"
        );
        assert!(narrow.starts_with("hjkl move · tab view"), "{narrow:?}");
    }

    #[test]
    fn search_copy_and_select_hints_outlast_every_other_hint() {
        let mut app = app();
        app.apply(Action::SwitchSurface(Surface::Backlog));
        for width in [52u16, 60, 110] {
            let row = &text(&lines(&app, width, Instant::now()))[0];
            assert!(
                row.ends_with("/ search · y/Y copy · v select text · ? keys"),
                "{width}: {row:?}"
            );
            assert!(text_width(row) <= usize::from(width), "{width}: {row:?}");
        }
        let tight = &text(&lines(&app, 20, Instant::now()))[0];
        assert!(
            tight.ends_with("? keys"),
            "the tail drops from its front: {tight:?}"
        );
        assert!(text_width(tight) <= 20, "{tight:?}");
    }

    #[test]
    fn full_hints_wrap_to_at_most_three_rows() {
        let mut app = app();
        app.hints = HintMode::Full;
        let whole = whole_hints(&app);
        for width in [40u16, 60, 110, 200] {
            let rows = text(&lines(&app, width, Instant::now()));
            assert!((1..=FULL_ROWS).contains(&rows.len()), "{width}: {rows:?}");
            assert!(rows.last().is_some_and(|r| r.ends_with("? keys")));
            for row in &rows {
                assert!(text_width(row) <= usize::from(width), "{width}: {row:?}");
                for part in row.split(SEPARATOR) {
                    assert!(whole.iter().any(|h| h == part), "{width}: {part:?} cut");
                }
            }
            assert_eq!(height(&app, width), rows.len() as u16);
        }
        assert!(
            text(&lines(&app, 60, Instant::now())).len() > 1,
            "60 columns wrap"
        );
        let tight = text(&lines(&app, 40, Instant::now()));
        assert!(tight.join(" · ").contains('…'), "{tight:?}");
        assert!(tight[tight.len() - 1].ends_with("? keys"), "{tight:?}");
        let wide = text(&lines(&app, 200, Instant::now())).join(" · ");
        assert!(wide.contains("H hints") && !wide.contains('…'), "{wide}");
    }

    #[test]
    fn hidden_hints_take_no_row_even_while_a_notice_is_live() {
        let mut app = app();
        app.hints = HintMode::Hidden;
        assert_eq!(height(&app, 110), 0);

        app.hints = HintMode::Full;
        app.apply(Action::CycleHints);
        assert_eq!(app.hints, HintMode::Hidden);
        assert!(app.live_notice(Instant::now()).is_some());
        assert_eq!(height(&app, 110), 0);
        assert_eq!(text(&lines(&app, 110, Instant::now())), ["hints hidden"]);
    }

    #[test]
    fn a_notice_keeps_the_full_height_and_takes_the_last_row() {
        let mut app = app();
        app.hints = HintMode::Full;
        let quiet = text(&lines(&app, 60, Instant::now()));
        assert!(quiet.len() > 1, "{quiet:?}");
        let before = height(&app, 60);

        app.apply(Action::CycleHints);
        app.apply(Action::CycleHints);
        app.apply(Action::CycleHints);
        assert_eq!(app.hints, HintMode::Full);
        let notice = app
            .live_notice(Instant::now())
            .expect("a notice")
            .to_string();
        assert_eq!(height(&app, 60), before);
        let rows = text(&lines(&app, 60, Instant::now()));
        assert_eq!(rows.len(), quiet.len());
        assert_eq!(rows[..rows.len() - 1], quiet[..quiet.len() - 1]);
        assert_eq!(rows.last(), Some(&notice));
    }

    #[test]
    fn released_capture_takes_the_first_hint_and_a_hidden_row() {
        let mut app = app();
        app.apply(Action::ToggleCapture);
        app.mouse_captured = false;
        let row = &text(&lines(&app, 110, Instant::now()))[0];
        assert!(
            row.starts_with("mouse released · v to capture · tab view"),
            "{row:?}"
        );
        assert!(!row.contains("v select text"), "{row:?}");
        assert!(row.ends_with("? keys"), "{row:?}");

        app.hints = HintMode::Hidden;
        assert_eq!(
            text(&lines(&app, 110, Instant::now())),
            ["mouse released · v to capture"]
        );
    }

    #[test]
    fn an_uncaptured_start_keeps_its_hints_until_v_releases() {
        let mut app = app();
        app.mouse_captured = false;
        let row = &text(&lines(&app, 110, Instant::now()))[0];
        assert!(row.starts_with("hjkl move · tab view"), "{row:?}");
        assert!(!row.contains("mouse released"), "{row:?}");

        app.hints = HintMode::Hidden;
        assert_eq!(height(&app, 110), 0);

        app.hints = HintMode::Short;
        app.apply(Action::ToggleCapture);
        app.mouse_captured = true;
        app.apply(Action::ToggleCapture);
        app.mouse_captured = false;
        let row = &text(&lines(&app, 110, Instant::now()))[0];
        assert!(row.starts_with("mouse released · v to capture"), "{row:?}");
    }

    #[test]
    fn the_plan_list_names_only_the_keys_that_work_there() {
        let mut app = app();
        app.apply(Action::SwitchSurface(Surface::Plan));
        app.hints = HintMode::Full;
        let rows = text(&lines(&app, 200, Instant::now())).join(" · ");
        for want in [
            "j/k move",
            "PgUp/Dn page",
            "tab section",
            "enter details",
            "b links",
            "bksp back",
            "1-7 surface",
            "y/Y copy",
        ] {
            assert!(rows.contains(want), "{want}: {rows}");
        }
        for item_only in ["space", "m actions", "e classify", "u undo", "/ search"] {
            assert!(!rows.contains(item_only), "{item_only}: {rows}");
        }
    }

    #[test]
    fn enter_opens_a_needs_you_row_and_shows_details_on_an_input_record() {
        let mut app = app();
        app.apply(Action::SwitchSurface(Surface::Inbox));
        app.hints = HintMode::Full;
        let needs = crate::surface::needs_of(&fixture());
        let first = needs.first().expect("a needs-you row").id.clone();
        app.inbox.set_needs(needs);
        app.inbox.select_row(&first);
        assert!(app.inbox.cursor_need().is_some());
        let rows = text(&lines(&app, 200, Instant::now())).join(" · ");
        assert!(rows.contains("enter open"), "{rows}");
        assert!(!rows.contains("enter details"), "{rows}");
    }

    #[test]
    fn modals_pin_no_keys_hint() {
        let mut app = app();
        app.legend_open = true;
        assert_eq!(text(&lines(&app, 110, Instant::now())), ["? close legend"]);
    }

    #[test]
    fn the_links_list_lists_its_own_keys_and_tasks_offer_b() {
        let mut app = app();
        app.hints = HintMode::Full;
        let rows = text(&lines(&app, 200, Instant::now())).join(" · ");
        assert!(rows.contains("b links"), "{rows}");

        app.apply(Action::Select(5));
        app.apply(Action::ToggleLinks);
        assert_eq!(
            text(&lines(&app, 110, Instant::now())),
            ["j/k move · enter open · esc close"]
        );
    }

    #[test]
    fn the_theme_picker_lists_its_own_keys() {
        let mut app = app();
        app.apply(Action::ToggleThemes);
        assert!(app.theme_picker.is_some());
        assert_eq!(
            text(&lines(&app, 110, Instant::now())),
            ["j/k preview · enter keep · esc revert"]
        );
    }
}
