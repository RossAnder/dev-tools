//! The header strip: flow identity, progress, follow state, running agents and the surface tabs.

use ratatui::Frame;
use ratatui::layout::Rect;
use ratatui::style::Style;
use ratatui::text::{Line, Span};
use ratatui::widgets::Paragraph;

use crate::app::App;
use crate::ledger::{Seen, StatusClass};
use crate::model::{AgentStatus, TaskStatus};
use crate::surface::Surface;

/// The second row's text: the source error, else the config warning.
fn second_row(app: &App) -> Option<Line<'static>> {
    let text = app.source_error.as_ref().or(app.warning.as_ref())?;
    Some(Line::from(Span::styled(
        format!("! {text}"),
        app.theme.warning,
    )))
}

/// The identity row and the surface tabs, plus a row when there is an error or a
/// warning to show. A `compact` header folds the tabs into its one row.
pub(crate) fn height(app: &App, compact: bool) -> u16 {
    u16::try_from(rows(app, compact).len()).unwrap_or(u16::MAX)
}

/// The cells a tab covers on its row: its first column and its width.
type TabCells = (usize, usize, Surface);

/// A header row and the tabs drawn on it.
struct Row {
    line: Line<'static>,
    tabs: Vec<TabCells>,
}

impl From<Line<'static>> for Row {
    fn from(line: Line<'static>) -> Row {
        Row {
            line,
            tabs: Vec::new(),
        }
    }
}

fn rows(app: &App, compact: bool) -> Vec<Row> {
    let mut rows = if compact {
        vec![compact_row(app)]
    } else {
        vec![first_row(app).into(), tabs_row(app)]
    };
    rows.extend(second_row(app).map(Row::from));
    rows
}

/// Appends `tab` to `spans`, recording the cells it covers.
fn push_tab(
    spans: &mut Vec<Span<'static>>,
    tabs: &mut Vec<TabCells>,
    surface: Surface,
    tab: Vec<Span<'static>>,
) {
    let start = spans.iter().map(Span::width).sum();
    let width = tab.iter().map(Span::width).sum();
    spans.extend(tab);
    tabs.push((start, width, surface));
}

/// A tab's count text: open rows, what waits on the user in the Inbox (its unanswered
/// questions and needs-you rows) marked `?`, and Plan's health rows plus open handovers.
/// `None` is Tasks, which has no count.
fn tab_count(app: &App, surface: Surface) -> Option<TabCount> {
    let count = match surface {
        Surface::Tasks => return None,
        Surface::Plan if app.plan.has_plan => TabCount::Count(app.plan.count().to_string()),
        Surface::Plan => TabCount::Missing,
        Surface::Inbox => app.inbox_unanswered().map_or(TabCount::Unread, |n| {
            TabCount::Count(if n > 0 {
                format!("{n}?")
            } else {
                n.to_string()
            })
        }),
        _ => match app.items.get(&surface) {
            None => TabCount::Missing,
            Some(state) => match state.revision {
                Seen::Unread => TabCount::Unread,
                Seen::Missing => TabCount::Missing,
                Seen::At(_) => {
                    let open = state
                        .rows
                        .iter()
                        .filter(|row| row.class == StatusClass::Live);
                    TabCount::Count(open.count().to_string())
                }
            },
        },
    };
    Some(count)
}

/// What a surface tab shows after its label.
enum TabCount {
    /// The ledger has not been read yet.
    Unread,
    /// The ledger was read and its file does not exist.
    Missing,
    Count(String),
}

impl TabCount {
    fn is_missing(&self) -> bool {
        matches!(self, TabCount::Missing)
    }

    fn text(self) -> Option<String> {
        match self {
            TabCount::Count(text) => Some(text),
            TabCount::Unread | TabCount::Missing => None,
        }
    }
}

/// The active tab is flooded; a tab whose ledger is absent is faded.
fn tab_style(app: &App, surface: Surface, absent: bool) -> Style {
    if app.surface == surface {
        app.theme.surface_tab_active
    } else if absent {
        app.theme.tab_empty
    } else {
        app.theme.surface_tab
    }
}

/// The `+N` arrivals since the surface was last on screen, when there are any, over
/// the tab's own `style`. Plan rebuilds on every snapshot, so it never shows one.
fn arrival_badge(app: &App, surface: Surface, style: Style) -> Option<Span<'static>> {
    let arrived = match surface {
        Surface::Tasks | Surface::Plan => 0,
        Surface::Inbox => app.inbox.new_since_view,
        _ => app
            .items
            .get(&surface)
            .map_or(0, |state| state.new_since_view),
    };
    (arrived > 0).then(|| Span::styled(format!("+{arrived}"), style.patch(app.theme.arrival_badge)))
}

/// ` Tasks   Backlog 12 +3   Inbox 4 …`: every tab padded a cell either side, so the
/// current one's fill is centred on its text, and a cell apart. Padding and badge take
/// the tab's style, so the fill runs unbroken across the tab.
fn tabs_row(app: &App) -> Row {
    let mut spans = Vec::new();
    let mut tabs = Vec::new();
    for surface in Surface::ALL {
        if !spans.is_empty() {
            spans.push(Span::raw(" "));
        }
        let count = tab_count(app, surface);
        let style = tab_style(
            app,
            surface,
            count.as_ref().is_some_and(TabCount::is_missing),
        );
        let text = match count.and_then(TabCount::text) {
            Some(count) => format!(" {} {count}", surface.label()),
            None => format!(" {}", surface.label()),
        };
        let mut tab = vec![Span::styled(text, style)];
        if let Some(badge) = arrival_badge(app, surface, style) {
            tab.push(Span::styled(" ", style));
            tab.push(badge);
        }
        tab.push(Span::styled(" ", style));
        push_tab(&mut spans, &mut tabs, surface, tab);
    }
    Row {
        line: Line::from(spans),
        tabs,
    }
}

/// `Rv12+3 Op4 PR Bl6 In2? Pl3`: every tab but Tasks by its two-letter
/// [`Surface::short`] label, appended to the compact row's `spans`.
fn compact_tabs(app: &App, spans: &mut Vec<Span<'static>>, tabs: &mut Vec<TabCells>) {
    let mut first = true;
    for surface in Surface::ALL {
        let Some(count) = tab_count(app, surface) else {
            continue;
        };
        if !first {
            spans.push(Span::raw(" "));
        }
        first = false;
        let style = tab_style(app, surface, count.is_missing());
        let count = count.text().unwrap_or_default();
        let mut tab = vec![Span::styled(format!("{}{count}", surface.short()), style)];
        tab.extend(arrival_badge(app, surface, style));
        push_tab(spans, tabs, surface, tab);
    }
}

/// `slug  3/8  ⟳  1▶  Bl12+3 …`: the first row with the flow status and the words
/// dropped, and the tabs folded in, to fit a narrow pane.
fn compact_row(app: &App) -> Row {
    let snap = &app.snapshot;
    let done = snap
        .tasks
        .iter()
        .filter(|task| task.status == TaskStatus::Done)
        .count();
    let running = snap
        .agents
        .iter()
        .filter(|agent| agent.status == AgentStatus::Running)
        .count();
    let follow = if app.follow {
        Span::styled("⟳", app.theme.in_progress)
    } else {
        Span::styled(format!("⏸+{}", app.pending_changes), app.theme.warning)
    };
    let mut spans = vec![
        Span::styled(snap.slug.clone(), app.theme.slug),
        GAP,
        Span::raw(format!("{done}/{}", snap.tasks.len())),
        GAP,
        follow,
        GAP,
        running_chip(app, format!("{running}▶"), running),
        GAP,
    ];
    let mut tabs = Vec::new();
    compact_tabs(app, &mut spans, &mut tabs);
    Row {
        line: Line::from(spans),
        tabs,
    }
}

fn first_row(app: &App) -> Line<'static> {
    let snap = &app.snapshot;
    let done = snap
        .tasks
        .iter()
        .filter(|task| task.status == TaskStatus::Done)
        .count();
    let running = snap
        .agents
        .iter()
        .filter(|agent| agent.status == AgentStatus::Running)
        .count();

    let mut spans = vec![Span::styled(snap.slug.clone(), app.theme.slug)];
    if !snap.flow_status.is_empty() {
        spans.push(GAP);
        spans.push(Span::styled(
            snap.flow_status.clone(),
            app.theme.status(&snap.flow_status),
        ));
    }
    spans.push(GAP);
    spans.push(Span::raw(format!("{done}/{} done", snap.tasks.len())));
    spans.push(GAP);
    if app.follow {
        spans.push(Span::styled("⟳ follow", app.theme.in_progress));
    } else {
        spans.push(Span::styled(
            format!("⏸ paused (+{})", app.pending_changes),
            app.theme.warning,
        ));
    }
    spans.push(GAP);
    spans.push(running_chip(app, format!("{running} running"), running));
    Line::from(spans)
}

/// Separators stay unstyled so no chip's background runs into them.
const GAP: Span<'static> = Span {
    style: ratatui::style::Style::new(),
    content: std::borrow::Cow::Borrowed("  "),
};

/// The running-agents count, as a chip while any agent runs.
fn running_chip(app: &App, text: String, running: usize) -> Span<'static> {
    if running > 0 {
        super::chip(&text, app.theme.agent_chip)
    } else {
        Span::styled(text, app.theme.secondary)
    }
}

/// Returns each tab's on-screen rect, clipped to `area`, for mouse hits.
pub(crate) fn render(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    compact: bool,
) -> Vec<(Rect, Surface)> {
    let rows = rows(app, compact);
    let mut targets = Vec::new();
    for (row, y) in rows.iter().zip(area.y..area.bottom()) {
        for &(start, width, surface) in &row.tabs {
            let x = usize::from(area.x) + start;
            let Ok(x) = u16::try_from(x) else { continue };
            if x >= area.right() {
                continue;
            }
            let width = u16::try_from(width)
                .unwrap_or(u16::MAX)
                .min(area.right() - x);
            targets.push((Rect::new(x, y, width, 1), surface));
        }
    }
    let lines: Vec<Line<'static>> = rows.into_iter().map(|row| row.line).collect();
    frame.render_widget(Paragraph::new(lines), area);
    targets
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;
    use crate::ledger::ItemRow;
    use crate::model::fixture;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    fn draw(app: &App) -> Vec<String> {
        draw_as(app, false)
    }

    fn draw_as(app: &App, compact: bool) -> Vec<String> {
        let mut terminal = Terminal::new(TestBackend::new(100, 3)).expect("terminal");
        terminal
            .draw(|frame| {
                render(frame, frame.area(), app, compact);
            })
            .expect("draw");
        let buffer = terminal.backend().buffer().clone();
        (0..3)
            .map(|y| {
                (0..100)
                    .map(|x| buffer[(x, y)].symbol().to_string())
                    .collect::<String>()
                    .trim_end()
                    .to_string()
            })
            .collect()
    }

    #[test]
    fn the_first_row_shows_identity_progress_follow_and_agents() {
        let app = App::new(fixture(), &Config::default());
        let rows = draw(&app);
        for want in [
            "demo-flow",
            "in-progress",
            "3/8 done",
            "⟳ follow",
            "1 running",
        ] {
            assert!(
                rows[0].contains(want),
                "{want:?} missing from {:?}",
                rows[0]
            );
        }
        assert_eq!(rows[2], "", "{rows:?}");
        assert_eq!(height(&app, false), 2);
    }

    #[test]
    fn a_source_error_takes_a_third_row() {
        let mut app = App::new(fixture(), &Config::default());
        app.source_error = Some("parse failed".to_string());
        assert_eq!(height(&app, false), 3);
        assert!(draw(&app)[2].contains("parse failed"));
    }

    fn rows_of(statuses: &[&str]) -> Vec<ItemRow> {
        statuses
            .iter()
            .enumerate()
            .map(|(n, status)| ItemRow {
                id: format!("R{n}"),
                status: (*status).to_string(),
                class: StatusClass::of(status),
                ..ItemRow::default()
            })
            .collect()
    }

    fn load(app: &mut App, surface: Surface, rows: Vec<ItemRow>, revision: Option<&str>) {
        let state = app.items.get_mut(&surface).expect("an item surface");
        state.set_rows(rows, revision);
    }

    #[test]
    fn surface_tabs_show_counts_and_badges() {
        let mut app = App::new(fixture(), &Config::default());
        load(
            &mut app,
            Surface::Backlog,
            rows_of(&["open", "resolved", "promoted"]),
            Some("b1"),
        );
        app.inbox.new_since_view = 3;
        app.surface = Surface::Backlog;

        let rows = draw(&app);
        assert_eq!(rows[1], " Tasks   Backlog 1   Inbox +3   Plan 4");
        assert!(
            draw_as(&app, true)[0].ends_with("  Bl1 In+3 Pl4"),
            "{:?}",
            draw_as(&app, true)[0]
        );

        let mut terminal = Terminal::new(TestBackend::new(100, 3)).expect("terminal");
        let mut tabs = Vec::new();
        terminal
            .draw(|frame| tabs = render(frame, frame.area(), &app, false))
            .expect("draw");
        let buffer = terminal.backend().buffer();
        let column = |needle: &str| {
            let at = rows[1].find(needle).expect("on the tabs row");
            u16::try_from(rows[1][..at].chars().count()).expect("column")
        };
        let active = column("Backlog");
        assert_eq!(
            buffer[(active, 1)].fg,
            app.theme.surface_tab_active.fg.expect("a colour"),
            "the active tab"
        );
        let fill = app.theme.surface_tab_active.bg.expect("a fill");
        let end = active + u16::try_from("Backlog 1".len()).expect("width");
        assert_eq!(buffer[(active - 1, 1)].bg, fill, "a padding cell before");
        assert_eq!(buffer[(end, 1)].bg, fill, "a padding cell after");
        assert_ne!(buffer[(active - 2, 1)].bg, fill, "the gap is not filled");
        assert_ne!(buffer[(end + 1, 1)].bg, fill);
        assert_eq!(
            buffer[(column("Inbox"), 1)].fg,
            app.theme.surface_tab.fg.expect("a colour"),
            "Inbox is unread, not absent"
        );
        assert_ne!(buffer[(column("Inbox"), 1)].bg, fill);
        assert_eq!(
            buffer[(column("+3"), 1)].fg,
            app.theme.arrival_badge.fg.expect("a colour")
        );

        let backlog = tabs
            .iter()
            .find(|(_, surface)| *surface == Surface::Backlog)
            .map(|(rect, _)| *rect)
            .expect("a tab rect");
        assert_eq!((backlog.x, backlog.y), (active - 1, 1));
        assert_eq!(backlog.width, end + 1 - (active - 1), "the padded tab");
        assert_eq!(tabs.len(), Surface::ALL.len());
    }

    #[test]
    fn the_compact_row_records_its_folded_tabs() {
        let app = App::new(fixture(), &Config::default());
        let rows = draw_as(&app, true);
        let mut terminal = Terminal::new(TestBackend::new(100, 3)).expect("terminal");
        let mut tabs = Vec::new();
        terminal
            .draw(|frame| tabs = render(frame, frame.area(), &app, true))
            .expect("draw");
        let surfaces: Vec<Surface> = tabs.iter().map(|(_, s)| *s).collect();
        assert_eq!(
            surfaces,
            [Surface::Backlog, Surface::Inbox, Surface::Plan],
            "Tasks has no folded tab"
        );
        let at = rows[0].find(" In ").expect("the inbox tab") + 1;
        let x = u16::try_from(rows[0][..at].chars().count()).expect("column");
        assert_eq!(tabs[1].0, Rect::new(x, 0, 2, 1));
        let at = rows[0].find(" Pl4").expect("the plan tab") + 1;
        let x = u16::try_from(rows[0][..at].chars().count()).expect("column");
        assert_eq!(tabs[2].0, Rect::new(x, 0, 3, 1));
    }

    #[test]
    fn the_compact_tabs_label_each_surface() {
        let mut snap = fixture();
        snap.plan = None;
        for app in [
            App::new(fixture(), &Config::default()),
            App::new(snap, &Config::default()),
        ] {
            let row = &draw_as(&app, true)[0];
            let labels: Vec<String> = row
                .rsplit("   ")
                .next()
                .expect("the tabs")
                .split(' ')
                .map(|tab| tab.chars().take(2).collect())
                .collect();
            assert_eq!(labels, ["Bl", "In", "Pl"], "{row:?}");
        }
    }

    #[test]
    fn the_plan_tab_counts_and_fades_without_a_plan_store() {
        let mut app = App::new(fixture(), &Config::default());
        app.plan.new_since_view = 2;
        assert!(draw(&app)[1].ends_with("   Plan 4"), "{:?}", draw(&app)[1]);

        let mut snap = fixture();
        snap.plan = None;
        let app = App::new(snap, &Config::default());
        let rows = draw(&app);
        assert!(rows[1].ends_with("   Plan"), "{:?}", rows[1]);
        let mut terminal = Terminal::new(TestBackend::new(100, 3)).expect("terminal");
        terminal
            .draw(|frame| {
                render(frame, frame.area(), &app, false);
            })
            .expect("draw");
        let x = u16::try_from(rows[1].chars().count() - "Plan".len()).expect("column");
        assert_eq!(
            terminal.backend().buffer()[(x, 1)].fg,
            app.theme.tab_empty.fg.expect("a colour")
        );
    }

    #[test]
    fn apply_inputs_updates_the_inbox_badge() {
        use crate::ledger::{InputRow, Inputs};
        let record = |id: &str, kind: &str, status: &str| InputRow {
            id: id.to_string(),
            kind: kind.to_string(),
            status: status.to_string(),
            ..InputRow::default()
        };
        let inputs = |revision: &str, rows: Vec<InputRow>| Inputs {
            path: ".claude/inputs.toml".to_string(),
            revision: Some(revision.to_string()),
            rows,
        };
        let mut snap = fixture();
        snap.plan = None;
        let mut app = App::new(snap, &Config::default());
        let t0 = std::time::Instant::now();
        app.apply_inputs(inputs("v1", vec![record("I1", "note", "new")]), t0);
        assert!(
            draw(&app)[1].ends_with("Inbox 0   Plan"),
            "{:?}",
            draw(&app)[1]
        );

        let rows = vec![
            record("I1", "note", "new"),
            record("I2", "question", "new"),
            record("I3", "question", "handled"),
        ];
        app.apply_inputs(inputs("v2", rows.clone()), t0);
        assert!(
            draw(&app)[1].ends_with("Inbox 1? +2   Plan"),
            "{:?}",
            draw(&app)[1]
        );
        assert!(draw_as(&app, true)[0].ends_with(" In1?+2 Pl"));

        // The fixture's plan store adds a parked task, an open handover and a report
        // entry to the same count, and they arrive as no badge.
        let mut app = App::new(fixture(), &Config::default());
        app.apply_inputs(inputs("v1", vec![record("I1", "note", "new")]), t0);
        assert!(
            draw(&app)[1].ends_with("Inbox 3?   Plan 4"),
            "{:?}",
            draw(&app)[1]
        );
        app.apply_inputs(inputs("v2", rows), t0);
        assert!(
            draw(&app)[1].ends_with("Inbox 4? +2   Plan 4"),
            "{:?}",
            draw(&app)[1]
        );
        assert!(draw_as(&app, true)[0].ends_with(" In4?+2 Pl4"));
    }

    #[test]
    fn the_compact_header_is_one_short_row_unless_something_is_wrong() {
        let mut app = App::new(fixture(), &Config::default());
        let rows = draw_as(&app, true);
        assert_eq!(rows[0], "demo-flow  3/8  ⟳   1▶   Bl In Pl4");
        assert_eq!(rows[1], "");
        assert_eq!(height(&app, true), 1);

        app.follow = false;
        app.pending_changes = 2;
        app.warning = Some("unknown config key".to_string());
        let rows = draw_as(&app, true);
        assert!(rows[0].contains("⏸+2"), "{:?}", rows[0]);
        assert!(rows[1].contains("unknown config key"));
        assert_eq!(height(&app, true), 2);
    }

    #[test]
    fn the_running_chip_is_padded_evenly_and_its_gap_is_unstyled() {
        let app = App::new(fixture(), &Config::default());
        let mut terminal = Terminal::new(TestBackend::new(100, 2)).expect("terminal");
        terminal
            .draw(|frame| {
                render(frame, frame.area(), &app, false);
            })
            .expect("draw");
        let buffer = terminal.backend().buffer();
        let row: Vec<&str> = (0..100).map(|x| buffer[(x, 0)].symbol()).collect();
        let start = (0..row.len())
            .find(|&x| row[x..].iter().take(9).copied().collect::<String>() == "1 running")
            .expect("the chip");
        let first = u16::try_from(start).expect("column");
        let last = first + 8;
        let bg = app.theme.agent_chip.bg.expect("a background");
        assert_eq!(buffer[(first - 1, 0)].bg, bg, "one padding cell before");
        assert_eq!(buffer[(last + 1, 0)].bg, bg, "one padding cell after");
        assert_ne!(buffer[(first - 2, 0)].bg, bg, "the gap is not painted");
    }

    #[test]
    fn a_paused_follow_counts_pending_changes() {
        let mut app = App::new(fixture(), &Config::default());
        app.follow = false;
        app.pending_changes = 3;
        let rows = draw(&app);
        assert!(rows[0].contains("⏸ paused (+3)"), "{:?}", rows[0]);
        assert!(!rows[0].contains("⟳ follow"));
    }

    #[test]
    fn a_source_error_outranks_a_warning() {
        let mut app = App::new(fixture(), &Config::default());
        app.warning = Some("unknown config key".to_string());
        assert!(draw(&app)[2].contains("unknown config key"));

        let error = "parse .claude/flows/demo-flow/tasks.toml: expected `=` at line 4";
        app.source_error = Some(error.to_string());
        let rows = draw(&app);
        assert!(rows[2].contains(error), "{:?}", rows[2]);
        assert!(!rows[2].contains("unknown config key"));
    }
}
