//! `tomlctl agents record` — turn one harness hook payload into a change to
//! the owning flow's `agents.toml`.
//!
//! [`apply`] is the whole state transition over a loaded store and touches no
//! file; [`record`] resolves the flow, the transcript and the dispatch around
//! it and writes the result under the store's exclusive lock.
//!
//! Output is one JSON object:
//! `{"recorded":true,"slug","event","id","task_ids","item_ids"}` with `event`
//! one of `start`, `stop`, `idle`, or
//! `{"recorded":false,"reason"}` when the payload names nothing to record.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use anyhow::{Result, bail};
use serde_json::{Value as JsonValue, json};

use super::correlate::{self, Dispatch};
use super::schema::{
    self, AgentKind, AgentRecord, AgentStatus, AgentsStore, Harness, STORE_FILE, Usage,
};
use super::transcript::{self, TranscriptHomes, TranscriptResolver};
use crate::cli::{WriteIntegrityArgs, write_integrity_opts};
use crate::io;

/// Longest summary kept, in chars.
const SUMMARY_MAX_CHARS: usize = 600;

/// One lifecycle event, already correlated. `task_ids` and `item_ids` on
/// `Stop` and `Idle` are the dispatch read again at close time, `None` when
/// none resolved; the transcript lags the hook, so it can correct what the
/// start recorded. A stop's `spawn` is the dispatch at the head of a
/// transcript too long for that read, and `began_at` its first timestamp.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Event {
    Start {
        harness: Harness,
        session_id: String,
        agent_id: String,
        agent_type: String,
        kind: AgentKind,
        name: String,
        team: String,
        transcript_path: String,
        task_ids: Vec<u32>,
        item_ids: Vec<String>,
    },
    Stop {
        harness: Harness,
        session_id: String,
        agent_id: String,
        agent_type: String,
        kind: AgentKind,
        name: String,
        team: String,
        summary: String,
        context_tokens: u64,
        usage: Usage,
        transcript_path: String,
        task_ids: Option<Vec<u32>>,
        item_ids: Option<Vec<String>>,
        spawn: Option<(Vec<u32>, Vec<String>)>,
        began_at: Option<String>,
    },
    Idle {
        session_id: String,
        name: String,
        task_ids: Option<Vec<u32>>,
        item_ids: Option<Vec<String>>,
    },
}

impl Event {
    fn label(&self) -> &'static str {
        match self {
            Self::Start { .. } => "start",
            Self::Stop { .. } => "stop",
            Self::Idle { .. } => "idle",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Outcome {
    /// `changed` is false only for a repeated start on the same task set,
    /// which leaves the store byte-identical and skips the write.
    Recorded {
        event: &'static str,
        id: String,
        task_ids: Vec<u32>,
        item_ids: Vec<String>,
        changed: bool,
    },
    NotRecorded(&'static str),
}

/// Apply `event` to `store` at timestamp `now`.
pub(crate) fn apply(store: &mut AgentsStore, event: Event, now: &str) -> Outcome {
    let label = event.label();
    match event {
        Event::Start {
            harness,
            session_id,
            agent_id,
            agent_type,
            kind,
            name,
            team,
            transcript_path,
            task_ids,
            item_ids,
        } => {
            // Hooks arrive unordered: a start older than the row's recorded
            // stop must not reopen it. A resume, started after the stop, does.
            if let Some(row) = store.find_mut(&session_id, &agent_id)
                && row.status == AgentStatus::Stopped
                && stopped_after(&row.ended_at, now)
            {
                return Outcome::NotRecorded("stale-start");
            }
            if store.find_mut(&session_id, &agent_id).is_none() {
                let id = store.next_id();
                store.agents.push(AgentRecord {
                    id,
                    harness,
                    session_id: session_id.clone(),
                    agent_id: agent_id.clone(),
                    started_at: now.to_string(),
                    ..AgentRecord::default()
                });
            }
            let row = store
                .find_mut(&session_id, &agent_id)
                .expect("row exists: found or just pushed");
            let opened = row.open_segment(&task_ids, &item_ids, now);
            let changed = opened || row.status != AgentStatus::Running;
            if changed {
                fill(&mut row.agent_type, agent_type);
                fill(&mut row.transcript_path, transcript_path);
                fill(&mut row.name, name);
                fill(&mut row.team, team);
                if kind == AgentKind::Teammate {
                    row.kind = kind;
                }
                row.status = AgentStatus::Running;
                row.ended_at.clear();
                row.updated_at = now.to_string();
            }
            recorded(label, row, changed)
        }
        Event::Stop {
            harness,
            session_id,
            agent_id,
            agent_type,
            kind,
            name,
            team,
            summary,
            context_tokens,
            usage,
            transcript_path,
            task_ids,
            item_ids,
            spawn,
            began_at,
        } => {
            if store.find_mut(&session_id, &agent_id).is_none() {
                // A stop whose start was never recorded: only its dispatch
                // placed it in this flow, so without one there is nothing to
                // own it.
                let (ids, items) = match (&task_ids, &spawn) {
                    (Some(ids), _) => (ids.as_slice(), item_ids.as_deref().unwrap_or_default()),
                    (None, Some((ids, items))) => (ids.as_slice(), items.as_slice()),
                    (None, None) => return Outcome::NotRecorded("no-flow"),
                };
                let started_at = began_at
                    .filter(|began| not_after(began, now))
                    .unwrap_or_else(|| now.to_string());
                let id = store.next_id();
                let mut row = AgentRecord {
                    id,
                    harness,
                    session_id: session_id.clone(),
                    agent_id: agent_id.clone(),
                    agent_type,
                    kind,
                    name,
                    team,
                    started_at: started_at.clone(),
                    ..AgentRecord::default()
                };
                row.open_segment(ids, items, &started_at);
                store.agents.push(row);
            }
            let row = store
                .find_mut(&session_id, &agent_id)
                .expect("row exists: found or just pushed");
            // The spawn dispatch only names a segment nothing else named.
            let (task_ids, item_ids) = match (task_ids, item_ids, spawn) {
                (None, None, Some((ids, items)))
                    if row.open_segment_ref().is_some_and(|open| {
                        open.task_ids.is_empty() && open.item_ids.is_empty()
                    }) =>
                {
                    (Some(ids), Some(items))
                }
                (task_ids, item_ids, _) => (task_ids, item_ids),
            };
            close(row, task_ids.as_deref(), item_ids.as_deref(), now);
            row.status = match row.kind {
                AgentKind::Teammate => AgentStatus::Idle,
                AgentKind::Subagent => AgentStatus::Stopped,
            };
            if row.status == AgentStatus::Stopped {
                row.ended_at = now.to_string();
            }
            let summary = trim_summary(&summary);
            if !summary.is_empty() {
                row.summary = summary;
            }
            if context_tokens > 0 {
                row.context_tokens = context_tokens;
            }
            // The totals cover the whole transcript, so a later stop replaces
            // them rather than adding to them.
            if !usage.is_zero() {
                row.usage = usage;
            }
            fill(&mut row.transcript_path, transcript_path);
            row.updated_at = now.to_string();
            recorded(label, row, true)
        }
        Event::Idle {
            session_id,
            name,
            task_ids,
            item_ids,
        } => {
            let Some(row) = store.find_teammate_mut(&session_id, &name) else {
                return Outcome::NotRecorded("unknown-agent");
            };
            close(row, task_ids.as_deref(), item_ids.as_deref(), now);
            row.status = AgentStatus::Idle;
            row.updated_at = now.to_string();
            recorded(label, row, true)
        }
    }
}

/// Close the open segment and, when a dispatch was read at close time, make
/// the closed segment carry its ids. `None` keeps what the segment holds.
fn close(row: &mut AgentRecord, task_ids: Option<&[u32]>, item_ids: Option<&[String]>, now: &str) {
    if !row.close_segment(now) {
        return;
    }
    let Some(last) = row.segments.last_mut() else {
        return;
    };
    if let Some(ids) = task_ids {
        last.task_ids = schema::id_set(ids);
    }
    if let Some(ids) = item_ids {
        last.item_ids = schema::item_set(ids);
    }
}

/// How long a running agent's transcript may go unwritten before its row is
/// taken for a dead session's and stopped.
const REAP_AFTER: Duration = Duration::from_secs(60 * 60);

/// Stop every `Running` row other than `except` (its session and agent id)
/// whose transcript `mtime_of` last saw modified more than `idle` before
/// `now`; it ends at that mtime. `mtime_of` takes the row's harness and its
/// stored transcript path, which it resolves. A row without a readable mtime,
/// or an unparseable `now`, is left alone. Returns how many rows were stopped.
fn reap(
    store: &mut AgentsStore,
    now: &str,
    except: (&str, &str),
    idle: Duration,
    mtime_of: impl Fn(Harness, &str) -> Option<SystemTime>,
) -> usize {
    let Ok(now_at) = now.parse::<jiff::Timestamp>() else {
        return 0;
    };
    let Ok(now_at) = SystemTime::try_from(now_at) else {
        return 0;
    };
    let mut reaped = 0;
    for row in &mut store.agents {
        if row.status != AgentStatus::Running
            || (row.session_id == except.0 && row.agent_id == except.1)
            || row.transcript_path.is_empty()
        {
            continue;
        }
        let Some(mtime) = mtime_of(row.harness, &row.transcript_path) else {
            continue;
        };
        if !now_at.duration_since(mtime).is_ok_and(|age| age > idle) {
            continue;
        }
        let Ok(ended_at) = jiff::Timestamp::try_from(mtime) else {
            continue;
        };
        let ended_at = ended_at.to_string();
        row.close_segment(&ended_at);
        row.status = AgentStatus::Stopped;
        row.ended_at = ended_at;
        row.updated_at = now.to_string();
        reaped += 1;
    }
    reaped
}

/// Whether `ended_at` is later than `now`. Compared as instants, since the
/// fractional-second width varies; either side unparseable reads as false.
fn stopped_after(ended_at: &str, now: &str) -> bool {
    match (
        ended_at.parse::<jiff::Timestamp>(),
        now.parse::<jiff::Timestamp>(),
    ) {
        (Ok(ended), Ok(now)) => ended > now,
        _ => false,
    }
}

/// Whether `at` is no later than `now`; either side unparseable reads as false.
fn not_after(at: &str, now: &str) -> bool {
    match (
        at.parse::<jiff::Timestamp>(),
        now.parse::<jiff::Timestamp>(),
    ) {
        (Ok(at), Ok(now)) => at <= now,
        _ => false,
    }
}

fn recorded(event: &'static str, row: &AgentRecord, changed: bool) -> Outcome {
    let last = row.segments.last();
    Outcome::Recorded {
        event,
        id: row.id.clone(),
        task_ids: last
            .map(|segment| segment.task_ids.clone())
            .unwrap_or_default(),
        item_ids: last
            .map(|segment| segment.item_ids.clone())
            .unwrap_or_default(),
        changed,
    }
}

/// Overwrite `slot` only with a non-empty value: a later event that lacks a
/// field never blanks what an earlier one recorded.
fn fill(slot: &mut String, value: String) {
    if !value.is_empty() {
        *slot = value;
    }
}

fn trim_summary(summary: &str) -> String {
    summary.trim().chars().take(SUMMARY_MAX_CHARS).collect()
}

/// Which lifecycle event a payload carries, for flow selection.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Kind {
    Start,
    Stop,
    Idle,
}

/// The flow an event belongs to, given every flow's loaded store.
///
/// - Start: the dispatch's flow, else the flow already holding this agent,
///   else session affinity — the flow holding this session's most recently
///   updated row.
/// - Stop: the flow holding this agent, else the dispatch's flow.
/// - Idle: the flow holding this teammate.
///
/// Among several holders the most recently updated row wins.
fn choose_flow(
    kind: Kind,
    flows: &[(String, AgentsStore)],
    session_id: &str,
    agent_id: &str,
    name: &str,
    dispatch: Option<&Dispatch>,
) -> Option<String> {
    let latest = |matches: &dyn Fn(&AgentRecord) -> bool| {
        flows
            .iter()
            .flat_map(|(slug, store)| store.agents.iter().map(move |row| (slug, row)))
            .filter(|(_, row)| row.session_id == session_id && matches(row))
            .max_by(|a, b| a.1.updated_at.cmp(&b.1.updated_at))
            .map(|(slug, _)| slug.clone())
    };
    let dispatched = || dispatch.map(|d| d.slug.clone());
    match kind {
        Kind::Start => dispatched()
            .or_else(|| latest(&|row| row.agent_id == agent_id))
            .or_else(|| latest(&|_| true)),
        Kind::Stop => latest(&|row| row.agent_id == agent_id).or_else(dispatched),
        Kind::Idle if name.is_empty() => None,
        Kind::Idle => latest(&|row| row.name == name),
    }
}

/// Every flow's `agents.toml` under `<root>/.claude/flows/`. A store that
/// cannot be read is skipped: a hook has nobody to report the error to, and
/// the chosen store is read again under its lock before any write.
///
/// Every consumer keeps only rows of `session_id`, so when that id is made of
/// bytes TOML never escapes, a store whose raw bytes lack it is skipped
/// without being parsed.
fn load_flows(root: &Path, session_id: &str) -> Vec<(String, AgentsStore)> {
    // An unmigrated repository's stores are read by no verb, so the
    // correlation read finds no flow there, as the write would be refused.
    if crate::layout::require_migrated(root).is_err() {
        return Vec::new();
    }
    let Ok(entries) = std::fs::read_dir(root.join(".claude").join("flows")) else {
        return Vec::new();
    };
    let exact = !session_id.is_empty()
        && session_id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_');
    let mut flows: Vec<(String, AgentsStore)> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let slug = entry.file_name().into_string().ok()?;
            crate::flow::validate_slug(&slug).ok()?;
            let path = entry.path().join(STORE_FILE);
            let bytes = std::fs::read(&path).ok()?;
            if exact && memchr::memmem::find(&bytes, session_id.as_bytes()).is_none() {
                return None;
            }
            let store = schema::from_toml(&io::parse_toml_bytes(&path, bytes).ok()?).ok()?;
            Some((slug, store))
        })
        .collect();
    flows.sort_by(|a, b| a.0.cmp(&b.0));
    flows
}

fn field<'a>(payload: &'a JsonValue, key: &str) -> &'a str {
    payload
        .get(key)
        .and_then(JsonValue::as_str)
        .unwrap_or_default()
}

fn not_recorded(reason: &str) -> JsonValue {
    json!({"recorded": false, "reason": reason})
}

/// Record one hook payload. Adapters exist for `claude-code` and `codex`; any
/// other harness is an error rather than a silent no-op.
pub(crate) fn record(
    harness: Harness,
    payload: &JsonValue,
    write_opts: &WriteIntegrityArgs,
) -> Result<JsonValue> {
    record_in(harness, payload, write_opts, TranscriptHomes::from_env())
}

/// [`record`] with the transcript homes given: a row's transcript is stored
/// relative to the session's directory under `homes.claude_dir`, or to
/// `homes.codex_home` for a Codex rollout, and stored rows resolve against
/// them.
fn record_in(
    harness: Harness,
    payload: &JsonValue,
    write_opts: &WriteIntegrityArgs,
    homes: TranscriptHomes,
) -> Result<JsonValue> {
    if !matches!(harness, Harness::ClaudeCode | Harness::Codex) {
        bail!(
            "agents record: the {harness} payload adapter is not implemented — only claude-code \
             and codex are"
        );
    }
    let codex = harness == Harness::Codex;
    // The event's time is when the hook fired, not after correlation waits.
    let now = crate::time::now_rfc3339();

    // The repo root is resolved once per process and cached, so the hook's
    // own working directory has to be in place before anything asks for it.
    let cwd = field(payload, "cwd");
    if !cwd.is_empty() && Path::new(cwd).is_dir() {
        std::env::set_current_dir(cwd)?;
    }

    let kind = match field(payload, "hook_event_name") {
        "SubagentStart" => Kind::Start,
        "SubagentStop" => Kind::Stop,
        "TeammateIdle" if !codex => Kind::Idle,
        _ => return Ok(not_recorded("unsupported-event")),
    };
    let agent_type = field(payload, "agent_type");
    if kind != Kind::Idle && agent_type.is_empty() {
        return Ok(not_recorded("internal-agent"));
    }

    let session_id = field(payload, "session_id");
    let agent_id = field(payload, "agent_id");
    let name = field(payload, "teammate_name");
    let root = io::repo_or_cwd_root()?;
    let codex_home = homes.codex_home.clone();
    let default_claude_dir = homes.default_claude_dir.clone();
    let resolver = TranscriptResolver::new(homes, Some(root.clone()));
    let idle_flows = (kind == Kind::Idle).then(|| load_flows(&root, session_id));

    // The transcript read here, and the form the row stores it in: relative to
    // the session's transcript directory when that sits under the default
    // `~/.claude/projects`, or to the Codex home; absolute otherwise.
    let located: Option<(PathBuf, String)> = match kind {
        Kind::Idle => idle_flows
            .iter()
            .flatten()
            .flat_map(|(_, store)| store.agents.iter())
            .filter(|row| !name.is_empty() && row.session_id == session_id && row.name == name)
            .max_by(|a, b| a.updated_at.cmp(&b.updated_at))
            .and_then(|row| resolver.resolve(row.harness.as_str(), &row.transcript_path))
            .filter(|path| path.is_file())
            .map(|path| (path, String::new())),
        // Codex's start payload names the child's own rollout in
        // `transcript_path`; its stop payload names the parent's there and the
        // child's in `agent_transcript_path`.
        Kind::Start | Kind::Stop if codex => {
            let own = match field(payload, "agent_transcript_path") {
                "" if kind == Kind::Start => field(payload, "transcript_path"),
                path => path,
            };
            correlate::codex_rollout(own, agent_id).map(|path| {
                let stored = transcript::stored_form(codex_home.as_deref(), &path);
                (path, stored)
            })
        }
        Kind::Start | Kind::Stop => {
            let agent_transcript = payload
                .get("agent_transcript_path")
                .and_then(JsonValue::as_str);
            correlate::subagent_transcript(
                field(payload, "transcript_path"),
                session_id,
                agent_id,
                agent_transcript,
            )
            .map(|(path, session_root)| {
                let stored = transcript::claude_stored_form(
                    default_claude_dir.as_deref(),
                    &session_root,
                    &path,
                );
                (path, stored)
            })
        }
    };
    let (transcript, transcript_path) = match located {
        Some((path, stored)) => (Some(path), stored),
        None => (None, String::new()),
    };
    let (dispatch, stop_tokens) = match (kind, transcript.as_deref()) {
        (_, None) => (None, 0),
        (Kind::Stop, Some(path)) if codex => correlate::codex_dispatch_and_tokens(path),
        (Kind::Stop, Some(path)) => correlate::dispatch_and_tokens(path),
        (_, Some(path)) if codex => (correlate::codex_latest_dispatch(path), 0),
        (_, Some(path)) => (correlate::latest_dispatch(path), 0),
    };
    // A Codex rollout records no usage.
    let stop_usage = match (kind, transcript.as_deref()) {
        (Kind::Stop, Some(path)) if !codex => correlate::usage(path),
        _ => Usage::default(),
    };
    let spawn = match (kind, &dispatch, transcript.as_deref()) {
        (Kind::Stop, None, Some(path)) if codex => correlate::codex_spawn_dispatch(path),
        (Kind::Stop, None, Some(path)) => correlate::spawn_dispatch(path),
        _ => None,
    };
    // A start that names its flow never consults the other stores.
    let flows = match (kind, &dispatch) {
        (Kind::Start, Some(_)) => Vec::new(),
        _ => idle_flows.unwrap_or_else(|| load_flows(&root, session_id)),
    };

    let Some(slug) = choose_flow(
        kind,
        &flows,
        session_id,
        agent_id,
        name,
        dispatch.as_ref().or(spawn.as_ref()),
    ) else {
        return Ok(not_recorded("no-flow"));
    };
    crate::flow::validate_slug(&slug)?;
    if !root
        .join(".claude")
        .join("flows")
        .join(&slug)
        .join("context.toml")
        .is_file()
    {
        return Ok(not_recorded("unknown-flow"));
    }

    // A dispatch for another flow says nothing about this flow's tasks or
    // items. On a stop, a dispatch the tail read missed leaves both `None`,
    // so the live segment keeps what start or the last idle recorded.
    let (task_ids, item_ids) = match dispatch.filter(|d| d.slug == slug) {
        Some(d) => (Some(d.task_ids), Some(d.item_ids)),
        None => (None, None),
    };
    let spawn = spawn
        .filter(|d| d.slug == slug)
        .map(|d| (d.task_ids, d.item_ids));
    // Only a stop that finds no row of its own needs the transcript's start.
    let held = flows.iter().any(|(s, store)| {
        *s == slug
            && store
                .agents
                .iter()
                .any(|row| row.session_id == session_id && row.agent_id == agent_id)
    });
    let began_at = match (kind, transcript.as_deref()) {
        (Kind::Stop, Some(path)) if !held => correlate::first_timestamp(path),
        _ => None,
    };
    // Codex writes no `.meta.json` and has no teammates: its agents read as
    // unnamed subagents.
    let meta = match (kind, transcript.as_deref()) {
        (Kind::Idle, _) | (_, None) => correlate::Meta::default(),
        (_, Some(_)) if codex => correlate::Meta::default(),
        (_, Some(path)) => correlate::meta(path),
    };
    let event = match kind {
        Kind::Start => Event::Start {
            harness,
            session_id: session_id.to_string(),
            agent_id: agent_id.to_string(),
            agent_type: agent_type.to_string(),
            kind: meta.kind,
            name: meta.name,
            team: meta.team,
            transcript_path,
            task_ids: task_ids.unwrap_or_default(),
            item_ids: item_ids.unwrap_or_default(),
        },
        Kind::Stop => Event::Stop {
            harness,
            session_id: session_id.to_string(),
            agent_id: agent_id.to_string(),
            agent_type: agent_type.to_string(),
            kind: meta.kind,
            name: meta.name,
            team: meta.team,
            summary: field(payload, "last_assistant_message").to_string(),
            context_tokens: stop_tokens,
            usage: stop_usage,
            transcript_path,
            task_ids,
            item_ids,
            spawn,
            began_at,
        },
        Kind::Idle => Event::Idle {
            session_id: session_id.to_string(),
            name: name.to_string(),
            task_ids,
            item_ids,
        },
    };

    let file = schema::agents_path(&slug)?;
    let today = crate::time::today_toml_date()?;
    let on_missing = io::on_missing_for(&file, write_opts.no_create)?;
    let mut outcome: Option<Outcome> = None;
    io::mutate_doc_conditional(
        &file,
        write_opts.allow_outside,
        write_integrity_opts(write_opts),
        on_missing,
        |doc| {
            // Ids are minted here, under the lock, so two hooks racing on the
            // same store can never mint the same one.
            let mut store = schema::from_toml(doc)?;
            let result = apply(&mut store, event, &now);
            let reaped = reap(
                &mut store,
                &now,
                (session_id, agent_id),
                REAP_AFTER,
                |harness, stored| {
                    let path = resolver.resolve(harness.as_str(), stored)?;
                    std::fs::metadata(path).and_then(|m| m.modified()).ok()
                },
            );
            let persist = matches!(result, Outcome::Recorded { changed: true, .. }) || reaped > 0;
            if persist {
                store.last_updated = Some(today);
                *doc = schema::to_toml(&store);
            }
            outcome = Some(result);
            Ok(persist)
        },
    )?;

    Ok(match outcome {
        Some(Outcome::Recorded {
            event,
            id,
            task_ids,
            item_ids,
            ..
        }) => json!({
            "recorded": true,
            "slug": slug,
            "event": event,
            "id": id,
            "task_ids": task_ids,
            "item_ids": item_ids,
        }),
        Some(Outcome::NotRecorded(reason)) => not_recorded(reason),
        None => bail!("agents record reached the write path without an outcome"),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::agents::schema::Segment;

    fn start(agent_id: &str, task_ids: &[u32]) -> Event {
        Event::Start {
            harness: Harness::ClaudeCode,
            session_id: "s1".into(),
            agent_id: agent_id.into(),
            agent_type: "implement-deep".into(),
            kind: AgentKind::Subagent,
            name: String::new(),
            team: String::new(),
            transcript_path: format!("/p/agent-{agent_id}.jsonl"),
            task_ids: task_ids.to_vec(),
            item_ids: Vec::new(),
        }
    }

    fn items(ids: &[&str]) -> Vec<String> {
        ids.iter().map(|id| id.to_string()).collect()
    }

    fn ledger_start(agent_id: &str, item_ids: &[&str]) -> Event {
        let mut event = start(agent_id, &[]);
        if let Event::Start { item_ids: slot, .. } = &mut event {
            *slot = items(item_ids);
        }
        event
    }

    fn ledger_stop(agent_id: &str, item_ids: Option<&[&str]>) -> Event {
        let mut event = stop(agent_id, item_ids.map(|_| &[][..]));
        if let Event::Stop { item_ids: slot, .. } = &mut event {
            *slot = item_ids.map(items);
        }
        event
    }

    fn teammate_start(agent_id: &str, name: &str, task_ids: &[u32]) -> Event {
        Event::Start {
            harness: Harness::ClaudeCode,
            session_id: "s1".into(),
            agent_id: agent_id.into(),
            agent_type: "implement-deep".into(),
            kind: AgentKind::Teammate,
            name: name.into(),
            team: "pool".into(),
            transcript_path: String::new(),
            task_ids: task_ids.to_vec(),
            item_ids: Vec::new(),
        }
    }

    fn stop(agent_id: &str, task_ids: Option<&[u32]>) -> Event {
        Event::Stop {
            harness: Harness::ClaudeCode,
            session_id: "s1".into(),
            agent_id: agent_id.into(),
            agent_type: "implement-deep".into(),
            kind: AgentKind::Subagent,
            name: String::new(),
            team: String::new(),
            summary: "  Applied.  ".into(),
            context_tokens: 1234,
            usage: Usage::default(),
            transcript_path: String::new(),
            task_ids: task_ids.map(<[u32]>::to_vec),
            item_ids: task_ids.map(|_| Vec::new()),
            spawn: None,
            began_at: None,
        }
    }

    fn spawn_stop(agent_id: &str, spawn: &[u32], began_at: Option<&str>) -> Event {
        let mut event = stop(agent_id, None);
        if let Event::Stop {
            spawn: slot,
            began_at: began,
            ..
        } = &mut event
        {
            *slot = Some((spawn.to_vec(), Vec::new()));
            *began = began_at.map(str::to_string);
        }
        event
    }

    fn recorded_id(outcome: &Outcome) -> &str {
        match outcome {
            Outcome::Recorded { id, .. } => id,
            Outcome::NotRecorded(reason) => panic!("not recorded: {reason}"),
        }
    }

    #[test]
    fn a_new_start_mints_a_running_row_with_one_open_segment() {
        let mut store = AgentsStore::default();
        let outcome = apply(&mut store, start("a1", &[16]), "t0");
        assert_eq!(
            outcome,
            Outcome::Recorded {
                event: "start",
                id: "A1".into(),
                task_ids: vec![16],
                item_ids: Vec::new(),
                changed: true,
            }
        );
        let row = &store.agents[0];
        assert_eq!(row.status, AgentStatus::Running);
        assert_eq!(row.agent_type, "implement-deep");
        assert_eq!(row.started_at, "t0");
        assert_eq!(row.updated_at, "t0");
        assert_eq!(
            row.segments,
            vec![Segment {
                task_ids: vec![16],
                item_ids: Vec::new(),
                started_at: "t0".into(),
                ended_at: String::new(),
            }]
        );
    }

    #[test]
    fn a_repeated_start_on_the_same_tasks_changes_nothing() {
        let mut store = AgentsStore::default();
        apply(&mut store, start("a1", &[16, 17]), "t0");
        let before = store.clone();
        let outcome = apply(&mut store, start("a1", &[17, 16]), "t1");
        assert!(matches!(outcome, Outcome::Recorded { changed: false, .. }));
        assert_eq!(store, before);
    }

    #[test]
    fn a_start_on_new_tasks_closes_the_previous_segment() {
        let mut store = AgentsStore::default();
        apply(&mut store, teammate_start("a1", "worker-1", &[3]), "t0");
        let outcome = apply(&mut store, teammate_start("a1", "worker-1", &[7]), "t1");
        assert_eq!(recorded_id(&outcome), "A1");
        assert_eq!(store.agents.len(), 1);
        let segments = &store.agents[0].segments;
        assert_eq!(segments.len(), 2);
        assert_eq!(segments[0].task_ids, vec![3]);
        assert_eq!(segments[0].ended_at, "t1");
        assert_eq!(segments[1].task_ids, vec![7]);
        assert_eq!(segments[1].ended_at, "");
    }

    #[test]
    fn a_subagent_stop_marks_the_row_stopped() {
        let mut store = AgentsStore::default();
        apply(&mut store, start("a1", &[16]), "t0");
        let outcome = apply(&mut store, stop("a1", Some(&[16])), "t1");
        assert!(matches!(
            outcome,
            Outcome::Recorded {
                event: "stop",
                changed: true,
                ..
            }
        ));
        let row = &store.agents[0];
        assert_eq!(row.status, AgentStatus::Stopped);
        assert_eq!(row.ended_at, "t1");
        assert_eq!(row.summary, "Applied.");
        assert_eq!(row.context_tokens, 1234);
        assert_eq!(row.segments[0].ended_at, "t1");
    }

    #[test]
    fn a_start_older_than_the_recorded_stop_leaves_the_row_stopped() {
        let t0 = "2026-09-29T10:00:00.5Z";
        let t1 = "2026-09-29T10:00:01Z";
        let t2 = "2026-09-29T10:00:02.123456Z";
        let mut store = AgentsStore::default();
        apply(&mut store, stop("a1", Some(&[16])), t1);
        let before = store.clone();

        let late = apply(&mut store, start("a1", &[16]), t0);
        assert_eq!(late, Outcome::NotRecorded("stale-start"));
        assert_eq!(store, before);

        let resume = apply(&mut store, start("a1", &[16]), t2);
        assert!(matches!(resume, Outcome::Recorded { changed: true, .. }));
        let row = &store.agents[0];
        assert_eq!(row.status, AgentStatus::Running);
        assert_eq!(row.ended_at, "");
    }

    #[test]
    fn a_teammate_stop_leaves_the_row_idle_and_not_ended() {
        let mut store = AgentsStore::default();
        apply(&mut store, teammate_start("a1", "worker-1", &[3]), "t0");
        apply(&mut store, stop("a1", None), "t1");
        let row = &store.agents[0];
        assert_eq!(row.status, AgentStatus::Idle);
        assert_eq!(row.ended_at, "");
        assert_eq!(row.segments[0].ended_at, "t1");
        assert_eq!(row.segments[0].task_ids, vec![3]);
    }

    #[test]
    fn an_idle_event_matches_the_teammate_by_session_and_name() {
        let mut store = AgentsStore::default();
        apply(&mut store, teammate_start("a1", "worker-1", &[3]), "t0");
        apply(&mut store, teammate_start("a2", "worker-2", &[4]), "t0");
        let outcome = apply(
            &mut store,
            Event::Idle {
                session_id: "s1".into(),
                name: "worker-2".into(),
                task_ids: None,
                item_ids: None,
            },
            "t1",
        );
        assert_eq!(recorded_id(&outcome), "A2");
        assert_eq!(store.agents[0].status, AgentStatus::Running);
        assert_eq!(store.agents[1].status, AgentStatus::Idle);
        assert_eq!(store.agents[1].segments[0].ended_at, "t1");

        let other_session = apply(
            &mut store,
            Event::Idle {
                session_id: "s2".into(),
                name: "worker-1".into(),
                task_ids: None,
                item_ids: None,
            },
            "t2",
        );
        assert_eq!(other_session, Outcome::NotRecorded("unknown-agent"));
    }

    #[test]
    fn a_stop_carrying_a_different_dispatch_rewrites_the_closing_segment() {
        let mut store = AgentsStore::default();
        apply(&mut store, start("a1", &[3]), "t0");
        let outcome = apply(&mut store, stop("a1", Some(&[9, 8])), "t1");
        assert!(matches!(
            &outcome,
            Outcome::Recorded { task_ids, .. } if task_ids == &vec![8, 9]
        ));
        assert_eq!(store.agents[0].segments.len(), 1);
        assert_eq!(store.agents[0].segments[0].task_ids, vec![8, 9]);
    }

    #[test]
    fn a_ledger_dispatch_opens_a_segment_on_its_items_alone() {
        let mut store = AgentsStore::default();
        let outcome = apply(&mut store, ledger_start("a1", &["R3", "R7"]), "t0");
        assert_eq!(
            outcome,
            Outcome::Recorded {
                event: "start",
                id: "A1".into(),
                task_ids: Vec::new(),
                item_ids: items(&["R3", "R7"]),
                changed: true,
            }
        );
        let again = apply(&mut store, ledger_start("a1", &["R3", "R7"]), "t1");
        assert!(matches!(again, Outcome::Recorded { changed: false, .. }));

        apply(&mut store, ledger_stop("a1", None), "t2");
        assert_eq!(
            store.agents[0].segments,
            vec![Segment {
                task_ids: Vec::new(),
                item_ids: items(&["R3", "R7"]),
                started_at: "t0".into(),
                ended_at: "t2".into(),
            }]
        );
    }

    #[test]
    fn a_stop_carrying_a_different_ledger_dispatch_rewrites_the_closing_items() {
        let mut store = AgentsStore::default();
        apply(&mut store, ledger_start("a1", &["R3"]), "t0");
        let outcome = apply(&mut store, ledger_stop("a1", Some(&["R9", "R4"])), "t1");
        assert!(matches!(
            &outcome,
            Outcome::Recorded { item_ids, task_ids, .. }
                if item_ids == &items(&["R9", "R4"]) && task_ids.is_empty()
        ));
        assert_eq!(store.agents[0].segments.len(), 1);
    }

    #[test]
    fn a_teammate_retask_from_items_to_a_task_opens_a_second_segment() {
        let mut store = AgentsStore::default();
        let mut first = ledger_start("a1", &["O5"]);
        if let Event::Start { kind, name, .. } = &mut first {
            *kind = AgentKind::Teammate;
            *name = "worker-1".into();
        }
        apply(&mut store, first, "t0");
        apply(&mut store, teammate_start("a1", "worker-1", &[7]), "t1");
        let segments = &store.agents[0].segments;
        assert_eq!(segments.len(), 2);
        assert_eq!(segments[0].item_ids, items(&["O5"]));
        assert_eq!(segments[0].ended_at, "t1");
        assert_eq!(segments[1].task_ids, vec![7]);
        assert!(segments[1].item_ids.is_empty());
    }

    #[test]
    fn a_stop_for_an_unknown_agent_with_a_flow_writes_a_stopped_row() {
        let mut store = AgentsStore::default();
        apply(&mut store, start("a0", &[1]), "t0");
        let outcome = apply(&mut store, stop("a1", Some(&[5])), "t1");
        assert_eq!(recorded_id(&outcome), "A2");
        let row = &store.agents[1];
        assert_eq!(row.agent_id, "a1");
        assert_eq!(row.agent_type, "implement-deep");
        assert_eq!(row.status, AgentStatus::Stopped);
        assert_eq!(
            row.segments,
            vec![Segment {
                task_ids: vec![5],
                item_ids: Vec::new(),
                started_at: "t1".into(),
                ended_at: "t1".into(),
            }]
        );
    }

    #[test]
    fn a_spawn_dispatch_names_a_segment_the_start_left_empty() {
        let mut store = AgentsStore::default();
        apply(&mut store, start("a1", &[]), "t0");
        apply(&mut store, start("a2", &[3]), "t0");
        apply(&mut store, spawn_stop("a1", &[11], None), "t1");
        apply(&mut store, spawn_stop("a2", &[11], None), "t1");
        assert_eq!(store.agents[0].segments[0].task_ids, vec![11]);
        assert_eq!(store.agents[0].segments[0].ended_at, "t1");
        // A segment that already names its work keeps it.
        assert_eq!(store.agents[1].segments[0].task_ids, vec![3]);
    }

    #[test]
    fn a_stop_without_a_recorded_start_begins_at_the_transcript_start() {
        let began = "2026-11-11T10:20:13.405Z";
        let now = "2026-11-11T10:21:06.423992688Z";
        let mut store = AgentsStore::default();
        apply(&mut store, spawn_stop("a1", &[4], Some(began)), now);
        let row = &store.agents[0];
        assert_eq!(row.started_at, began);
        assert_eq!(row.ended_at, now);
        assert_eq!(
            row.segments,
            vec![Segment {
                task_ids: vec![4],
                item_ids: Vec::new(),
                started_at: began.into(),
                ended_at: now.into(),
            }]
        );

        // A transcript stamp later than the stop is not a start.
        let mut store = AgentsStore::default();
        apply(
            &mut store,
            spawn_stop("a1", &[4], Some("2026-11-11T10:30:00Z")),
            now,
        );
        assert_eq!(store.agents[0].started_at, now);
    }

    #[test]
    fn a_stop_for_an_unknown_agent_without_a_flow_is_not_recorded() {
        let mut store = AgentsStore::default();
        let outcome = apply(&mut store, stop("a1", None), "t1");
        assert_eq!(outcome, Outcome::NotRecorded("no-flow"));
        assert!(store.agents.is_empty());

        // Nor does any flow claim it: no row holds it and no dispatch names one.
        let flows = vec![("held".to_string(), {
            let mut held = AgentsStore::default();
            apply(&mut held, start("other", &[1]), "t0");
            held
        })];
        assert_eq!(choose_flow(Kind::Stop, &flows, "s1", "a1", "", None), None);
    }

    #[test]
    fn flow_choice_prefers_dispatch_then_owner_then_session_affinity() {
        let mut older = AgentsStore::default();
        apply(&mut older, start("a1", &[1]), "2026-09-28T01:00:00Z");
        let mut newer = AgentsStore::default();
        apply(&mut newer, start("a2", &[2]), "2026-09-28T02:00:00Z");
        let flows = vec![("older".to_string(), older), ("newer".to_string(), newer)];
        let dispatch = Dispatch {
            slug: "named".into(),
            task_ids: vec![4],
            item_ids: Vec::new(),
        };

        let pick =
            |kind, agent_id, dispatch| choose_flow(kind, &flows, "s1", agent_id, "", dispatch);
        assert_eq!(
            pick(Kind::Start, "a1", Some(&dispatch)).as_deref(),
            Some("named")
        );
        assert_eq!(pick(Kind::Start, "a1", None).as_deref(), Some("older"));
        assert_eq!(pick(Kind::Start, "fresh", None).as_deref(), Some("newer"));
        assert_eq!(
            pick(Kind::Stop, "a1", Some(&dispatch)).as_deref(),
            Some("older")
        );
        assert_eq!(
            pick(Kind::Stop, "fresh", Some(&dispatch)).as_deref(),
            Some("named")
        );
        assert_eq!(
            choose_flow(Kind::Start, &flows, "other-session", "x", "", None),
            None
        );
    }

    fn at(rfc3339: &str) -> SystemTime {
        SystemTime::try_from(rfc3339.parse::<jiff::Timestamp>().expect("timestamp"))
            .expect("timestamp within SystemTime range")
    }

    /// Three running rows `a1`..`a3` started at 09:00, one transcript each.
    fn running_store() -> AgentsStore {
        let mut store = AgentsStore::default();
        for agent_id in ["a1", "a2", "a3"] {
            apply(&mut store, start(agent_id, &[1]), "2026-09-29T09:00:00Z");
        }
        store
    }

    const REAP_NOW: &str = "2026-09-29T12:00:00Z";

    fn write_store(root: &Path, slug: &str, session: &str) {
        let mut store = AgentsStore::default();
        apply(&mut store, start("a1", &[1]), "t0");
        store.agents[0].session_id = session.into();
        let dir = root.join(".claude").join("flows").join(slug);
        std::fs::create_dir_all(&dir).expect("flow dir");
        let text = toml::to_string(&schema::to_toml(&store)).expect("store serialises");
        std::fs::write(dir.join(STORE_FILE), text).expect("store written");
    }

    fn loaded_slugs(root: &Path, session_id: &str) -> Vec<String> {
        load_flows(root, session_id)
            .into_iter()
            .map(|(slug, _)| slug)
            .collect()
    }

    #[test]
    fn load_flows_skips_a_store_lacking_the_session_id() {
        crate::test_support::with_root(|root| {
            write_store(root, "has-it", "s1");
            write_store(root, "other", "s2");
            let broken = root.join(".claude").join("flows").join("broken");
            std::fs::create_dir_all(&broken).expect("flow dir");
            std::fs::write(broken.join(STORE_FILE), "not = [valid").expect("store written");

            assert_eq!(loaded_slugs(root, "s1"), vec!["has-it".to_string()]);
        });
    }

    #[test]
    fn load_flows_reads_nothing_in_an_unmigrated_repository() {
        crate::test_support::with_root(|root| {
            write_store(root, "has-it", "s1");
            std::fs::remove_file(root.join(crate::layout::LAYOUT_STAMP)).expect("stamp removed");

            assert!(loaded_slugs(root, "s1").is_empty());
        });
    }

    #[test]
    fn load_flows_with_an_empty_session_id_parses_every_store() {
        crate::test_support::with_root(|root| {
            write_store(root, "has-it", "s1");
            write_store(root, "other", "s2");

            assert_eq!(
                loaded_slugs(root, ""),
                vec!["has-it".to_string(), "other".to_string()]
            );
        });
    }

    #[test]
    fn load_flows_parses_every_store_for_a_session_id_with_escapable_bytes() {
        crate::test_support::with_root(|root| {
            write_store(root, "has-it", "s1");
            write_store(root, "other", "s2");

            assert_eq!(
                loaded_slugs(root, "s\"1"),
                vec!["has-it".to_string(), "other".to_string()]
            );
        });
    }

    #[test]
    fn a_running_row_whose_transcript_went_quiet_is_reaped() {
        let mut store = running_store();
        let reaped = reap(
            &mut store,
            REAP_NOW,
            ("s1", "a3"),
            REAP_AFTER,
            |_, path| match path {
                "/p/agent-a1.jsonl" => Some(at("2026-09-29T10:30:00Z")),
                "/p/agent-a2.jsonl" => Some(at("2026-09-29T11:30:00Z")),
                _ => Some(at("2026-09-29T09:00:00Z")),
            },
        );
        assert_eq!(reaped, 1);
        let stale = &store.agents[0];
        assert_eq!(stale.status, AgentStatus::Stopped);
        assert_eq!(stale.ended_at, "2026-09-29T10:30:00Z");
        assert_eq!(stale.updated_at, REAP_NOW);
        assert_eq!(stale.segments[0].ended_at, "2026-09-29T10:30:00Z");
        // A fresh transcript and the event's own row are both left running.
        assert_eq!(store.agents[1].status, AgentStatus::Running);
        assert_eq!(store.agents[2].status, AgentStatus::Running);
        assert_eq!(store.agents[2].ended_at, "");
    }

    #[test]
    fn a_row_without_a_readable_transcript_mtime_is_not_reaped() {
        let mut store = running_store();
        store.agents[1].transcript_path.clear();
        let before = store.clone();
        let reaped = reap(
            &mut store,
            REAP_NOW,
            ("s1", "none"),
            REAP_AFTER,
            |_, path| {
                // An empty path must read as unreadable even where a lookup answers.
                (path.is_empty() || path == "/p/agent-a3.jsonl").then(|| at("2026-09-29T09:00:00Z"))
            },
        );
        assert_eq!(reaped, 1);
        assert_eq!(store.agents[0], before.agents[0]);
        assert_eq!(store.agents[1], before.agents[1]);
        assert_eq!(store.agents[2].status, AgentStatus::Stopped);
    }

    #[test]
    fn idle_and_stopped_rows_are_not_reaped() {
        let mut store = AgentsStore::default();
        apply(
            &mut store,
            teammate_start("a1", "worker-1", &[3]),
            "2026-09-29T09:00:00Z",
        );
        apply(&mut store, stop("a1", None), "2026-09-29T09:10:00Z");
        apply(&mut store, start("a2", &[4]), "2026-09-29T09:00:00Z");
        apply(&mut store, stop("a2", None), "2026-09-29T09:10:00Z");
        store.agents[0].transcript_path = "/p/agent-a1.jsonl".into();
        store.agents[1].transcript_path = "/p/agent-a2.jsonl".into();
        let before = store.clone();
        let reaped = reap(&mut store, REAP_NOW, ("s1", "none"), REAP_AFTER, |_, _| {
            Some(at("2026-09-29T09:00:00Z"))
        });
        assert_eq!(reaped, 0);
        assert_eq!(store, before);
    }

    #[test]
    fn the_summary_is_trimmed_to_its_cap_on_a_char_boundary() {
        let long = "é".repeat(SUMMARY_MAX_CHARS + 5);
        let trimmed = trim_summary(&long);
        assert_eq!(trimmed.chars().count(), SUMMARY_MAX_CHARS);
    }

    /// Homes whose default Claude config dir is `dir`, so a session under
    /// `dir/projects/` is stored relative.
    fn default_homes(dir: &Path) -> TranscriptHomes {
        TranscriptHomes {
            claude_dir: None,
            default_claude_dir: Some(dir.to_path_buf()),
            codex_home: None,
        }
    }

    #[test]
    fn record_writes_the_store_of_an_existing_flow_only() {
        crate::test_support::with_root(|root| {
            let homes = default_homes(root);
            let record = |harness, payload: &JsonValue, args: &WriteIntegrityArgs| {
                record_in(harness, payload, args, homes.clone())
            };
            let proj = root.join("projects").join("proj");
            let sub = proj.join("s1").join("subagents");
            std::fs::create_dir_all(&sub).expect("subagents dir");
            std::fs::write(proj.join("s1.jsonl"), "").expect("parent transcript");
            let prompt = json!({"type": "user", "message": {"content":
                "tomlctl tasks show 6 --slug live-flow --with body"}});
            std::fs::write(sub.join("agent-a1.jsonl"), format!("{prompt}\n"))
                .expect("agent transcript");
            std::fs::write(
                sub.join("agent-a1.meta.json"),
                r#"{"agentType":"implement-deep"}"#,
            )
            .expect("meta");

            let payload = json!({
                "hook_event_name": "SubagentStart",
                "session_id": "s1",
                "agent_id": "a1",
                "agent_type": "implement-deep",
                "transcript_path": proj.join("s1.jsonl").to_string_lossy(),
            });
            let args = WriteIntegrityArgs {
                allow_outside: false,
                no_write_integrity: false,
                verify_integrity: false,
                strict_integrity: false,
                no_create: false,
            };

            let flow_dir = root.join(".claude").join("flows").join("live-flow");
            assert_eq!(
                record(Harness::ClaudeCode, &payload, &args).expect("records"),
                not_recorded("unknown-flow")
            );
            assert!(!flow_dir.join(STORE_FILE).exists());

            std::fs::create_dir_all(&flow_dir).expect("flow dir");
            std::fs::write(flow_dir.join("context.toml"), "slug = \"live-flow\"\n")
                .expect("context");
            assert_eq!(
                record(Harness::ClaudeCode, &payload, &args).expect("records"),
                json!({"recorded": true, "slug": "live-flow", "event": "start",
                       "id": "A1", "task_ids": [6], "item_ids": []})
            );
            let written = schema::from_toml(
                &io::read_toml(&flow_dir.join(STORE_FILE)).expect("store written"),
            )
            .expect("store reads");
            assert_eq!(written.schema_version, 1);
            assert!(written.last_updated.is_some());
            assert_eq!(written.agents[0].segments[0].task_ids, vec![6]);
            assert_eq!(
                written.agents[0].transcript_path,
                "s1/subagents/agent-a1.jsonl"
            );

            let internal = json!({"hook_event_name": "SubagentStop", "agent_type": ""});
            assert_eq!(
                record(Harness::ClaudeCode, &internal, &args).expect("records"),
                not_recorded("internal-agent")
            );
            assert!(record(Harness::Manual, &payload, &args).is_err());
        });
    }

    /// A Workflow-dispatched agent of a session no flow has seen yet: its
    /// transcript sits under `subagents/workflows/<run>/`, which the start
    /// payload does not name.
    #[test]
    fn a_session_outside_the_default_config_dir_is_stored_absolute() {
        crate::test_support::with_root(|root| {
            // The writer's CLAUDE_CONFIG_DIR is `alt`; the default dir is elsewhere.
            let proj = root.join("alt").join("projects").join("proj");
            let sub = proj.join("s1").join("subagents");
            std::fs::create_dir_all(&sub).expect("subagents dir");
            std::fs::write(proj.join("s1.jsonl"), "").expect("parent transcript");
            let prompt = json!({"type": "user", "message": {"content":
                "tomlctl tasks show 6 --slug live-flow --with body"}});
            let agent = sub.join("agent-a1.jsonl");
            std::fs::write(&agent, format!("{prompt}\n")).expect("agent transcript");
            let flow_dir = root.join(".claude").join("flows").join("live-flow");
            std::fs::create_dir_all(&flow_dir).expect("flow dir");
            std::fs::write(flow_dir.join("context.toml"), "slug = \"live-flow\"\n")
                .expect("context");
            let args = WriteIntegrityArgs {
                allow_outside: false,
                no_write_integrity: false,
                verify_integrity: false,
                strict_integrity: false,
                no_create: false,
            };
            let payload = json!({
                "hook_event_name": "SubagentStart",
                "session_id": "s1",
                "agent_id": "a1",
                "agent_type": "implement-deep",
                "transcript_path": proj.join("s1.jsonl").to_string_lossy(),
            });
            let homes = default_homes(&root.join("home").join(".claude"));
            let out =
                record_in(Harness::ClaudeCode, &payload, &args, homes.clone()).expect("records");
            assert_eq!(out["recorded"], true, "{out}");
            let store = schema::from_toml(
                &io::read_toml(&flow_dir.join(STORE_FILE)).expect("store written"),
            )
            .expect("store reads");
            let stored = &store.agents[0].transcript_path;
            assert!(Path::new(stored).is_absolute(), "{stored}");
            assert!(stored.ends_with("agent-a1.jsonl"), "{stored}");
            // A reader without the writer's config dir resolves it as is.
            let resolved = TranscriptResolver::new(homes, None)
                .resolve("claude-code", stored)
                .expect("the stored transcript resolves");
            assert_eq!(
                std::fs::canonicalize(resolved).expect("resolved exists"),
                std::fs::canonicalize(&agent).expect("agent exists")
            );
        });
    }

    #[test]
    fn record_resolves_a_workflow_agent_on_start_and_dates_a_stop_only_row() {
        crate::test_support::with_root(|root| {
            let homes = default_homes(root);
            let record = |harness, payload: &JsonValue, args: &WriteIntegrityArgs| {
                record_in(harness, payload, args, homes.clone())
            };
            let proj = root.join("projects").join("proj");
            let run = proj
                .join("s1")
                .join("subagents")
                .join("workflows")
                .join("wf_1");
            std::fs::create_dir_all(&run).expect("workflow run dir");
            std::fs::write(proj.join("s1.jsonl"), "").expect("parent transcript");
            let lines = [
                json!({"type": "user", "timestamp": "2026-11-11T10:20:13.405Z",
                       "message": {"content": "[Workflow harness — user request] /implement"}}),
                json!({"type": "user", "timestamp": "2026-11-11T10:20:13.405Z",
                       "message": {"content":
                           "`tomlctl plan view --slug live-flow --for worker --task 4`"}}),
            ];
            for agent in ["a1", "a2"] {
                std::fs::write(
                    run.join(format!("agent-{agent}.jsonl")),
                    lines.iter().map(|l| format!("{l}\n")).collect::<String>(),
                )
                .expect("agent transcript");
            }
            let flow_dir = root.join(".claude").join("flows").join("live-flow");
            std::fs::create_dir_all(&flow_dir).expect("flow dir");
            std::fs::write(flow_dir.join("context.toml"), "slug = \"live-flow\"\n")
                .expect("context");
            let args = WriteIntegrityArgs {
                allow_outside: false,
                no_write_integrity: false,
                verify_integrity: false,
                strict_integrity: false,
                no_create: false,
            };
            let parent = proj.join("s1.jsonl").to_string_lossy().into_owned();

            let start = json!({"hook_event_name": "SubagentStart", "session_id": "s1",
                               "agent_id": "a1", "agent_type": "plan-worker-lite",
                               "transcript_path": parent});
            assert_eq!(
                record(Harness::ClaudeCode, &start, &args).expect("records"),
                json!({"recorded": true, "slug": "live-flow", "event": "start",
                       "id": "A1", "task_ids": [4], "item_ids": []})
            );

            let stop = json!({"hook_event_name": "SubagentStop", "session_id": "s1",
                              "agent_id": "a2", "agent_type": "plan-worker-lite",
                              "transcript_path": parent,
                              "agent_transcript_path": run.join("agent-a2.jsonl").to_string_lossy()});
            record(Harness::ClaudeCode, &stop, &args).expect("records");
            let store = schema::from_toml(
                &io::read_toml(&flow_dir.join(STORE_FILE)).expect("store written"),
            )
            .expect("store reads");
            assert_eq!(
                store.agents[0].transcript_path,
                "s1/subagents/workflows/wf_1/agent-a1.jsonl"
            );
            let row = &store.agents[1];
            assert_eq!(row.agent_id, "a2");
            assert_eq!(
                row.transcript_path,
                "s1/subagents/workflows/wf_1/agent-a2.jsonl"
            );
            assert_eq!(row.started_at, "2026-11-11T10:20:13.405Z");
            assert_ne!(row.ended_at, row.started_at);
            assert_eq!(row.segments[0].task_ids, vec![4]);
        });
    }

    fn codex_line(kind: &str, payload: JsonValue) -> String {
        json!({"timestamp": "2026-09-29T10:00:01.000Z", "type": kind, "payload": payload})
            .to_string()
    }

    #[test]
    fn record_maps_codex_start_and_stop_payloads_onto_one_row() {
        crate::test_support::with_root(|root| {
            let day = root
                .join("codex-home")
                .join("sessions")
                .join("2026")
                .join("09")
                .join("29");
            std::fs::create_dir_all(&day).expect("rollout dir");
            let session = "0199a3b0-11aa-7c3e-8f00-3d2c1b0a9f8e";
            let child = "0199a3c1-7f2e-7d40-9b1a-5c7e2f0a1b2c";
            let parent_rollout = day.join(format!("rollout-2026-09-29T09-58-12-{session}.jsonl"));
            let child_rollout = day.join(format!("rollout-2026-09-29T10-00-00-{child}.jsonl"));
            std::fs::write(&parent_rollout, "").expect("parent rollout");
            let usage = json!({"input_tokens": 41000, "cached_input_tokens": 38400,
                "output_tokens": 1200, "reasoning_output_tokens": 640, "total_tokens": 42200});
            let lines = [
                codex_line(
                    "session_meta",
                    json!({"id": child, "timestamp": "2026-09-29T10:00:00.000Z",
                        "cwd": root.to_string_lossy(), "originator": "codex_cli_rs",
                        "cli_version": "0.158.0"}),
                ),
                codex_line(
                    "response_item",
                    json!({"type": "message", "role": "user", "content": [{"type": "input_text",
                        "text": "DISPATCH: implement-deep\nFetch it: `tomlctl tasks show 6 --slug codex-flow --with body,files,deps`"}]}),
                ),
                codex_line(
                    "response_item",
                    json!({"type": "message", "role": "assistant", "content": [
                        {"type": "output_text", "text": "Applied task 6."}], "phase": "final_answer"}),
                ),
                codex_line(
                    "event_msg",
                    json!({"type": "token_count", "info": {"total_token_usage": usage,
                        "last_token_usage": usage, "model_context_window": 272000},
                        "rate_limits": null}),
                ),
            ];
            std::fs::write(&child_rollout, lines.join("\n") + "\n").expect("child rollout");
            let flow_dir = root.join(".claude").join("flows").join("codex-flow");
            std::fs::create_dir_all(&flow_dir).expect("flow dir");
            std::fs::write(flow_dir.join("context.toml"), "slug = \"codex-flow\"\n")
                .expect("context");
            let args = WriteIntegrityArgs {
                allow_outside: false,
                no_write_integrity: false,
                verify_integrity: false,
                strict_integrity: false,
                no_create: false,
            };

            // `cwd` is left out: record would chdir the whole test process.
            let start = json!({
                "hook_event_name": "SubagentStart",
                "session_id": session,
                "turn_id": "019a0001-0000-7000-8000-000000000001",
                "agent_id": child,
                "agent_type": "worker",
                "model": "gpt-5-codex",
                "permission_mode": "bypassPermissions",
                "transcript_path": child_rollout.to_string_lossy(),
            });
            assert_eq!(
                record(Harness::Codex, &start, &args).expect("records"),
                json!({"recorded": true, "slug": "codex-flow", "event": "start",
                       "id": "A1", "task_ids": [6], "item_ids": []})
            );

            let stop = json!({
                "hook_event_name": "SubagentStop",
                "session_id": session,
                "turn_id": "019a0001-0000-7000-8000-000000000001",
                "agent_id": child,
                "agent_type": "worker",
                "model": "gpt-5-codex",
                "permission_mode": "bypassPermissions",
                "transcript_path": parent_rollout.to_string_lossy(),
                "agent_transcript_path": child_rollout.to_string_lossy(),
                "last_assistant_message": "Applied task 6.",
                "stop_hook_active": false,
            });
            assert_eq!(
                record(Harness::Codex, &stop, &args).expect("records"),
                json!({"recorded": true, "slug": "codex-flow", "event": "stop",
                       "id": "A1", "task_ids": [6], "item_ids": []})
            );

            let store = schema::from_toml(
                &io::read_toml(&flow_dir.join(STORE_FILE)).expect("store written"),
            )
            .expect("store reads");
            assert_eq!(store.agents.len(), 1);
            let row = &store.agents[0];
            assert_eq!(row.harness, Harness::Codex);
            assert_eq!(row.session_id, session);
            assert_eq!(row.agent_id, child);
            assert_eq!(row.agent_type, "worker");
            assert_eq!(row.kind, AgentKind::Subagent);
            assert_eq!(row.name, "");
            assert_eq!(row.status, AgentStatus::Stopped);
            assert_eq!(row.summary, "Applied task 6.");
            assert_eq!(row.context_tokens, 42200);
            assert!(row.usage.is_zero(), "a Codex agent records no usage");
            assert!(
                row.transcript_path.ends_with(&format!("{child}.jsonl")),
                "{}",
                row.transcript_path
            );
            assert_eq!(row.segments.len(), 1);
            assert_eq!(row.segments[0].task_ids, vec![6]);
            assert!(!row.segments[0].ended_at.is_empty());
        });
    }

    #[test]
    fn a_codex_transcript_path_is_relative_to_codex_home() {
        crate::test_support::with_root(|root| {
            let home = root.join("codex-home");
            let day = home.join("sessions").join("2026").join("09").join("29");
            std::fs::create_dir_all(&day).expect("rollout dir");
            let child = "0199a3c1-7f2e-7d40-9b1a-5c7e2f0a1b2c";
            let name = format!("rollout-2026-09-29T10-00-00-{child}.jsonl");
            let rollout = day.join(&name);
            let dispatch = codex_line(
                "response_item",
                json!({"type": "message", "role": "user", "content": [{"type": "input_text",
                    "text": "`tomlctl tasks show 6 --slug codex-flow --with body`"}]}),
            );
            std::fs::write(&rollout, dispatch + "\n").expect("rollout");
            let flow_dir = root.join(".claude").join("flows").join("codex-flow");
            std::fs::create_dir_all(&flow_dir).expect("flow dir");
            std::fs::write(flow_dir.join("context.toml"), "slug = \"codex-flow\"\n")
                .expect("context");
            let args = WriteIntegrityArgs {
                allow_outside: false,
                no_write_integrity: false,
                verify_integrity: false,
                strict_integrity: false,
                no_create: false,
            };
            let homes = TranscriptHomes {
                claude_dir: None,
                default_claude_dir: None,
                codex_home: Some(home.clone()),
            };

            let start = json!({
                "hook_event_name": "SubagentStart",
                "session_id": "0199a3b0-11aa-7c3e-8f00-3d2c1b0a9f8e",
                "agent_id": child,
                "agent_type": "worker",
                "transcript_path": rollout.to_string_lossy(),
            });
            let out = record_in(Harness::Codex, &start, &args, homes.clone()).expect("records");
            assert_eq!(out["recorded"], true, "{out}");

            let store = schema::from_toml(
                &io::read_toml(&flow_dir.join(STORE_FILE)).expect("store written"),
            )
            .expect("store reads");
            let stored = &store.agents[0].transcript_path;
            assert_eq!(*stored, format!("sessions/2026/09/29/{name}"));
            let resolved = TranscriptResolver::new(homes, None)
                .resolve("codex", stored)
                .expect("the stored rollout resolves");
            assert_eq!(
                std::fs::canonicalize(resolved).expect("resolved exists"),
                std::fs::canonicalize(&rollout).expect("rollout exists")
            );
        });
    }

    #[test]
    fn a_codex_payload_without_its_rollout_degrades_like_a_missing_transcript() {
        crate::test_support::with_root(|root| {
            let flow_dir = root.join(".claude").join("flows").join("codex-flow");
            std::fs::create_dir_all(&flow_dir).expect("flow dir");
            std::fs::write(flow_dir.join("context.toml"), "slug = \"codex-flow\"\n")
                .expect("context");
            let args = WriteIntegrityArgs {
                allow_outside: false,
                no_write_integrity: false,
                verify_integrity: false,
                strict_integrity: false,
                no_create: false,
            };

            // Both transcript paths are nullable in Codex's stop schema.
            let stop = json!({
                "hook_event_name": "SubagentStop",
                "session_id": "s-codex",
                "turn_id": "t1",
                "agent_id": "0199a3c1-0000-7000-8000-00000000000f",
                "agent_type": "default",
                "model": "gpt-5-codex",
                "permission_mode": "default",
                "transcript_path": null,
                "agent_transcript_path": null,
                "last_assistant_message": null,
                "stop_hook_active": false,
            });
            assert_eq!(
                record(Harness::Codex, &stop, &args).expect("records"),
                not_recorded("no-flow")
            );
            assert!(!flow_dir.join(STORE_FILE).exists());

            let idle = json!({"hook_event_name": "TeammateIdle", "session_id": "s-codex",
                              "teammate_name": "worker-1"});
            assert_eq!(
                record(Harness::Codex, &idle, &args).expect("records"),
                not_recorded("unsupported-event")
            );
        });
    }
}
