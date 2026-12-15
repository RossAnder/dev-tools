//! `plan progress` and `plan drain`: the milestone feed at
//! `.implement-runs/<slug>/progress.json` and the drain request beside it
//! in `drain.json`. The feed is rewritten after every task-store write that
//! moves a row's `status`, every start or close of an `implement:` run and
//! every drain request or clear. A refresh that fails warns on stderr and
//! never fails the write that triggered it.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde_json::{Value as JsonValue, json};

use super::schema::{PlanStore, Run, RunState};
use super::store;
use crate::cli::{PlanDrainArgs, PlanProgressArgs, ReadIntegrityArgs};
use crate::errors::{ErrorKind, tagged_err};
use crate::io::repo_or_cwd_root;
use crate::output::print_json_line;
use crate::tasks::load_store;
use crate::tasks::schema::{Status, Store};

pub(crate) const PROGRESS: &str = "progress.json";
pub(crate) const DRAIN: &str = "drain.json";
const PLAN_FILE: &str = "plan.toml";
const IMPLEMENT: &str = "implement:";
const DEFAULT_BY: &str = "orchestrator";

pub(super) fn progress(args: PlanProgressArgs) -> Result<()> {
    let slug = args.target.slug.as_str();
    let root = repo_or_cwd_root()?;
    let feed = compute(&root, slug, &args.integrity)?;
    write_feed(&root, slug, &feed)?;
    print_json_line(&feed)
}

pub(super) fn drain(args: PlanDrainArgs) -> Result<()> {
    let slug = args.target.slug.as_str();
    store::require_plan_store(&store::resolve(slug)?)?;
    if args.by.is_some() && !args.request {
        return Err(tagged_err(
            ErrorKind::Validation,
            None,
            "`--by` names who asked for a drain, so it takes `--request`".to_string(),
        ));
    }
    let root = repo_or_cwd_root()?;
    let path = flow_runs(&root, slug)?.join(DRAIN);
    if args.request {
        let request = json!({
            "requested_at": now_seconds(),
            "by": args.by.as_deref().unwrap_or(DEFAULT_BY),
        });
        crate::io::atomic_write(&path, format!("{request}\n").as_bytes())
            .with_context(|| format!("writing {}", path.display()))?;
        refresh_or_warn(&root, slug);
    } else if args.clear {
        match fs::remove_file(&path) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(e).with_context(|| format!("removing {}", path.display())),
        }
        refresh_or_warn(&root, slug);
    }
    let out = match read_drain(&root, slug) {
        Some(request) => json!({
            "requested": true,
            "requested_at": request["requested_at"],
            "by": request["by"],
        }),
        None => json!({ "requested": false, "requested_at": null, "by": null }),
    };
    if args.request || args.clear {
        crate::output::print_json_compact(&out)
    } else {
        print_json_line(&out)
    }
}

/// Refreshes the feed of the flow whose `plan.toml` or `tasks.toml` is at
/// `store_path`, warning on stderr when it cannot. A path outside
/// `<root>/.claude/flows/<slug>/` is left alone.
pub(crate) fn refresh_for_store(store_path: &Path) {
    let Some(flow) = store_path.parent() else {
        return;
    };
    let Some(flows) = flow.parent() else {
        return;
    };
    let Some(claude) = flows.parent() else {
        return;
    };
    let (Some(slug), Some(root)) = (flow.file_name(), claude.parent()) else {
        return;
    };
    if flows.file_name().is_none_or(|name| name != "flows")
        || claude.file_name().is_none_or(|name| name != ".claude")
    {
        return;
    }
    refresh_or_warn(root, &slug.to_string_lossy());
}

/// Rewrites the feed of `slug`, warning on stderr when it cannot.
pub(crate) fn refresh_or_warn(root: &Path, slug: &str) {
    let integrity = ReadIntegrityArgs {
        verify_integrity: false,
        strict_read: false,
    };
    let refreshed = compute(root, slug, &integrity).and_then(|feed| write_feed(root, slug, &feed));
    if let Err(e) = refreshed {
        eprintln!("warning: {slug}'s {PROGRESS} was not refreshed: {e:#}");
    }
}

fn flow_runs(root: &Path, slug: &str) -> Result<PathBuf> {
    crate::flow::validate_slug(slug)?;
    let dir = crate::flow::tracking::runs_root(root)?.join(slug);
    fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
    Ok(dir)
}

fn write_feed(root: &Path, slug: &str, feed: &JsonValue) -> Result<()> {
    let path = flow_runs(root, slug)?.join(PROGRESS);
    crate::io::atomic_write(&path, format!("{feed}\n").as_bytes())
        .with_context(|| format!("writing {}", path.display()))
}

/// The drain request, `None` when no readable one is there.
fn read_drain(root: &Path, slug: &str) -> Option<JsonValue> {
    let path = root
        .join(crate::flow::tracking::RUNS_DIR)
        .join(slug)
        .join(DRAIN);
    let text = fs::read_to_string(path).ok()?;
    serde_json::from_str::<JsonValue>(&text)
        .ok()
        .filter(JsonValue::is_object)
}

fn now_seconds() -> String {
    let now = crate::time::now();
    jiff::Timestamp::from_second(now.as_second())
        .unwrap_or(now)
        .to_string()
}

/// The feed of `slug` as its stores stand: the milestone of the open
/// `implement:` run, or of the latest one when none is open.
fn compute(root: &Path, slug: &str, integrity: &ReadIntegrityArgs) -> Result<JsonValue> {
    crate::flow::validate_slug(slug)?;
    let flow = root.join(".claude").join("flows").join(slug);
    let plan = store::load(&flow.join(PLAN_FILE), integrity)?;
    let tasks = load_store(&flow.join(crate::SNAPSHOT_INPUTS[0]), integrity)?;
    let open = implement_runs(&plan).find(|run| run.is_open());
    let latest = implement_runs(&plan).last();
    let run = open.or(latest);
    let milestone = run.and_then(|run| run.step.strip_prefix(IMPLEMENT));
    let drain = read_drain(root, slug);

    let rows: Vec<_> = tasks
        .items
        .iter()
        .filter(|row| milestone.is_some_and(|m| row.milestone == m))
        .collect();
    let count = |status: Status| rows.iter().filter(|row| row.status == status).count();
    let state = match (open, &drain) {
        (Some(_), Some(_)) => "draining",
        (Some(_), None) => "running",
        (None, _)
            if milestone.is_some()
                && !rows.is_empty()
                && rows.iter().all(|row| row.status == Status::Done) =>
        {
            "done"
        }
        (None, _) => "stopped",
    };
    let entries: Vec<JsonValue> = rows
        .iter()
        .map(|row| {
            json!({
                "id": row.id,
                "title": row.title,
                "status": row.status.as_str(),
                "agent": row.agent,
                "executor": executor(&tasks, &row.r#ref),
            })
        })
        .collect();
    Ok(json!({
        "schema": 1,
        "kind": "milestone",
        "state": state,
        "pid": null,
        "updated_at": now_seconds(),
        "started_at": run.map(|run| run.started.to_string()),
        "slug": slug,
        "milestone": milestone,
        "run_id": open.map(|run| run.run_id.as_str()).filter(|id| !id.is_empty()),
        "drain": drain.map(|request| json!({
            "requested": true,
            "at": request["requested_at"],
            "by": request["by"],
        })),
        "counts": {
            "pending": count(Status::Pending),
            "in_progress": count(Status::InProgress),
            "done": count(Status::Done),
            "failed": count(Status::Failed),
            "deferred": count(Status::Deferred),
            "parked": count(Status::Parked),
        },
        "tasks": entries,
        "gate": milestone.and_then(|m| latest_gate(root, slug, m)),
    }))
}

/// The `implement:` runs that ran or are running, skips and abandoned rows
/// left out, in store order.
fn implement_runs(plan: &PlanStore) -> impl DoubleEndedIterator<Item = &Run> {
    plan.runs.iter().filter(|run| {
        run.step.starts_with(IMPLEMENT)
            && matches!(run.state(), RunState::Open | RunState::Finished)
    })
}

fn executor(tasks: &Store, r#ref: &str) -> JsonValue {
    tasks
        .specs
        .iter()
        .find(|spec| spec.r#ref == r#ref && !spec.executor.is_empty())
        .map_or(JsonValue::Null, |spec| json!(spec.executor))
}

/// `{round, scope, run_dir}` of the newest gate run directory of
/// `milestone` whose `list.toml` carries this milestone's header, the
/// directories `gate-<milestone>-<n>-<k>` ordered by `n` then `k`. A base
/// run's directory never matches, and a task check's lives under `checks/`,
/// which is never read.
fn latest_gate(root: &Path, slug: &str, milestone: &str) -> Option<JsonValue> {
    let dir = root.join(crate::flow::tracking::RUNS_DIR).join(slug);
    let prefix = format!("gate-{milestone}-");
    let mut found: Vec<((u32, u32), PathBuf)> = Vec::new();
    for entry in fs::read_dir(&dir).ok()?.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(rest) = name.strip_prefix(&prefix) else {
            continue;
        };
        let Some((n, k)) = rest.split_once('-') else {
            continue;
        };
        let (Ok(n), Ok(k)) = (n.parse::<u32>(), k.parse::<u32>()) else {
            continue;
        };
        let path = entry.path();
        if path.join(crate::gate::run_dir::LIST).is_file() {
            found.push(((n, k), path));
        }
    }
    found.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
    found.into_iter().find_map(|(_, path)| {
        let header = crate::gate::run_dir::read_header(&path).ok()??;
        (header.milestone == milestone).then(|| {
            json!({
                "round": header.round,
                "scope": header.scope,
                "run_dir": path.to_string_lossy().replace('\\', "/"),
            })
        })
    })
}
