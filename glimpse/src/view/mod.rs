//! Frame composition: header, the active view, panels, overlays and the key-hint footer.
//!
//! Density decides where the panels go. Comfortable docks them beside or below the view
//! at `app.panel_percent` of the body, and the panel's near border is the drag handle;
//! compact gives the view the whole body and draws the panels as a centred modal over
//! it. Each frame records its density, split, layers column width and scroll, the details
//! scroll bounds and the mouse regions back into `app`.

pub(crate) mod activity;
pub(crate) mod details;
pub(crate) mod doc;
pub(crate) mod doc_view;
pub(crate) mod ego;
pub(crate) mod fmt;
pub(crate) mod footer;
pub(crate) mod form;
pub(crate) mod header;
pub(crate) mod inbox;
pub(crate) mod items;
pub(crate) mod layers;
pub(crate) mod legend;
pub(crate) mod links;
pub(crate) mod markdown;
pub(crate) mod panel;
pub(crate) mod plan;
pub(crate) mod plan_details;
pub(crate) mod selector;
pub(crate) mod table;
pub(crate) mod task_spec;
pub(crate) mod themes;

use std::time::{Instant, SystemTime};

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout, Rect};
use ratatui::text::Span;
use ratatui::widgets::{Block, Clear};

use crate::actions::Overlay;
use crate::app::{App, Navigator, Regions};
use crate::config::{Config, Density, Orientation, Split, ViewKind, aspect};
use crate::diagram::{self, DiagramCache};
use crate::model::{Task, TaskStatus};
use crate::surface::{HeaderKey, Surface};
use crate::transcript::TailView;

pub(crate) fn text_width(s: &str) -> usize {
    Span::raw(s).width()
}

/// `s` cut to at most `max` cells, ending in `…` when anything was cut.
pub(crate) fn truncate(s: &str, max: usize) -> String {
    if text_width(s) <= max {
        return s.to_string();
    }
    if max == 0 {
        return String::new();
    }
    let mut out = String::new();
    let mut used = 0;
    for c in s.chars() {
        let w = text_width(c.encode_utf8(&mut [0; 4]));
        if used + w > max - 1 {
            break;
        }
        out.push(c);
        used += w;
    }
    out.push('…');
    out
}

/// `implement-deep` gives `ID`, `Explore` gives `E`; at most two letters.
pub(crate) fn initials(agent_type: &str) -> String {
    let letters: String = agent_type
        .split(['-', '_', ' '])
        .filter_map(|word| word.chars().next())
        .flat_map(char::to_uppercase)
        .take(2)
        .collect();
    if letters.is_empty() {
        "?".to_string()
    } else {
        letters
    }
}

/// How a frame scrolls a list: as the wheel left it, with the selection a third of
/// the way in (follow), or as little as keeps the selection clear of the edges.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Place {
    Pinned,
    Jump,
    Step,
}

impl Place {
    /// An item list has no follow, so it only steps or stays pinned.
    pub(crate) fn of_list(pinned: bool) -> Place {
        if pinned { Place::Pinned } else { Place::Step }
    }
}

/// First entry of a `view`-long window over `len` entries, starting from `offset`. A
/// jump puts `at` a third of the way in, so twice as much of what follows it shows as of
/// what precedes it; a step moves only as far as keeps a couple of entries behind `at`
/// and a third of the window ahead of it.
pub(crate) fn place(
    offset: usize,
    at: Option<usize>,
    len: usize,
    view: usize,
    how: Place,
) -> usize {
    if view == 0 || len <= view {
        return 0;
    }
    let max = len - view;
    let start = match (at, how) {
        (Some(at), Place::Jump) => at.saturating_sub(view / 3),
        (Some(at), Place::Step) => {
            let behind = (view / 4).min(2);
            let ahead = view / 3;
            let low = (at + ahead + 1).saturating_sub(view);
            let high = at.saturating_sub(behind).max(low);
            offset.clamp(low, high)
        }
        (None, _) | (_, Place::Pinned) => offset,
    };
    start.min(max)
}

/// Rows an activity-only modal needs: borders, the status row and every shown entry.
const ACTIVITY_ROWS: u16 = activity::SHOWN_ENTRIES as u16 + 3;

/// Where the panels go this frame.
enum Panels {
    None,
    /// The panel rect, and the divider strip a drag resizes from when the view shares
    /// the body.
    Docked(Rect, Option<Rect>),
    Modal(Rect),
}

/// Draws one frame and installs the active view's navigator into `app`.
///
/// `tail` is drawn as it stands: pointing it at the activity agent's transcript and
/// reading it are the caller's job, so a frame never touches the filesystem.
pub(crate) fn render(
    frame: &mut Frame,
    app: &mut App,
    config: &Config,
    cache: &mut DiagramCache,
    tail: &TailView,
) {
    let area = frame.area();
    let density = app.density.resolve(area.width, config.compact_below);
    app.resolved_density = density;
    let compact = density == Density::Compact;
    let now = Instant::now();
    let [head, full_body, foot] = Layout::vertical([
        Constraint::Length(header::height(app, compact, area.height)),
        Constraint::Min(0),
        Constraint::Length(footer::height(app, area.width)),
    ])
    .areas(area);
    let body = if compact {
        full_body
    } else {
        gutter(full_body)
    };

    let (view_area, panels) = split_body(app, config, body, density);
    let orientation_area = view_area.unwrap_or(body);
    let orientation = app.orientation_override.unwrap_or_else(|| {
        config.orientation.resolve(
            aspect(
                orientation_area.width,
                orientation_area.height,
                app.cell_aspect,
            ),
            config.orientation_threshold,
        )
    });
    app.resolved_orientation = orientation;

    let tabs = header::render(frame, head, app, compact, area.height);
    cache.set_implied(app.show_implied);
    let hits = match view_area {
        Some(view_area) => draw_surface(frame, view_area, app, orientation, cache),
        None => Hits::default(),
    };
    app.scroll_nudge = (0, 0);
    let (panel_area, modal, divider) = match panels {
        Panels::None => (None, None, None),
        Panels::Docked(rect, divider) => (Some(rect), None, divider),
        Panels::Modal(rect) => {
            frame.render_widget(Clear, rect);
            (Some(rect), Some(rect), None)
        }
    };
    let details = panel_area.and_then(|rect| draw_panels(frame, rect, app, tail, modal.is_some()));
    if app.dragging
        && let Some(edge) = divider
    {
        frame.buffer_mut().set_style(edge, app.theme.selection_mark);
    }
    if let Some((rect, height)) = details {
        let page = Block::bordered().inner(rect).height;
        app.details_page = page;
        app.details_max_scroll = height.saturating_sub(page);
        app.details_scroll = app.details_scroll.min(app.details_max_scroll);
    }
    app.regions = Regions {
        view: view_area,
        details: details.map(|(rect, _)| rect),
        modal,
        tasks: hits.tasks,
        items: hits.items,
        headers: hits.headers,
        ids: hits.ids,
        tabs,
        body,
        divider,
        links: Vec::new(),
    };
    let form_open = app.overlay.as_ref().and_then(Overlay::form).is_some();
    if app.selector_open
        || app.legend_open
        || app.theme_picker.is_some()
        || app.links.is_some()
        || form_open
    {
        // The footer keeps full strength: it carries the open overlay's keys.
        let behind = Rect {
            height: foot.y.saturating_sub(area.y),
            ..area
        };
        frame.buffer_mut().set_style(behind, app.theme.backdrop);
    }
    // After the body and the backdrop: with hints hidden, a notice draws over the body.
    footer::render(frame, foot, full_body, app, now);
    if app.selector_open {
        selector::render(frame, area, app);
    }
    if app.legend_open {
        legend::render(frame, area, app);
    }
    if app.theme_picker.is_some() {
        themes::render(frame, area, app);
    }
    if app.links.is_some() {
        links::render(frame, area, app);
    }
    // The filter prompt is drawn in the item list's facet row, not as a modal.
    if let Some(form) = app.overlay.as_ref().and_then(Overlay::form) {
        form::render(frame, area, form, &app.theme);
    }

    let nav = navigator(app, orientation, cache);
    app.nav = Some(nav);
}

/// `body` less a blank column on the left, the comfortable-density gutter.
fn gutter(body: Rect) -> Rect {
    let inset = body.width.min(1);
    Rect {
        x: body.x + inset,
        width: body.width - inset,
        ..body
    }
}

/// The view's rect and where the panels go. Compact density leaves the view the whole
/// body under a modal a cell in from each edge; an activity-only modal is only as tall as
/// its entries. Comfortable panels sit beside a landscape body and below a portrait one
/// (see [`crate::config::SplitPref::resolve`]) unless `|` has pinned them, and
/// full-screen details leave no room for the view.
fn split_body(
    app: &mut App,
    config: &Config,
    body: Rect,
    density: Density,
) -> (Option<Rect>, Panels) {
    let panels = app.details_open || app.activity_open;
    if !panels {
        return (Some(body), Panels::None);
    }
    if density == Density::Compact {
        let width = body.width.saturating_sub(2).max(body.width.min(20));
        let tall = body.height.saturating_sub(2).max(body.height.min(8));
        let height = if app.details_open {
            tall
        } else {
            tall.min(ACTIVITY_ROWS)
        };
        let modal = body.centered(Constraint::Length(width), Constraint::Length(height));
        return (Some(body), Panels::Modal(modal));
    }
    if app.details_open && app.details_fullscreen {
        return (None, Panels::Docked(body, None));
    }
    let split = app.split_override.unwrap_or_else(|| {
        config.panel_split.resolve(
            aspect(body.width, body.height, app.cell_aspect),
            config.panel_split_threshold,
            app.resolved_split,
        )
    });
    app.resolved_split = Some(split);
    let percent = |span: u16| -> u16 {
        let share = u32::from(span) * u32::from(app.panel_percent) / 100;
        u16::try_from(share).unwrap_or(span).min(span)
    };
    match split {
        Split::Beside => {
            let panel = percent(body.width);
            let view = body.width - panel;
            let view_rect = Rect::new(body.x, body.y, view, body.height);
            let panel_rect = Rect::new(body.x + view, body.y, panel, body.height);
            let divider = Rect::new(panel_rect.x, body.y, panel.min(1), body.height);
            (Some(view_rect), Panels::Docked(panel_rect, Some(divider)))
        }
        Split::Below => {
            let panel = percent(body.height);
            let view = body.height - panel;
            let view_rect = Rect::new(body.x, body.y, body.width, view);
            let panel_rect = Rect::new(body.x, body.y + view, body.width, panel);
            let divider = Rect::new(body.x, panel_rect.y, body.width, panel.min(1));
            (Some(view_rect), Panels::Docked(panel_rect, Some(divider)))
        }
    }
}

/// `text` on a filled background with one cell of padding either side; neighbours
/// separate from it with unstyled spans, so the fill stays centred on the text.
pub(crate) fn chip(text: &str, style: ratatui::style::Style) -> Span<'static> {
    Span::styled(format!(" {text} "), style)
}

/// The glyph and style a row's status mark draws: a pending row's frontier state, any
/// other row's status.
pub(crate) fn status_mark(app: &App, task: &Task) -> (&'static str, ratatui::style::Style) {
    match app.index.frontier_state(&app.snapshot, task.id) {
        Some(state) => (state.glyph(), app.theme.frontier(state)),
        None => (task.status.glyph(), app.theme.status(task.status.as_str())),
    }
}

/// How loud a task's effort mark is: the worst notice its status or record holds.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Notice {
    /// A deviation, a deferral, an escalated or retried completion, a timed-out check.
    Warning,
    /// A failed status, completion or verification.
    Danger,
}

pub(crate) fn notice(app: &App, task: &Task) -> Option<Notice> {
    let mut worst = (task.status == TaskStatus::Failed).then_some(Notice::Danger);
    for entry in app.index.record_entries(&app.snapshot, task.id) {
        let level = match entry.entry_type.as_str() {
            "deviation" | "deferral" => Some(Notice::Warning),
            "verification" => match entry.outcome.as_str() {
                "fail" => Some(Notice::Danger),
                "timeout" => Some(Notice::Warning),
                _ => None,
            },
            "task-completion" if entry.status == "failed" => Some(Notice::Danger),
            "task-completion" if !entry.escalation_reason.is_empty() || entry.retries > 0 => {
                Some(Notice::Warning)
            }
            _ => None,
        };
        worst = worst.max(level);
    }
    worst
}

/// The effort mark's colour when [`notice`] finds one.
pub(crate) fn notice_style(app: &App, task: &Task) -> Option<ratatui::style::Style> {
    notice(app, task).map(|level| match level {
        Notice::Warning => app.theme.effort_warning,
        Notice::Danger => app.theme.effort_danger,
    })
}

/// What the current surface's body drew that a click can hit.
#[derive(Default)]
struct Hits {
    tasks: Vec<layers::Target>,
    items: Vec<items::Target>,
    headers: Vec<(Rect, HeaderKey)>,
    ids: Vec<items::Target>,
}

impl Hits {
    fn of(drawn: items::Drawn) -> Hits {
        Hits {
            tasks: Vec::new(),
            items: drawn.targets,
            headers: drawn.headers,
            ids: drawn.ids,
        }
    }
}

/// The current surface's body: Tasks draws the active view, an item surface its list.
fn draw_surface(
    frame: &mut Frame,
    area: Rect,
    app: &mut App,
    orientation: Orientation,
    cache: &mut DiagramCache,
) -> Hits {
    match app.surface {
        Surface::Tasks => Hits {
            tasks: draw_view(frame, area, app, orientation, cache),
            ..Hits::default()
        },
        Surface::Inbox => {
            let drawn = inbox::render(frame.buffer_mut(), area, app);
            app.inbox.scroll = drawn.scroll;
            app.inbox.page = drawn.page;
            Hits::of(drawn)
        }
        Surface::Review | Surface::Optimise | Surface::PlanReview | Surface::Backlog => {
            let drawn = items::render(frame.buffer_mut(), area, app);
            if let Some(at) = items::prompt_cursor(area, app) {
                frame.set_cursor_position(at);
            }
            if let Some(state) = app.items.get_mut(&app.surface) {
                state.scroll = drawn.scroll;
                state.page = drawn.page;
            }
            Hits::of(drawn)
        }
        Surface::Plan => {
            let drawn = plan::render(frame.buffer_mut(), area, app);
            app.plan.scroll = drawn.scroll;
            app.plan.page = drawn.page;
            Hits::of(drawn)
        }
    }
}

fn draw_view(
    frame: &mut Frame,
    area: Rect,
    app: &mut App,
    orientation: Orientation,
    cache: &mut DiagramCache,
) -> Vec<layers::Target> {
    match app.view {
        ViewKind::Layers => {
            let drawn = layers::render(frame.buffer_mut(), area, app, orientation);
            app.layers_scroll = drawn.scroll;
            if let Some(column) = drawn.column {
                app.resolved_column = column;
            }
            drawn.targets
        }
        ViewKind::Ego => ego::render(frame, area, app, orientation),
        ViewKind::Diagram => {
            diagram::paint::render(frame.buffer_mut(), area, app, orientation, cache)
        }
    }
}

/// Details and activity share the panel rect side by side when it is landscape, else
/// stacked, a cell apart; in a `modal` activity sits under details and takes only the
/// rows its entries need.
/// Returns the details rect and its wrapped content height, when details are drawn.
fn draw_panels(
    frame: &mut Frame,
    area: Rect,
    app: &App,
    tail: &TailView,
    modal: bool,
) -> Option<(Rect, u16)> {
    let now = SystemTime::now();
    match (app.details_open, app.activity_open) {
        (true, true) => {
            let halves = [
                Constraint::Fill(1),
                Constraint::Length(1),
                Constraint::Fill(1),
            ];
            let [first, second] = if modal {
                let activity = ACTIVITY_ROWS.min(area.height / 2);
                Layout::vertical([Constraint::Min(0), Constraint::Length(activity)]).areas(area)
            } else if aspect(area.width, area.height, app.cell_aspect) >= 1.0 {
                let [a, _, b] = Layout::horizontal(halves).areas(area);
                [a, b]
            } else {
                let [a, _, b] = Layout::vertical(halves).areas(area);
                [a, b]
            };
            let height = details::render(frame, first, app, app.details_scroll);
            activity::render(frame, second, app, tail, now);
            Some((first, height))
        }
        (true, false) => {
            let height = details::render(frame, area, app, app.details_scroll);
            Some((area, height))
        }
        (false, true) => {
            activity::render(frame, area, app, tail, now);
            None
        }
        (false, false) => None,
    }
}

/// Built after the frame's `set_implied`, so a diagram move lands on the layout drawn.
fn navigator(app: &App, orientation: Orientation, cache: &mut DiagramCache) -> Box<dyn Navigator> {
    match app.view {
        ViewKind::Layers => layers::navigator(&app.snapshot, &app.index, orientation),
        ViewKind::Ego => Box::new(ego::navigator(app, orientation)),
        ViewKind::Diagram => diagram::navigator(cache, &app.snapshot, &app.index, orientation),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::{Action, Dir};
    use crate::flows::FlowEntry;
    use crate::model::fixture;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    fn app() -> App {
        App::new(fixture(), &Config::default())
    }

    /// Renders one frame at `width` x `height` and returns its rows as text.
    fn draw(app: &mut App, width: u16, height: u16) -> Vec<String> {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).expect("terminal");
        let mut cache = DiagramCache::default();
        let tail = TailView::default();
        terminal
            .draw(|frame| render(frame, app, &Config::default(), &mut cache, &tail))
            .expect("draw");
        let buffer = terminal.backend().buffer();
        (0..height)
            .map(|y| (0..width).map(|x| buffer[(x, y)].symbol()).collect())
            .collect()
    }

    /// The (row, column) where `needle` first appears, the column counted in cells.
    fn find(rows: &[String], needle: &str) -> Option<(usize, usize)> {
        rows.iter().enumerate().find_map(|(y, row)| {
            row.find(needle)
                .map(|byte| (y, row[..byte].chars().count()))
        })
    }

    #[test]
    fn a_horizontal_layers_frame_records_the_column_width_it_drew() {
        let mut app = app();
        app.orientation_override = Some(Orientation::Horizontal);
        assert_eq!(app.resolved_column, 40, "column_max until a frame is drawn");
        draw(&mut app, 160, 30);
        assert!(app.resolved_column < 40, "sized to the titles");
        app.apply(crate::app::Action::ResizeColumns(true));
        assert_eq!(app.column_override, Some(app.resolved_column + 4));
    }

    #[test]
    fn every_view_renders_the_fixture_and_installs_its_navigator() {
        for (view, marker) in [
            (ViewKind::Layers, "Render the rows"),
            (ViewKind::Ego, "Render the rows"),
            (ViewKind::Diagram, "[4]"),
        ] {
            let mut app = app();
            app.view = view;
            let rows = draw(&mut app, 100, 40);
            let screen = rows.join("\n");
            assert!(
                screen.contains(marker),
                "{view:?} draws {marker}:\n{screen}"
            );
            assert!(app.nav.is_some(), "{view:?} installs a navigator");
            assert!(
                rows.last().is_some_and(|row| row.contains("tab view")),
                "{view:?} ends with the key-hint footer"
            );

            app.apply(Action::Move(Dir::Down));
            assert_ne!(
                app.selected,
                Some(4),
                "{view:?}'s navigator moves off task 4"
            );
        }
    }

    #[test]
    fn the_footer_fits_the_width_and_ends_with_the_keys_hint() {
        let mut app = app();
        let rows = draw(&mut app, 110, 40);
        let last = rows.last().expect("a footer row");
        assert!(last.trim_end().ends_with("? keys"), "{last:?}");

        app.hints = crate::config::HintMode::Full;
        let full = draw(&mut app, 60, 40);
        assert!(find(&full, "hjkl move").is_some_and(|(row, _)| row < 39));
        assert!(full[39].trim_end().ends_with("? keys"), "{full:#?}");

        app.hints = crate::config::HintMode::Hidden;
        let hidden = draw(&mut app, 110, 40);
        assert!(find(&hidden, "hjkl move").is_none(), "{hidden:#?}");

        app.hints = crate::config::HintMode::Full;
        app.apply(Action::CycleHints);
        let noticed = draw(&mut app, 110, 40);
        assert_eq!(noticed[39].trim_end(), "hints hidden", "{noticed:#?}");
        assert_eq!(noticed[..39], hidden[..39], "the body keeps its size");
    }

    #[test]
    fn orientation_resolves_from_the_view_area_unless_overridden() {
        let mut app = app();
        draw(&mut app, 120, 30);
        assert_eq!(app.resolved_orientation, Orientation::Horizontal);
        draw(&mut app, 60, 50);
        assert_eq!(app.resolved_orientation, Orientation::Vertical);

        app.orientation_override = Some(Orientation::Horizontal);
        draw(&mut app, 60, 50);
        assert_eq!(app.resolved_orientation, Orientation::Horizontal);
    }

    #[test]
    fn a_narrow_pane_draws_compact_and_details_as_a_modal() {
        let mut app = app();
        let closed = draw(&mut app, 45, 55);
        assert_eq!(app.resolved_density, Density::Compact);
        assert!(closed[0].starts_with("demo-flow  3/8"), "{:?}", closed[0]);
        let (row, _) = find(&closed, "Render the rows").expect("the view");
        assert!(
            row < 20,
            "the view starts under a one-row header, row {row}"
        );
        assert!(!app.regions.tasks.is_empty(), "layers rows are clickable");

        app.apply(Action::Details);
        let open = draw(&mut app, 45, 55);
        let (row, col) = find(&open, "#4 Render the rows").expect("modal title");
        assert!(
            row <= 3 && col <= 4,
            "the modal fills the body, at {row},{col}"
        );
        let modal = app.regions.modal.expect("a modal");
        assert_eq!((modal.width, modal.height), (43, 51));
        assert_eq!(app.details_page, 49, "the modal's inner height");
        let footer = open.last().expect("a footer");
        assert!(footer.contains("y/Y copy · v select text"), "{footer:?}");
        let wide = draw(&mut app, 60, 55);
        let footer = wide.last().expect("a footer");
        assert!(footer.contains("J/K scroll"), "{footer:?}");

        app.apply(Action::Details);
        assert!(!app.details_open, "Enter closes the modal");
    }

    #[test]
    fn a_click_on_an_ego_entry_selects_it() {
        use crate::keys;
        use ratatui::crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

        let mut app = app();
        app.view = ViewKind::Ego;
        let rows = draw(&mut app, 45, 55);
        let (row, col) = find(&rows, "7 Assemble").expect("a dependent");
        let click = MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: u16::try_from(col).expect("column"),
            row: u16::try_from(row).expect("row"),
            modifiers: KeyModifiers::NONE,
        };
        let action = keys::mouse(click, &app).expect("the row is a target");
        assert_eq!(action, Action::Select(7));
        app.apply(action);
        assert_eq!(app.selected, Some(7));
    }

    #[test]
    fn density_can_be_pinned_against_the_width() {
        let mut app = app();
        app.density = crate::config::DensityPref::Fixed(Density::Comfortable);
        app.apply(Action::Details);
        let rows = draw(&mut app, 45, 55);
        assert_eq!(app.resolved_density, Density::Comfortable);
        assert!(app.regions.modal.is_none());
        let (row, _) = find(&rows, "#4 Render the rows").expect("docked details");
        assert!(row > 25, "docked below the view, row {row}");

        app.density = crate::config::DensityPref::Fixed(Density::Compact);
        draw(&mut app, 200, 50);
        assert!(app.regions.modal.is_some(), "compact holds on a wide pane");
    }

    #[test]
    fn the_docked_panel_takes_the_adjusted_share() {
        let mut app = app();
        app.apply(Action::Details);
        let col_at = |app: &mut App| {
            let rows = draw(app, 120, 30);
            find(&rows, "#4 Render the rows").expect("details").1
        };
        let default = col_at(&mut app);
        app.apply(Action::ResizePanel(true));
        app.apply(Action::ResizePanel(true));
        let wider = col_at(&mut app);
        assert!(wider + 10 <= default, "{wider} vs {default}");
    }

    #[test]
    fn details_scroll_is_clamped_by_the_frame_and_drawn() {
        let mut app = app();
        app.selected = Some(3);
        app.apply(Action::Details);
        draw(&mut app, 120, 16);
        assert!(app.details_max_scroll > 0, "task 3 overflows a short panel");
        app.apply(Action::ScrollDetails(crate::app::Scroll::Bottom));
        assert_eq!(app.details_scroll, app.details_max_scroll);
        let rows = draw(&mut app, 120, 16);
        let height = app.details_max_scroll + app.details_page;
        let counter = format!(" {}/{height} ", app.details_scroll + 1);
        assert!(rows.iter().any(|row| row.contains(&counter)), "{rows:#?}");
    }

    #[test]
    fn details_split_beside_a_wide_body_and_below_a_tall_one() {
        let mut app = app();
        app.density = crate::config::DensityPref::Fixed(Density::Comfortable);
        app.apply(Action::Details);

        let wide = draw(&mut app, 120, 30);
        let (row, col) = find(&wide, "#4 Render the rows").expect("details title, wide");
        assert!(
            row <= 4,
            "beside: the panel starts under the header, row {row}"
        );
        assert!(col > 60, "beside: the panel is on the right, column {col}");

        let tall = draw(&mut app, 60, 50);
        let (row, col) = find(&tall, "#4 Render the rows").expect("details title, tall");
        assert!(row > 25, "below: the panel is in the lower half, row {row}");
        assert!(col < 5, "below: the panel starts at the left, column {col}");
    }

    #[test]
    fn tall_cells_dock_below_and_the_divider_drags_the_panel() {
        use crate::keys;
        use ratatui::crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

        let mouse = |kind, column, row| MouseEvent {
            kind,
            column,
            row,
            modifiers: KeyModifiers::NONE,
        };
        let mut app = app();
        app.density = crate::config::DensityPref::Fixed(Density::Comfortable);
        app.cell_aspect = 2.6;
        app.apply(Action::Details);
        // The screenshot's pane: 160 columns of tall cells read as portrait.
        draw(&mut app, 160, 75);
        assert_eq!(app.resolved_split, Some(Split::Below));
        let divider = app.regions.divider.expect("a divider");
        let view = app.regions.view.expect("a view");
        assert_eq!(
            divider.y,
            view.bottom(),
            "the panel's top border is the handle"
        );
        assert_eq!(divider.height, 1);

        let before = app.panel_percent;
        let press = keys::mouse(
            mouse(MouseEventKind::Down(MouseButton::Left), 10, divider.y),
            &app,
        );
        assert_eq!(press, Some(Action::DragStart));
        app.apply(Action::DragStart);
        let drag = keys::mouse(
            mouse(MouseEventKind::Drag(MouseButton::Left), 10, divider.y - 10),
            &app,
        )
        .expect("a drag maps while dragging");
        app.apply(drag);
        assert!(
            app.panel_percent > before,
            "{} vs {before}",
            app.panel_percent
        );
        let release = keys::mouse(mouse(MouseEventKind::Up(MouseButton::Left), 10, 5), &app);
        app.apply(release.expect("the release ends the drag"));
        assert!(!app.dragging);

        app.apply(Action::FlipSplit);
        draw(&mut app, 160, 75);
        assert_eq!(
            app.resolved_split,
            Some(Split::Beside),
            "| pins the other side"
        );
    }

    #[test]
    fn the_legend_overlays_the_frame_and_back_closes_it() {
        let mut app = app();
        app.apply(Action::ToggleLegend);
        let screen = draw(&mut app, 120, 60).join("\n");
        assert!(screen.contains("legend") && screen.contains("shares a file"));
        app.apply(Action::Back);
        assert!(!app.legend_open);
    }

    /// Renders one frame at `width` x `height` and returns its buffer.
    fn buffer(app: &mut App, width: u16, height: u16) -> ratatui::buffer::Buffer {
        let mut terminal = Terminal::new(TestBackend::new(width, height)).expect("terminal");
        let mut cache = DiagramCache::default();
        let tail = TailView::default();
        terminal
            .draw(|frame| render(frame, app, &Config::default(), &mut cache, &tail))
            .expect("draw");
        terminal.backend().buffer().clone()
    }

    #[test]
    fn an_open_legend_restyles_the_frame_behind_it_with_the_backdrop() {
        let mut app = app();
        let backdrop = app.theme.backdrop.fg.expect("a backdrop colour");
        let closed = buffer(&mut app, 120, 60);
        assert_ne!(
            closed[(0, 0)].fg,
            backdrop,
            "no backdrop without an overlay"
        );

        app.apply(Action::ToggleLegend);
        let open = buffer(&mut app, 120, 60);
        assert_eq!(
            open[(0, 0)].fg,
            backdrop,
            "the header corner, outside the legend"
        );
        let body = app.regions.body;
        assert_eq!(open[(body.right() - 1, body.y)].fg, backdrop);
        assert_ne!(open[(0, 59)].fg, backdrop, "the footer keeps full strength");
    }

    #[test]
    fn comfortable_density_leaves_a_blank_gutter_left_of_the_body() {
        let mut app = app();
        app.density = crate::config::DensityPref::Fixed(Density::Comfortable);
        app.apply(Action::Details);
        let rows = draw(&mut app, 120, 30);
        let body = app.regions.body;
        assert_eq!(body.x, 1, "the body starts one cell in");
        assert_eq!(app.regions.view.expect("a view").x, 1);
        for y in body.y..body.bottom() {
            let row = &rows[usize::from(y)];
            assert!(row.starts_with(' '), "row {y} column 0: {row:?}");
        }
        assert!(
            (body.y..body.bottom()).any(|y| !rows[usize::from(y)][1..].trim().is_empty()),
            "the body draws beside the gutter"
        );

        app.density = crate::config::DensityPref::Fixed(Density::Compact);
        draw(&mut app, 120, 30);
        assert_eq!(app.regions.body.x, 0, "compact has no gutter");
    }

    #[test]
    fn diagram_nodes_are_click_targets() {
        let mut app = app();
        app.view = ViewKind::Diagram;
        app.selected = Some(4);
        let rows = draw(&mut app, 120, 30);
        let (rect, _) = app
            .regions
            .tasks
            .iter()
            .find(|(_, id)| *id == 4)
            .expect("the selection is a target");
        let row = &rows[usize::from(rect.y)];
        let label: String = row.chars().skip(usize::from(rect.x)).take(3).collect();
        assert_eq!(label, "[4]");
    }

    #[test]
    fn full_screen_details_replace_the_view() {
        let mut app = app();
        app.view = ViewKind::Diagram;
        app.apply(Action::Details);
        let split = draw(&mut app, 120, 30).join("\n");
        assert!(
            split.contains("[4]"),
            "the diagram shares the body:\n{split}"
        );

        app.apply(Action::Details);
        assert!(app.details_fullscreen);
        let full = draw(&mut app, 120, 30);
        let screen = full.join("\n");
        assert!(!screen.contains("[4]"), "the diagram is hidden:\n{screen}");
        let (_, col) = find(&full, "#4 Render the rows").expect("details title");
        assert!(col < 5, "the panel spans the width, column {col}");
        assert!(
            app.nav.is_some(),
            "moves still work under full-screen details"
        );
    }

    #[test]
    fn an_item_surface_replaces_the_view_and_records_its_rows() {
        use crate::ledger::{ItemRow, Kind, Ledger, StatusClass};

        let mut app = app();
        let row = |id: &str| ItemRow {
            id: id.to_string(),
            status: "open".to_string(),
            class: StatusClass::Live,
            summary: format!("finding {id}"),
            ..ItemRow::default()
        };
        let ledger = Ledger {
            kind: Kind::Review,
            source: tomlctl::LedgerRef::File("review-ledger.toml".into()),
            revision: Some("v1".to_string()),
            rows: vec![row("R1"), row("R2")],
        };
        app.apply_ledger(ledger, Instant::now());
        app.apply(Action::SwitchSurface(Surface::Review));
        let rows = draw(&mut app, 120, 30);
        let screen = rows.join("\n");
        assert!(!screen.contains("Render the rows"), "{screen}");
        let (row, _) = find(&rows, "finding R2").expect("the item list");
        let ids: Vec<&str> = app
            .regions
            .items
            .iter()
            .map(|(_, id)| id.as_str())
            .collect();
        assert_eq!(ids, ["R1", "R2"]);
        assert_eq!(usize::from(app.regions.items[1].0.y), row);
        assert!(app.regions.tasks.is_empty());
        assert!(rows.last().is_some_and(|row| row.contains("space mark")));
        assert!(
            rows.last()
                .is_some_and(|row| row.contains("m actions") && row.contains("e classify")),
            "{:?}",
            rows.last()
        );

        app.apply(Action::SwitchSurface(Surface::Inbox));
        let inbox = draw(&mut app, 120, 30).join("\n");
        assert!(inbox.contains("▾ needs you (3)"), "{inbox}");
        assert_eq!(
            app.regions.items.len(),
            3,
            "the needs-you rows are hit targets"
        );
        app.apply_inputs(
            crate::ledger::Inputs {
                path: ".claude/inputs.toml".to_string(),
                revision: Some("v1".to_string()),
                rows: vec![crate::ledger::InputRow {
                    id: "I1".to_string(),
                    kind: "question".to_string(),
                    author: "review".to_string(),
                    status: "new".to_string(),
                    prompt: "Keep the guard?".to_string(),
                    ..crate::ledger::InputRow::default()
                }],
            },
            Instant::now(),
        );
        app.apply(Action::SelectItem("I1".to_string()));
        let inbox = draw(&mut app, 120, 30);
        let (row, _) = find(&inbox, "Keep the guard?").expect("the question");
        assert_eq!(app.regions.items.len(), 4);
        assert_eq!(app.regions.items[3].1, "I1");
        assert_eq!(usize::from(app.regions.items[3].0.y), row);
        assert!(
            inbox.last().is_some_and(|row| row.contains("enter answer")
                && row.contains("n capture")
                && row.contains("c closed")),
            "{:?}",
            inbox.last()
        );

        app.apply(Action::SwitchSurface(Surface::Tasks));
        let tasks = draw(&mut app, 120, 30);
        assert!(find(&tasks, "Render the rows").is_some());
        assert!(tasks.last().is_some_and(|row| row.contains("tab view")));
    }

    #[test]
    fn the_plan_surface_draws_its_sections_and_a_click_selects_a_row() {
        use crate::keys;
        use ratatui::crossterm::event::{KeyModifiers, MouseButton, MouseEvent, MouseEventKind};

        let mut app = app();
        app.apply(Action::SwitchSurface(Surface::Plan));
        let rows = draw(&mut app, 120, 40);
        assert!(find(&rows, "▾ decisions (1)").is_some(), "{rows:#?}");
        let (row, col) = find(&rows, "H2").expect("a handover row");
        assert!(app.regions.items.iter().any(|(_, id)| id == "handovers:H2"));
        assert!(
            rows.last()
                .is_some_and(|row| row.contains("tab section") && !row.contains("m actions")),
            "{:?}",
            rows.last()
        );
        let click = MouseEvent {
            kind: MouseEventKind::Down(MouseButton::Left),
            column: u16::try_from(col).expect("column"),
            row: u16::try_from(row).expect("row"),
            modifiers: KeyModifiers::NONE,
        };
        let action = keys::mouse(click, &app).expect("the row is a target");
        app.apply(action);
        assert_eq!(app.plan.cursor.as_deref(), Some("handovers:H2"));
    }

    #[test]
    fn an_open_form_draws_over_the_surface_and_takes_the_footer() {
        use crate::ledger::{ItemRow, Kind, Ledger, StatusClass};

        let mut app = app();
        let ledger = Ledger {
            kind: Kind::Review,
            source: tomlctl::LedgerRef::Flow {
                slug: "demo-flow".to_string(),
                kind: tomlctl::LedgerKind::Review,
            },
            revision: Some("v1".to_string()),
            rows: vec![ItemRow {
                id: "R1".to_string(),
                status: "open".to_string(),
                class: StatusClass::Live,
                summary: "finding R1".to_string(),
                ..ItemRow::default()
            }],
        };
        app.apply_ledger(ledger, Instant::now());
        app.apply(Action::SwitchSurface(Surface::Review));
        app.apply(Action::OpenMenu);
        assert!(app.overlay.is_some(), "the menu opens on the cursor row");
        let rows = draw(&mut app, 120, 30);
        let screen = rows.join("\n");
        assert!(screen.contains("move to"), "{screen}");
        assert!(screen.contains("wontfix"), "{screen}");
        assert!(rows.last().is_some_and(|row| row.contains("esc cancel")));
    }

    #[test]
    fn the_filter_prompt_places_the_terminal_cursor_after_its_text() {
        use crate::ledger::{ItemRow, Kind, Ledger, StatusClass};
        use ratatui::crossterm::event::{KeyCode, KeyEvent};

        let mut app = app();
        let ledger = Ledger {
            kind: Kind::Review,
            source: tomlctl::LedgerRef::File("review-ledger.toml".into()),
            revision: Some("v1".to_string()),
            rows: vec![ItemRow {
                id: "R1".to_string(),
                status: "open".to_string(),
                class: StatusClass::Live,
                ..ItemRow::default()
            }],
        };
        app.apply_ledger(ledger, Instant::now());
        app.apply(Action::SwitchSurface(Surface::Review));
        app.apply(Action::OpenFilter);
        for c in "R1".chars() {
            app.overlay_key(KeyEvent::from(KeyCode::Char(c)));
        }
        let mut terminal = Terminal::new(TestBackend::new(120, 30)).expect("terminal");
        let mut cache = DiagramCache::default();
        let tail = TailView::default();
        terminal
            .draw(|frame| render(frame, &mut app, &Config::default(), &mut cache, &tail))
            .expect("draw");
        let buffer = terminal.backend().buffer();
        let rows: Vec<String> = (0..30)
            .map(|y| (0..120).map(|x| buffer[(x, y)].symbol()).collect())
            .collect();
        let (row, col) = find(&rows, "/R1").expect("the filter prompt");
        let at = terminal.get_cursor_position().expect("cursor");
        assert_eq!(
            (usize::from(at.y), usize::from(at.x)),
            (row, col + 3),
            "{rows:#?}"
        );
    }

    #[test]
    fn the_selector_draws_as_an_overlay() {
        let mut app = app();
        app.flows = vec![FlowEntry {
            slug: "demo-flow".to_string(),
            status: "in-progress".to_string(),
            updated: String::new(),
            plan_path: String::new(),
            tasks_mtime: SystemTime::UNIX_EPOCH,
        }];
        let closed = draw(&mut app, 100, 40).join("\n");
        assert!(!closed.contains("auto-follow"), "{closed}");

        app.apply(Action::ToggleSelector);
        let open = draw(&mut app, 100, 40);
        let (row, _) = find(&open, "flows · auto-follow off").expect("selector title");
        assert!(row > 5 && row < 35, "the overlay is centred, row {row}");
        assert!(open.last().is_some_and(|row| row.contains("switch")));
    }
}
