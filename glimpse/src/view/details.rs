//! The scrollable details panel for the selected task or the cursor's ledger item.
//!
//! Scroll state belongs to the caller: [`render`] takes the offset to draw
//! at and returns the content height, which the caller clamps its offset
//! against on the next key press. Lines are wrapped here rather than by the
//! paragraph, so a wrapped list item or indented line continues under its text
//! instead of at the panel's edge, and the height is exact.

use std::time::SystemTime;

use ratatui::Frame;
use ratatui::layout::{Margin, Rect};
use ratatui::style::Style;
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Paragraph, Scrollbar, ScrollbarOrientation, ScrollbarState};

use serde_json::Value;
use tomlctl::one_line;

use super::{spans_width, text_width};
use crate::app::App;
use crate::ledger::{Anchor, InputRow, ItemRow, StatusClass};
use crate::model::{Agent, AgentKind, AgentStatus, FrontierState, Task, TaskStatus};
use crate::nav::Target;
use crate::rollup;
use crate::surface::{ItemsState, Surface};
use crate::theme::Theme;
use crate::view::doc::{Doc, Link};
use crate::view::fmt::{count, duration};
use crate::view::{self, doc_view, markdown, plan_details, task_spec};

pub(super) const INDENT: &str = "  ";

/// Draws the details of `app.selected`, or of the cursor row on an item
/// surface, into `area` scrolled down `scroll` rows, and returns the wrapped
/// content height in rows. The border names only the id; the first content
/// row carries the whole title.
/// An open document is drawn in place of the details, at its own scroll.
pub(crate) fn render(frame: &mut Frame, area: Rect, app: &App, scroll: u16) -> u16 {
    if let Some(target) = app.doc_target() {
        let width = view::panel::block("", &app.theme).inner(area).width;
        let (title, doc) = doc_view::content(app, &target, width);
        let scroll = app.open_doc().map_or(scroll, |doc| doc.scroll);
        return render_text(frame, area, &app.theme, title, doc.text, scroll);
    }
    let (id, doc) = shown(app, SystemTime::now());
    let title = id.map_or_else(|| " details ".to_string(), |id| format!(" {id} "));
    render_text(frame, area, &app.theme, title, doc.text, scroll)
}

/// The links of the record or document [`render`] draws, in the order its text
/// mentions them.
pub(crate) fn links(app: &App) -> Vec<Link> {
    if let Some(target) = app.doc_target() {
        return doc_view::content(app, &target, u16::MAX).1.links;
    }
    shown(app, SystemTime::now()).1.links
}

/// The id and plain text of the record the panel shows for the selection, or would show
/// were it open, ignoring any document opened over it: one line per panel line, with no
/// styling, wrapping or truncation. `None` when nothing is selected.
pub(crate) fn plain_record(app: &App) -> Option<(String, String)> {
    if app.surface == Surface::Inbox {
        if let Some(need) = app.inbox.cursor_need() {
            let lines = [
                ("kind", &need.kind),
                ("id", &need.key),
                ("text", &need.text),
            ];
            return Some((need.id.clone(), fields(&lines)));
        }
        let row = app.inbox.cursor_row()?;
        return Some((row.id.clone(), input_text(row)));
    }
    let (id, doc) = shown(app, SystemTime::now());
    Some((id?, plain_text(&doc.text, &app.theme)))
}

/// `text` as plain lines. A span in the label style ending in one space, with a letter in
/// it and a span after it, is a field label and reads `label: value`; box-drawing
/// characters are dropped and trailing blanks trimmed.
fn plain_text(text: &Text<'_>, theme: &Theme) -> String {
    // A theme whose label style is unstyled cannot tell a label from text.
    let labelled = theme.secondary != Style::default();
    let mut out: Vec<String> = Vec::with_capacity(text.lines.len());
    for line in &text.lines {
        let mut s = String::new();
        for (at, span) in line.spans.iter().enumerate() {
            let content = span.content.as_ref();
            let label = labelled
                && span.style == theme.secondary
                && at + 1 < line.spans.len()
                && content.ends_with(' ')
                && !content.ends_with("  ")
                && !content.contains(':')
                && content.chars().any(char::is_alphabetic);
            if label {
                s.push_str(content.trim_end());
                s.push_str(": ");
            } else {
                s.push_str(content);
            }
        }
        let s: String = s
            .chars()
            .filter(|c| !('\u{2500}'..='\u{257f}').contains(c))
            .collect();
        out.push(s.trim_end().to_owned());
    }
    while out.last().is_some_and(String::is_empty) {
        out.pop();
    }
    out.join("\n")
}

/// `name: value` for each non-empty value.
fn fields(lines: &[(&str, &String)]) -> String {
    lines
        .iter()
        .filter(|(_, value)| !value.is_empty())
        .map(|(name, value)| format!("{name}: {value}"))
        .collect::<Vec<_>>()
        .join("\n")
}

/// An input record's stored fields as `name: value` lines, its text last.
fn input_text(row: &InputRow) -> String {
    let items = row.items.join(", ");
    let options = row.options.join(", ");
    let picked = row.picked.join(", ");
    fields(&[
        ("id", &row.id),
        ("kind", &row.kind),
        ("status", &row.status),
        ("author", &row.author),
        ("created", &row.created),
        ("ledger", &row.ledger),
        ("flow", &row.flow),
        ("scope", &row.scope),
        ("items", &items),
        ("capture kind", &row.capture_kind),
        ("area", &row.area),
        ("prompt", &row.prompt),
        ("options", &options),
        ("choice", &row.choice),
        ("answers", &row.answers),
        ("picked", &picked),
        ("acknowledged", &row.acknowledged),
        ("handled", &row.handled),
        ("handled by", &row.handled_by),
        ("handled note", &row.handled_note),
        ("text", &row.text),
    ])
}

/// The shown record's id for the border, and its document.
fn shown(app: &App, now: SystemTime) -> (Option<String>, Doc) {
    match app.surface {
        Surface::Tasks => (
            app.selected
                .and_then(|id| app.index.task(&app.snapshot, id))
                .map(|task| format!("#{}", task.id)),
            content(app, now),
        ),
        Surface::Plan => match app.plan.cursor_row() {
            Some(row) => (Some(row.id.clone()), plan_details::content(app, row)),
            None => (
                None,
                Text::from(Line::styled("No item selected.", app.theme.pending)).into(),
            ),
        },
        _ => match app.current_items().and_then(ItemsState::cursor_row) {
            Some(row) => {
                let backlog = app.surface == Surface::Backlog;
                let queue = app.current_items().and_then(|items| {
                    let positions = items.queue_positions();
                    let at = positions.get(&row.id).copied()?;
                    Some((at, positions.len()))
                });
                let inputs = app
                    .surface
                    .ledger_kind()
                    .map(|kind| app.inbox.pending_for(kind, &row.id))
                    .unwrap_or_default();
                (
                    Some(row.id.clone()),
                    item_content(row, &inputs, backlog, queue, &app.theme),
                )
            }
            None => (
                None,
                Text::from(Line::styled("No item selected.", app.theme.pending)).into(),
            ),
        },
    }
}

/// Draws `text` wrapped inside a bordered panel titled `title`. An offset past
/// the end is drawn as the last full page; overflowing content gets a scrollbar
/// on the right border and a `row/total` count on the bottom one.
fn render_text(
    frame: &mut Frame,
    area: Rect,
    theme: &Theme,
    title: String,
    text: Text<'static>,
    scroll: u16,
) -> u16 {
    let block = view::panel::block(&title, theme);
    let inner = block.inner(area);
    let lines = wrap(text, inner.width);
    let height = u16::try_from(lines.len()).unwrap_or(u16::MAX);
    let scroll = scroll.min(height.saturating_sub(inner.height));

    let overflows = scroll > 0 || scroll + inner.height < height;
    let mut block = block;
    if overflows {
        block = block.title_bottom(
            Line::styled(format!(" {}/{} ", scroll + 1, height), theme.border_title)
                .right_aligned(),
        );
    }
    let paragraph = Paragraph::new(Text::from(lines))
        .block(block)
        .scroll((scroll, 0));
    frame.render_widget(paragraph, area);
    if overflows {
        let max_scroll = height.saturating_sub(inner.height);
        let mut state = ScrollbarState::new(usize::from(max_scroll) + 1)
            .viewport_content_length(usize::from(inner.height))
            .position(usize::from(scroll));
        frame.render_stateful_widget(
            Scrollbar::new(ScrollbarOrientation::VerticalRight),
            area.inner(Margin::new(0, 1)),
            &mut state,
        );
    }
    height
}

/// The panel's lines for the selected task, unwrapped, and its needs, coupled
/// tasks, dependents and file-sharing tasks as links, each once at its first
/// mention. `now` dates the open segment of a running agent.
pub(crate) fn content(app: &App, now: SystemTime) -> Doc {
    let theme = &app.theme;
    let snapshot = &app.snapshot;
    let index = &app.index;
    let Some(task) = app.selected.and_then(|id| index.task(snapshot, id)) else {
        return Text::from(Line::styled("No task selected.", theme.pending)).into();
    };

    let mut out: Vec<Line<'static>> = Vec::new();
    let mut links: Vec<Link> = Vec::new();
    out.push(Line::styled(
        format!("#{} {}", task.id, task.title),
        theme.slug,
    ));

    let (glyph, mark) = super::status_mark(app, task);
    let state = index
        .frontier_state(snapshot, task.id)
        .map(|state| format!(" · {}", state.as_str()))
        .unwrap_or_default();
    let mut facts = vec![Span::styled(
        format!("{glyph} {}{state}", task.status.as_str()),
        mark,
    )];
    let mut fact = |label: &str, value: String, style: Style| {
        if !value.is_empty() {
            facts.push(Span::styled(format!("  {label} "), theme.secondary));
            facts.push(Span::styled(value, style));
        }
    };
    let effort = super::notice_style(app, task).unwrap_or(theme.badge);
    fact("effort", task.effort.clone(), effort);
    let milestone = match index.milestone_group(snapshot, task.id) {
        Some(group) => match index.gate_standing(snapshot, &group.id) {
            Some(standing) => format!("{} ({standing})", group.id),
            None => group.id.clone(),
        },
        None => task.milestone.clone(),
    };
    fact("milestone", milestone, theme.milestone);
    out.push(Line::from(facts));
    out.extend(frontier_lines(app, task));

    if !task.files.is_empty() {
        section(&mut out, "Files", theme);
        out.extend(task.files.iter().map(|f| {
            match task.file_notes.get(f).filter(|_| task.spec.is_some()) {
                Some(note) => Line::from(vec![
                    Span::styled(format!("{INDENT}{f}"), theme.secondary),
                    Span::styled("  — ", theme.secondary),
                    Span::raw(one_line(note)),
                ]),
                None => Line::styled(format!("{INDENT}{f}"), theme.secondary),
            }
        }));
    }

    let mut coupled: Vec<u32> = task
        .coupling
        .iter()
        .chain(index.coupled(task.id))
        .copied()
        .collect();
    coupled.sort_unstable();
    coupled.dedup();
    for (label, ids, needs) in [
        ("Needs", task.needs.as_slice(), true),
        ("Coupling", coupled.as_slice(), false),
        ("Dependents", index.dependents(task.id), false),
        ("Shares files with", index.overlaps(task.id), false),
    ] {
        if ids.is_empty() {
            continue;
        }
        section(&mut out, label, theme);
        for id in ids {
            out.push(match index.task(snapshot, *id) {
                Some(peer) => {
                    let target = Target::Task(peer.id);
                    if !links.iter().any(|link| link.target == target) {
                        links.push(Link {
                            label: format!("#{} {}", peer.id, peer.title),
                            target,
                        });
                    }
                    let mut spans = vec![
                        Span::raw(INDENT),
                        peer_mark(app, peer),
                        Span::raw(format!(" {}", peer.title)),
                    ];
                    if needs && app.implied.contains(&(peer.id, task.id)) {
                        spans.push(Span::styled("  implied", theme.secondary));
                    }
                    Line::from(spans)
                }
                None => Line::styled(format!("{INDENT}? {id} (not in the store)"), theme.warning),
            });
        }
    }

    for (label, body) in [("Action", &task.action), ("Detail", &task.detail)] {
        if body.trim().is_empty() {
            continue;
        }
        section(&mut out, label, theme);
        out.extend(indented(markdown::to_text(body, theme)));
    }
    task_spec::sections(app, task, &mut out, &mut links);

    let agents = index.agents_for(snapshot, task.id);
    if !agents.is_empty() {
        section(&mut out, "Agents", theme);
        for agent in agents {
            agent_lines(&mut out, agent, theme, now);
        }
    }

    Doc {
        text: Text::from(out),
        links,
    }
}

/// A peer task's mark and id, as every other view draws that row.
fn peer_mark(app: &App, peer: &Task) -> Span<'static> {
    let (glyph, style) = super::status_mark(app, peer);
    Span::styled(format!("{glyph} {}", peer.id), style)
}

/// A peer by id: its mark, id and title, or a `?` when the store lacks it.
fn peer_spans(app: &App, id: u32) -> Vec<Span<'static>> {
    match app.index.task(&app.snapshot, id) {
        Some(peer) => vec![peer_mark(app, peer), Span::raw(format!(" {}", peer.title))],
        None => vec![Span::styled(format!("? {id}"), app.theme.warning)],
    }
}

/// What keeps a pending row from dispatch: the file and its holder, the blocking
/// rows, or the running milestone. A row the snapshot's `blocked` set leaves out
/// (any later wave) names its needs not yet done instead. Ready and non-pending
/// rows get nothing.
fn frontier_lines(app: &App, task: &Task) -> Vec<Line<'static>> {
    let theme = &app.theme;
    let snapshot = &app.snapshot;
    let frontier = &snapshot.frontier;
    let label = |text: &str| Span::styled(text.to_string(), theme.secondary);
    match app.index.frontier_state(snapshot, task.id) {
        Some(FrontierState::Held) => frontier
            .held
            .iter()
            .filter(|held| held.id == task.id)
            .map(|held| {
                let mut spans = vec![
                    label("held on "),
                    Span::raw(held.blocked_on_file.clone()),
                    label(" by "),
                ];
                spans.extend(peer_spans(app, held.holder));
                Line::from(spans)
            })
            .collect(),
        Some(FrontierState::Blocked) => {
            let mut blockers: Vec<u32> = frontier
                .blocked
                .iter()
                .filter(|blocked| blocked.id == task.id)
                .map(|blocked| blocked.blocker)
                .collect();
            if blockers.is_empty() {
                blockers = task
                    .needs
                    .iter()
                    .copied()
                    .filter(|id| {
                        app.index
                            .task(snapshot, *id)
                            .is_none_or(|need| need.status != TaskStatus::Done)
                    })
                    .collect();
            }
            blockers.sort_unstable();
            blockers.dedup();
            const LEAD: &str = "blocked by ";
            blockers
                .into_iter()
                .enumerate()
                .map(|(at, id)| {
                    let lead = if at == 0 {
                        label(LEAD)
                    } else {
                        Span::raw(" ".repeat(LEAD.len()))
                    };
                    let mut spans = vec![lead];
                    spans.extend(peer_spans(app, id));
                    Line::from(spans)
                })
                .collect()
        }
        Some(FrontierState::Waiting) => vec![Line::from(vec![
            label("waiting on running milestone "),
            Span::styled(snapshot.running_milestone.clone(), theme.milestone),
        ])],
        Some(FrontierState::Ready) | None => Vec::new(),
    }
}

/// The panel's lines for one ledger row, unwrapped. `inputs` are the pending input
/// records naming it. `backlog` adds every stored backlog field; `queue` is the row's
/// 1-based position and the queue length. The links are `inputs`.
pub(crate) fn item_content(
    row: &ItemRow,
    inputs: &[&InputRow],
    backlog: bool,
    queue: Option<(usize, usize)>,
    theme: &Theme,
) -> Doc {
    let mut out: Vec<Line<'static>> = Vec::new();
    out.push(Line::styled(
        format!("{} {}", row.id, one_line(&row.summary)),
        theme.slug,
    ));

    let status = if row.status.is_empty() {
        "no status"
    } else {
        row.status.as_str()
    };
    out.push(Line::styled(
        format!("{} {status}", view::items::glyph(row.class)),
        class_style(row.class, theme),
    ));
    for (field, value) in &row.companions {
        out.push(Line::from(vec![
            Span::styled(
                format!("{INDENT}{}: ", field.replace('_', " ")),
                theme.secondary,
            ),
            Span::raw(one_line(value)),
        ]));
    }

    let mut facts: Vec<Span<'static>> = Vec::new();
    let mut fact = |label: &str, value: &str, style: Style| {
        if !value.is_empty() {
            if !facts.is_empty() {
                facts.push(Span::raw("  "));
            }
            facts.push(Span::styled(format!("{label} "), theme.secondary));
            facts.push(Span::styled(value.to_string(), style));
        }
    };
    fact("kind", &row.kind, theme.facet);
    fact("need", &row.need, theme.facet);
    fact("waits on", &row.waits_on, Style::default());
    fact("tags", &row.tags.join(", "), theme.facet);
    if !facts.is_empty() {
        out.push(Line::from(facts));
    }

    if let Anchor::Area(_) = &row.anchor {
        out.push(Line::from(vec![
            Span::styled("area ", theme.secondary),
            Span::styled(row.anchor.to_string(), theme.facet),
        ]));
    }

    for (label, text) in [
        ("Problem", &row.problem),
        ("Proposal", &row.proposal),
        ("Value", &row.value),
        ("Would settle it", &row.settled_by),
    ] {
        if !text.trim().is_empty() {
            section(&mut out, label, theme);
            out.extend(indented(markdown::to_text(text, theme)));
        }
    }
    if !row.evidence.is_empty() {
        section(&mut out, "Evidence", theme);
        out.extend(
            row.evidence
                .iter()
                .map(|entry| Line::styled(format!("{INDENT}{}", one_line(entry)), theme.secondary)),
        );
    }

    let dates: Vec<String> = [
        ("created", row.created.clone()),
        ("closed", row.closed.clone()),
    ]
    .into_iter()
    .filter(|(_, value)| !value.is_empty())
    .map(|(label, value)| format!("{label} {value}"))
    .collect();
    if !dates.is_empty() {
        out.push(Line::default());
        out.push(Line::styled(dates.join("  "), theme.secondary));
    }

    if backlog {
        backlog_facts(&mut out, row, queue, theme);
    }

    if !inputs.is_empty() {
        section(&mut out, "Inputs", theme);
        for input in inputs {
            let style = if input.status == "new" {
                theme.input_new
            } else {
                theme.input_acknowledged
            };
            out.push(Line::from(vec![
                Span::raw(INDENT),
                Span::styled(format!("{} {}", input.kind, input.status), style),
                Span::raw(format!("  {}", one_line(&input.text))),
            ]));
        }
    }

    Doc {
        text: Text::from(out),
        links: inputs
            .iter()
            .map(|input| Link {
                label: format!("{} {}  {}", input.id, input.kind, one_line(&input.text)),
                target: Target::Input(input.id.clone()),
            })
            .collect(),
    }
}

/// Fields `item_content` already draws for a backlog row, so the catch-all
/// pass skips them.
const SHOWN_BACKLOG_KEYS: [&str; 24] = [
    "id",
    "summary",
    "problem",
    "proposal",
    "value",
    "settled_by",
    "status",
    "kind",
    "need",
    "waits_on",
    "area",
    "tags",
    "evidence",
    "resolution",
    "dismiss_reason",
    "park_reason",
    "promoted_to",
    "reopen_rationale",
    "promoted",
    "parked",
    "dismissed",
    "resolved",
    "created",
    "tier",
];

/// The stored backlog fields beyond the header: the explicit ones in a fixed
/// order, then every other non-empty key of the stored row.
fn backlog_facts(
    out: &mut Vec<Line<'static>>,
    row: &ItemRow,
    queue: Option<(usize, usize)>,
    theme: &Theme,
) {
    let mut lines: Vec<(String, String)> = Vec::new();
    lines.push(("tier".into(), row.tier.clone()));
    if let Some((at, total)) = queue {
        lines.push(("queue".into(), format!("#{at} of {total}")));
    }
    let explicit = [
        "last_seen",
        "seen_count",
        "origin",
        "flow",
        "base_sha",
        "related",
        "duplicate_of",
        "supersedes",
        "resolved_flow",
        "resolved_tasks",
        "resolved_commits",
    ];
    let shown = |key: &str| {
        SHOWN_BACKLOG_KEYS.contains(&key)
            || explicit.contains(&key)
            || (queue.is_some() && key == "focus")
    };
    if let Some(map) = row.raw.as_object() {
        for key in explicit {
            if let Some(value) = map.get(key) {
                lines.push((key.replace('_', " "), json_text(value)));
            }
        }
        for (key, value) in map {
            if !shown(key) {
                lines.push((key.replace('_', " "), json_text(value)));
            }
        }
    }
    for (label, value) in lines {
        if value.is_empty() {
            continue;
        }
        out.push(Line::from(vec![
            Span::styled(format!("{label} "), theme.secondary),
            Span::raw(one_line(&value)),
        ]));
    }
}

/// A stored value as text: scalars as written, arrays comma-joined.
fn json_text(value: &Value) -> String {
    match value {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        Value::Array(items) => items
            .iter()
            .map(json_text)
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(", "),
        other => other.to_string(),
    }
}

fn class_style(class: StatusClass, theme: &Theme) -> Style {
    theme.item_status(class)
}

pub(super) fn section(out: &mut Vec<Line<'static>>, label: &str, theme: &Theme) {
    out.push(Line::default());
    out.push(Line::styled(label.to_string(), theme.section));
}

pub(super) fn indented(text: Text<'static>) -> impl Iterator<Item = Line<'static>> {
    text.lines.into_iter().map(|mut line| {
        if !line.spans.is_empty() {
            line.spans.insert(0, Span::raw(INDENT));
        }
        line
    })
}

fn agent_lines(out: &mut Vec<Line<'static>>, agent: &Agent, theme: &Theme, now: SystemTime) {
    let kind = match agent.kind {
        AgentKind::Subagent => "subagent",
        AgentKind::Teammate => "teammate",
        AgentKind::Unknown => "unknown",
    };
    let (status, status_style) = match agent.status {
        AgentStatus::Running => ("running", theme.in_progress),
        AgentStatus::Idle => ("idle", theme.pending),
        AgentStatus::Stopped => ("stopped", theme.done),
        AgentStatus::Unknown => ("unknown", theme.warning),
    };
    let mut head = vec![
        Span::raw(INDENT),
        super::chip(&agent.agent_type, theme.agent_chip),
    ];
    if !agent.name.is_empty() {
        head.push(Span::raw(format!(" {}", agent.name)));
    }
    head.push(Span::raw(format!(" {kind} ")));
    head.push(Span::styled(status, status_style));
    if agent.context_tokens > 0 {
        head.push(Span::raw(format!(
            "  {} tokens",
            count(agent.context_tokens)
        )));
    }
    out.push(Line::from(head));

    let now = rollup::epoch_seconds(now);
    for segment in &agent.segments {
        let ids = segment
            .task_ids
            .iter()
            .map(|id| format!("#{id}"))
            .collect::<Vec<_>>()
            .join(" ");
        let span = rollup::span(&segment.started_at, &segment.ended_at, now)
            .map_or_else(|| "?".to_string(), duration);
        let range = if segment.ended_at.is_empty() {
            format!("{} → now", segment.started_at)
        } else {
            format!("{} → {}", segment.started_at, segment.ended_at)
        };
        out.push(Line::raw(format!("{INDENT}{INDENT}{ids}  {range}  {span}")));
    }
    if !agent.summary.is_empty() {
        out.push(Line::styled(
            format!("{INDENT}{INDENT}{}", one_line(&agent.summary)),
            theme.secondary,
        ));
    }
}

/// `text` word-wrapped to `width` cells, one output line per drawn row. A wrapped
/// line continues at its [`hanging_indent`]; a word wider than a row is split.
pub(crate) fn wrap(text: Text<'static>, width: u16) -> Vec<Line<'static>> {
    let width = usize::from(width.max(1));
    text.lines
        .into_iter()
        .flat_map(|line| wrap_line(line, width))
        .collect()
}

fn wrap_line(line: Line<'static>, width: usize) -> Vec<Line<'static>> {
    if line.width() <= width {
        return vec![line];
    }
    let plain: String = line.spans.iter().map(|s| s.content.as_ref()).collect();
    let indent = hanging_indent(&plain).min(width / 2);
    let mut rows = Vec::new();
    let mut row: Vec<Span<'static>> = Vec::new();
    let mut used = 0;
    let mut has_word = false;
    let mut pending: Vec<Span<'static>> = Vec::new();
    for (piece, style) in pieces(&line) {
        if piece.starts_with(' ') {
            pending.push(Span::styled(piece, style));
            continue;
        }
        let w = text_width(&piece);
        let gap = spans_width(&pending);
        if has_word && used + gap + w > width {
            rows.push(Line::from(std::mem::take(&mut row)).style(line.style));
            row.push(Span::raw(" ".repeat(indent)));
            used = indent;
            pending.clear();
        }
        used += spans_width(&pending);
        row.append(&mut pending);
        // Only a word that starts a row can overflow it; it is split across rows.
        let mut rest = piece.as_str();
        while !rest.is_empty() {
            let room = width.saturating_sub(used).max(1);
            let (head, tail) = split_at_width(rest, room);
            used += text_width(head);
            row.push(Span::styled(head.to_string(), style));
            rest = tail;
            if !rest.is_empty() {
                rows.push(Line::from(std::mem::take(&mut row)).style(line.style));
                row.push(Span::raw(" ".repeat(indent)));
                used = indent;
            }
        }
        has_word = true;
    }
    rows.push(Line::from(row).style(line.style));
    rows
}

/// The line's text as alternating runs of spaces and non-spaces, each with its style.
fn pieces(line: &Line<'static>) -> Vec<(String, Style)> {
    let mut out: Vec<(String, Style)> = Vec::new();
    for span in &line.spans {
        let mut run = String::new();
        let mut spaces = None;
        for c in span.content.chars() {
            let is_space = c == ' ';
            if spaces.is_some_and(|s| s != is_space) {
                out.push((std::mem::take(&mut run), span.style));
            }
            spaces = Some(is_space);
            run.push(c);
        }
        if !run.is_empty() {
            out.push((run, span.style));
        }
    }
    out
}

/// The longest prefix of `s` at most `room` cells wide, at least one character.
fn split_at_width(s: &str, room: usize) -> (&str, &str) {
    let mut used = 0;
    for (at, c) in s.char_indices() {
        let w = text_width(c.encode_utf8(&mut [0; 4]));
        if used + w > room && at > 0 {
            return s.split_at(at);
        }
        used += w;
    }
    (s, "")
}

/// Cells a continuation row is indented by: the line's leading spaces plus any list
/// marker (`• `, `- `, `* `, `1. `) after them, so a wrapped item lines up under its text.
fn hanging_indent(text: &str) -> usize {
    let rest = text.trim_start_matches(' ');
    let spaces = text.len() - rest.len();
    let marker = if ["• ", "- ", "* "].iter().any(|m| rest.starts_with(m)) {
        2
    } else {
        let digits = rest.chars().take_while(char::is_ascii_digit).count();
        if digits > 0 && rest[digits..].starts_with(". ") {
            digits + 2
        } else {
            0
        }
    };
    spaces + marker
}

#[cfg(test)]
mod tests {
    use std::time::UNIX_EPOCH;

    use super::*;
    use crate::config::Config;
    use crate::hook::parse_utc;
    use crate::model::fixture;
    use ratatui::Terminal;
    use ratatui::backend::TestBackend;

    fn app_on(id: u32) -> App {
        let mut app = App::new(fixture(), &Config::default());
        app.selected = Some(id);
        app
    }

    #[test]
    fn plain_text_writes_fields_as_name_value_and_drops_box_drawing() {
        let theme = Theme::default();
        let label = |s: &str| Span::styled(s.to_owned(), theme.secondary);
        let text = Text::from(vec![
            Line::styled("B-1 a long summary that is never cut", theme.slug),
            Line::from(vec![
                label("kind "),
                Span::raw("bug"),
                Span::raw("  "),
                label("tags "),
                Span::raw("a, b"),
            ]),
            Line::from(vec![label("  effort "), Span::raw("small")]),
            Line::from(vec![label("  resolution: "), Span::raw("done")]),
            Line::from(vec![label("  src/a.rs"), label("  — "), Span::raw("note")]),
            Line::raw("──────"),
            Line::default(),
        ]);
        assert_eq!(
            plain_text(&text, &theme),
            "B-1 a long summary that is never cut\n\
             kind: bug  tags: a, b\n  effort: small\n  resolution: done\n  src/a.rs  — note"
        );
    }

    #[test]
    fn plain_record_names_the_task_and_keeps_every_line_whole() {
        let app = app_on(3);
        let (id, text) = plain_record(&app).expect("a task is selected");
        assert_eq!(id, "#3");
        let doc = content(&app, SystemTime::now());
        assert_eq!(text.lines().count(), doc.text.lines.len());
    }

    fn plain(doc: &Doc) -> Vec<String> {
        doc.text
            .lines
            .iter()
            .map(|line| line.spans.iter().map(|s| s.content.as_ref()).collect())
            .collect()
    }

    fn at(stamp: &str) -> SystemTime {
        let secs = parse_utc(stamp).expect("valid stamp");
        UNIX_EPOCH + std::time::Duration::from_secs(secs)
    }

    #[test]
    fn a_task_shows_its_facts_links_and_body() {
        let lines = plain(&content(&app_on(5), at("2026-09-28T12:00:00Z")));
        assert_eq!(lines[0], "#5 Style the rows");
        assert_eq!(lines[1], "□ pending · held  effort S  milestone B (fail)");
        assert_eq!(lines[2], "held on src/render.rs by ◐ 4 Render the rows");
        let after = |label: &str| {
            let at = lines.iter().position(|l| l == label).expect(label);
            lines[at + 1..]
                .iter()
                .take_while(|l| !l.is_empty())
                .cloned()
                .collect::<Vec<_>>()
        };
        assert_eq!(
            after("Files"),
            ["  src/render.rs", "  src/theme.rs  — new tokens only"]
        );
        assert_eq!(
            after("Needs"),
            ["  ✓ 1 Scaffold the store", "  ✓ 2 Define the schema"]
        );
        assert_eq!(after("Coupling"), ["  ⊘ 8 Wire the entry point"]);
        assert_eq!(after("Dependents"), ["  ○ 7 Assemble the app"]);
        assert_eq!(after("Action"), ["  Apply the theme to each status."]);
        assert!(!lines.iter().any(|l| l == "Detail" || l == "Agents"));
    }

    #[test]
    fn agents_carry_segment_detail_and_the_milestone_its_gate() {
        let lines = plain(&content(&app_on(3), at("2026-09-28T12:00:00Z")));
        assert!(lines[1].contains("milestone A (pass)"), "{}", lines[1]);
        let coupling = lines
            .iter()
            .position(|l| l == "Coupling")
            .expect("Coupling");
        assert_eq!(lines[coupling + 1], "  ▷ 6 Bind the keys");
        assert!(!lines.iter().any(|l| l == "Record"), "{lines:?}");
        assert!(
            lines.contains(&"   implement-lite  worker-1 teammate idle  61.9k tokens".to_string())
        );
        assert!(
            lines.contains(
                &"    #2  2026-09-27T09:12:04Z → 2026-09-27T09:30:51Z  18m47s".to_string()
            )
        );
        assert!(
            lines.contains(
                &"    #3  2026-09-28T10:02:19Z → 2026-09-28T10:41:37Z  39m18s".to_string()
            )
        );
        assert!(
            lines
                .iter()
                .any(|l| l.contains("Applied the schema and config tasks"))
        );
    }

    #[test]
    fn a_pending_row_names_its_frontier_state_and_what_holds_it() {
        let now = at("2026-09-28T12:00:00Z");
        let head = |app: &App| plain(&content(app, now))[1..3].to_vec();
        let style = |app: &App| content(app, now).text.lines[1].spans[0].style;

        let app = app_on(6);
        let lines = head(&app);
        assert!(
            lines[0].starts_with("▷ pending · ready  effort"),
            "{lines:?}"
        );
        assert_eq!(lines[1], "", "a ready row adds no line");
        assert_eq!(style(&app), app.theme.frontier(FrontierState::Ready));

        let app = app_on(7);
        let lines = head(&app);
        assert!(lines[0].starts_with("○ pending · blocked"), "{lines:?}");
        let text = plain(&content(&app, now));
        assert_eq!(text[2], "blocked by ◐ 4 Render the rows", "unmet needs");
        assert_eq!(text[3], "           □ 5 Style the rows");
        assert_eq!(text[4], "");

        let mut snap = fixture();
        snap.frontier.blocked = vec![crate::model::Blocked {
            id: 7,
            blocker: 4,
            blocker_status: "in-progress".to_string(),
        }];
        let mut app = App::new(snap, &Config::default());
        app.selected = Some(7);
        assert_eq!(head(&app)[1], "blocked by ◐ 4 Render the rows");
        assert_eq!(
            plain(&content(&app, now))[3],
            "",
            "the blocked set wins over the unmet needs"
        );

        let mut snap = fixture();
        snap.running_milestone = "A".to_string();
        let mut app = App::new(snap, &Config::default());
        app.selected = Some(5);
        let lines = head(&app);
        assert!(lines[0].starts_with("◷ pending · waiting"), "{lines:?}");
        assert_eq!(lines[1], "waiting on running milestone A");
        assert_eq!(style(&app), app.theme.frontier(FrontierState::Waiting));

        let app = app_on(4);
        let lines = head(&app);
        assert!(lines[0].starts_with("◐ in-progress  effort"), "{lines:?}");
        assert_eq!(lines[1], "", "a non-pending row adds no line");
        assert_eq!(style(&app), app.theme.in_progress);
    }

    #[test]
    fn an_open_segment_runs_to_now() {
        let lines = plain(&content(&app_on(4), at("2026-09-28T12:04:22Z")));
        assert!(lines.contains(&"    #4  2026-09-28T11:04:22Z → now  1h00m".to_string()));
    }

    #[test]
    fn markdown_bodies_are_rendered_and_indented() {
        let lines = plain(&content(&app_on(1), at("2026-09-28T12:00:00Z")));
        let at = lines.iter().position(|l| l == "Detail").expect("Detail");
        assert_eq!(
            lines[at + 1..at + 3],
            [
                "  • Read with read_doc.",
                "  • An absent file is an empty store."
            ]
        );
    }

    #[test]
    fn no_selection_shows_a_placeholder() {
        let mut app = app_on(1);
        app.selected = None;
        assert_eq!(
            plain(&content(&app, SystemTime::now())),
            ["No task selected."]
        );
        app.selected = Some(99);
        assert_eq!(
            plain(&content(&app, SystemTime::now())),
            ["No task selected."]
        );
    }

    #[test]
    fn render_scrolls_and_clamps_past_the_end() {
        let app = app_on(3);
        let draw = |scroll: u16| {
            let mut terminal = Terminal::new(TestBackend::new(60, 8)).expect("terminal");
            let mut height = 0;
            terminal
                .draw(|frame| height = render(frame, frame.area(), &app, scroll))
                .expect("draw");
            let buffer = terminal.backend().buffer().clone();
            let row = |y: u16| {
                (0..buffer.area.width)
                    .map(|x| buffer[(x, y)].symbol())
                    .collect::<String>()
            };
            (height, row(0), row(1), row(7))
        };

        let (height, title, first, bottom) = draw(0);
        assert!(height > 6, "content overflows the 6 inner rows");
        assert!(title.contains(" #3 ") && !title.contains("Load the config"));
        assert!(first.contains("#3 Load the config"));
        assert!(bottom.contains(&format!(" 1/{height} ")));

        let (_, _, first, _) = draw(1);
        assert!(
            first.contains("pending") || first.contains("✓ done"),
            "{first}"
        );

        let (_, _, clamped, bottom) = draw(u16::MAX);
        let (_, _, last_page, _) = draw(height - 6);
        assert_eq!(clamped, last_page);
        assert!(bottom.contains(&format!(" {}/{height} ", height - 5)));
    }

    fn rows(text: Vec<Line<'static>>, width: u16) -> Vec<String> {
        wrap(Text::from(text), width)
            .iter()
            .map(|line| line.spans.iter().map(|s| s.content.as_ref()).collect())
            .collect()
    }

    #[test]
    fn wrap_counts_rows_and_splits_long_words() {
        let text = || vec![Line::raw("aaaa bbbb cccc"), Line::raw(""), Line::raw("x")];
        assert_eq!(rows(text(), 20).len(), 3);
        assert_eq!(rows(text(), 9), ["aaaa bbbb", "cccc", "", "x"]);
        assert_eq!(rows(text(), 4).len(), 5);
        assert_eq!(rows(vec![Line::raw("abcdefgh")], 3), ["abc", "def", "gh"]);
    }

    #[test]
    fn wrap_continues_under_the_text_of_an_indented_or_listed_line() {
        assert_eq!(
            rows(vec![Line::raw("  • alpha beta gamma")], 12),
            ["  • alpha", "    beta", "    gamma"]
        );
        assert_eq!(
            rows(vec![Line::raw("  src/a/very/long/path.rs")], 12),
            ["  src/a/very", "  /long/path", "  .rs"]
        );
        let styled = Line::from(vec![
            Span::raw("  "),
            Span::styled(
                "red words here",
                Style::new().fg(ratatui::style::Color::Red),
            ),
        ]);
        let wrapped = wrap(Text::from(vec![styled]), 12);
        assert_eq!(wrapped.len(), 2);
        assert!(
            wrapped[1]
                .spans
                .iter()
                .any(|s| s.content == "here" && s.style.fg == Some(ratatui::style::Color::Red)),
            "a word keeps its style across the break: {wrapped:?}"
        );
    }

    fn backlog_app_on(id: &str) -> App {
        let ledger = crate::ledger::backlog_fixture();
        let mut app = app_on(1);
        app.surface = Surface::Backlog;
        let state = app.items.get_mut(&Surface::Backlog).expect("backlog state");
        state.set_rows(ledger.rows, Some("fixture"));
        state.cursor = Some(id.to_string());
        app
    }

    fn item_lines(app: &App) -> Vec<String> {
        let row = app
            .current_items()
            .and_then(ItemsState::cursor_row)
            .expect("a cursor row");
        plain(&item_content(row, &[], false, None, &app.theme))
    }

    #[test]
    fn backlog_details_render_every_field() {
        let raw = serde_json::json!({
            "id": "B-1", "kind": "bug", "summary": "s", "area": "a", "tags": ["t"],
            "status": "open", "created": "2026-10-29T10:00:00Z",
            "last_seen": "2026-10-29T11:00:00Z", "seen_count": 3, "origin": "review",
            "flow": "some-flow", "base_sha": "abc123", "related": ["B-2", "B-3"],
            "tier": "lite", "focus": 2, "custom": "x"
        });
        let row = ItemRow {
            id: "B-1".into(),
            summary: "s".into(),
            status: "open".into(),
            created: "2026-10-29T10:00:00Z".into(),
            tier: "lite".into(),
            focus: Some(2),
            raw,
            ..ItemRow::default()
        };
        let lines = plain(&item_content(
            &row,
            &[],
            true,
            Some((1, 4)),
            &Theme::default(),
        ));
        for expected in [
            "tier lite",
            "queue #1 of 4",
            "last seen 2026-10-29T11:00:00Z",
            "seen count 3",
            "origin review",
            "flow some-flow",
            "base sha abc123",
            "related B-2, B-3",
            "custom x",
        ] {
            let hits = lines.iter().filter(|l| l.as_str() == expected).count();
            assert_eq!(hits, 1, "{expected}: {lines:?}");
        }
        assert!(!lines.iter().any(|l| l.starts_with("focus")), "{lines:?}");
    }

    #[test]
    fn item_details_show_the_dismiss_reason() {
        let lines = item_lines(&backlog_app_on("B-2c3d4e5f"));
        assert_eq!(
            lines,
            [
                "B-2c3d4e5f the legend overlay hides the footer",
                "✗ dismissed",
                "  dismiss reason: works as intended",
                "kind unsorted  tags ui",
                "area glimpse",
                "",
                "created 2026-09-12  closed 2026-09-30",
            ]
        );
    }

    #[test]
    fn a_direction_reads_as_labelled_sections() {
        let lines = item_lines(&backlog_app_on("B-718293a4"));
        assert_eq!(
            lines,
            [
                "B-718293a4 open the item list from any surface",
                "○ open",
                "kind direction  need decision  tags ui",
                "area glimpse",
                "",
                "Problem",
                "  Reading an item means leaving the task view.",
                "",
                "Proposal",
                "  Draw the list as an overlay over the present surface.",
                "",
                "Value",
                "  The selected task stays on screen while an item is read.",
                "",
                "Would settle it",
                "  Whether the overlay fits an 80-column pane.",
                "",
                "created 2026-10-08T09:00:00Z",
            ]
        );
    }

    #[test]
    fn an_empty_detail_field_draws_no_section() {
        let lines = item_lines(&backlog_app_on("B-3d4e5f60"));
        let at = lines.iter().position(|l| l == "Problem").expect("Problem");
        assert_eq!(
            lines[at + 1],
            "  The next run in the same tree fails on the leftover."
        );
        for absent in ["Proposal", "Value", "Would settle it"] {
            assert!(!lines.iter().any(|l| l == absent), "{absent}: {lines:?}");
        }
    }

    #[test]
    fn a_parked_item_shows_its_reason_and_what_it_waits_on_once() {
        let app = backlog_app_on("B-8293a4b5");
        let row = app
            .current_items()
            .and_then(ItemsState::cursor_row)
            .expect("a cursor row");
        let lines = plain(&item_content(row, &[], true, None, &app.theme));
        assert_eq!(
            lines[1..5],
            [
                "◌ parked",
                "  park reason: not while the themes still move",
                "kind debt  need waiting  waits on the next theme release",
                "area glimpse/src/theme",
            ]
        );
        assert!(
            lines.contains(&"created 2026-10-08T10:00:00Z  closed 2026-10-09".to_string()),
            "{lines:?}"
        );
        for once in ["need ", "waits on ", "park"] {
            let repeats = lines[5..].iter().filter(|l| l.starts_with(once)).count();
            assert_eq!(repeats, 0, "{once}: {lines:?}");
        }
    }

    #[test]
    fn render_titles_the_item_surface_by_the_cursor_row() {
        let draw = |app: &App| {
            let mut terminal = Terminal::new(TestBackend::new(60, 12)).expect("terminal");
            terminal
                .draw(|frame| {
                    render(frame, frame.area(), app, 0);
                })
                .expect("draw");
            let buffer = terminal.backend().buffer().clone();
            (0..buffer.area.height)
                .map(|y| {
                    (0..buffer.area.width)
                        .map(|x| buffer[(x, y)].symbol())
                        .collect::<String>()
                })
                .collect::<Vec<_>>()
        };
        let mut app = backlog_app_on("B-2c3d4e5f");
        let rows = draw(&app);
        assert!(rows[0].contains(" B-2c3d4e5f "), "{}", rows[0]);
        assert!(rows[1].contains("B-2c3d4e5f the legend"), "{}", rows[1]);

        app.items.get_mut(&Surface::Backlog).expect("state").cursor = None;
        let rows = draw(&app);
        assert!(rows[0].contains(" details "), "{}", rows[0]);
        assert!(rows[1].contains("No item selected."), "{}", rows[1]);
    }

    #[test]
    fn a_tasks_links_name_its_related_tasks_in_text_order() {
        let app = app_on(5);
        let doc = content(&app, at("2026-09-28T12:00:00Z"));
        let lines = plain(&doc);
        let targets: Vec<Target> = doc
            .links
            .iter()
            .map(|link| link.target.clone())
            .filter(|target| matches!(target, Target::Task(_)))
            .collect();
        assert_eq!(
            targets,
            [1, 2, 8, 7, 4].map(Target::Task),
            "needs, coupling, dependents, then shared files"
        );
        assert_eq!(doc.links[0].label, "#1 Scaffold the store");
        let section = |label: &str| lines.iter().position(|l| l == label).expect(label);
        assert!(section("Needs") < section("Coupling"));
        assert!(section("Dependents") < section("Shares files with"));
        assert_eq!(
            links(&app),
            doc.links,
            "the accessor returns the shown links"
        );
    }

    #[test]
    fn a_rows_links_name_its_pending_inputs() {
        let app = backlog_app_on("B-2c3d4e5f");
        let row = app
            .current_items()
            .and_then(ItemsState::cursor_row)
            .expect("a cursor row");
        let input = InputRow {
            id: "I-3".into(),
            kind: "note".into(),
            status: "new".into(),
            text: "check the tuple".into(),
            ..InputRow::default()
        };
        let doc = item_content(row, &[&input], false, None, &app.theme);
        assert_eq!(
            doc.links,
            [Link {
                label: "I-3 note  check the tuple".into(),
                target: Target::Input("I-3".into()),
            }]
        );
    }

    #[test]
    fn a_two_line_input_draws_on_one_row() {
        let input = InputRow {
            id: "I-3".into(),
            kind: "note".into(),
            status: "new".into(),
            text: "Check the cache.\nThen retry.".into(),
            ..InputRow::default()
        };
        let row = ItemRow {
            companions: vec![("resolution", "Fixed.\nBoth callers moved.".into())],
            ..ItemRow::default()
        };
        let doc = item_content(&row, &[&input], false, None, &Theme::default());
        let lines = plain(&doc);
        assert!(
            lines.contains(&"  note new  Check the cache. Then retry.".to_string()),
            "{lines:?}"
        );
        assert_eq!(doc.links[0].label, "I-3 note  Check the cache. Then retry.");
        assert!(
            lines.contains(&"  resolution: Fixed. Both callers moved.".to_string()),
            "{lines:?}"
        );

        let mut snap = fixture();
        let decision = &mut snap.plan.as_mut().expect("plan").decisions[0];
        decision.decision = "Read the names from the config.\nNot from code.".into();
        let mut app = App::new(snap, &Config::default());
        app.selected = Some(6);
        let doc = content(&app, SystemTime::now());
        let shown = "decision D1  Read the names from the config.";
        assert!(plain(&doc).contains(&format!("  {shown}")), "{doc:?}");
        assert!(doc.links.iter().any(|l| l.label == shown), "{doc:?}");
    }

    #[test]
    fn a_record_without_relations_has_no_links() {
        let doc = item_content(&ItemRow::default(), &[], false, None, &Theme::default());
        assert!(doc.links.is_empty());
        let mut app = app_on(1);
        app.selected = None;
        assert!(links(&app).is_empty());
    }

    #[test]
    fn implied_needs_are_marked_and_overlaps_listed() {
        let mut app = app_on(5);
        app.implied.insert((1, 5));
        let lines = plain(&content(&app, at("2026-09-28T12:00:00Z")));
        assert!(lines.contains(&"  ✓ 1 Scaffold the store  implied".to_string()));
        assert!(lines.contains(&"  ✓ 2 Define the schema".to_string()));
        let at = lines
            .iter()
            .position(|l| l == "Shares files with")
            .expect("an overlap section");
        assert!(
            lines[at + 1].ends_with("4 Render the rows"),
            "{}",
            lines[at + 1]
        );
    }
}
