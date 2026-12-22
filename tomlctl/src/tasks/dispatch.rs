//! `TasksOp` fan-out to the verb modules.
//!
//! Every variant is destructured field-by-field with no `..` rest pattern, so
//! a flag added to a variant fails to compile here rather than being silently
//! dropped on the way to its leaf.
//!
//! `store::resolve_store_path` raises the empty-target refusal, so no arm
//! repeats it. The one validation clap cannot express stays here: `closure`'s
//! mode paired with its direction.

use std::path::Path;

use anyhow::Result;
use serde_json::{Value as JsonValue, json};

use super::closure::{Direction, Target};
use super::finding::finding_json;
use super::{add, backlog_refs, check, closure, edges, list, ready, remove, show, store, update};
use crate::cli::TasksOp;
use crate::errors::{ErrorKind, tagged_err};
use crate::io::{advise, read_ndjson_source};
use crate::output::{Rows, print_json, print_json_compact, print_report, print_rows_compact};

pub(crate) fn dispatch(op: TasksOp) -> Result<()> {
    match op {
        TasksOp::Add {
            target,
            title,
            title_file,
            effort,
            files,
            needs,
            coupling,
            milestone,
            action,
            action_file,
            detail,
            detail_file,
            integrity,
        } => {
            let path = store::resolve_store_path(target.slug.as_deref(), target.file.as_deref())?;
            store::require_flow_dir(target.slug.as_deref(), target.file.as_deref(), &path)?;
            let task = add::NewTask {
                title: add::literal_or_file(title, title_file, "title")?.unwrap_or_default(),
                effort,
                files,
                needs,
                coupling,
                milestone: milestone.unwrap_or_default(),
                action: add::body(action, action_file)?,
                detail: add::body(detail, detail_file)?,
            };
            let outcome = add::add(&path, &integrity, task)?;
            print_json_compact(&with_advisories(
                json!({
                    "ok": true,
                    "id": outcome.id,
                    "ref": outcome.r#ref,
                    "batch": outcome.batch,
                }),
                std::slice::from_ref(&outcome),
            ))
        }

        TasksOp::AddMany {
            target,
            ndjson,
            integrity,
        } => {
            let path = store::resolve_store_path(target.slug.as_deref(), target.file.as_deref())?;
            store::require_flow_dir(target.slug.as_deref(), target.file.as_deref(), &path)?;
            let outcomes = add::add_many(&path, &integrity, &read_ndjson_source(&ndjson)?)?;
            let rows: Vec<_> = outcomes
                .iter()
                .map(|outcome| {
                    json!({
                        "id": outcome.id,
                        "ref": outcome.r#ref,
                        "batch": outcome.batch,
                    })
                })
                .collect();
            print_json_compact(&with_advisories(
                json!({
                    "ok": true,
                    "added": rows.len(),
                    "rows": rows,
                }),
                &outcomes,
            ))
        }

        TasksOp::Update {
            ids,
            target,
            status,
            agent,
            commit,
            milestone,
            task_ref,
            set,
            ndjson,
            dry_run,
            integrity,
        } => {
            let path = store::resolve_store_path(target.slug.as_deref(), target.file.as_deref())?;
            let outcomes = match ndjson {
                Some(src) => {
                    let rows = update::rows_from_ndjson(&read_ndjson_source(&src)?)?;
                    update::update_rows(&path, &integrity, &rows, dry_run)?
                }
                None => {
                    let fields = update::UpdateFields {
                        status,
                        agent,
                        commit,
                        milestone,
                        task_ref,
                        set,
                    };
                    update::update_many(&path, &integrity, &ids.into_ids(), fields, dry_run)?
                }
            };
            // A store named by `--file` belongs to no flow an owner's source
            // could name.
            let (owners, owner_errors) = match target.slug.as_deref() {
                Some(slug) if !dry_run => update::record_owners(slug, &outcomes, &integrity),
                _ => Default::default(),
            };
            // `dry_run` is present only on a preview, and the owner keys only
            // when a stamped row declares an owner.
            let mark = |mut envelope: JsonValue| {
                if dry_run {
                    envelope["dry_run"] = json!(true);
                }
                if !owners.is_empty() || !owner_errors.is_empty() {
                    envelope["owners"] = json!(owners);
                    envelope["owner_errors"] = json!(owner_errors);
                }
                envelope
            };
            if let [outcome] = outcomes.as_slice() {
                return print_json_compact(&mark(json!({
                    "ok": true,
                    "id": outcome.id,
                    "ref": outcome.r#ref,
                    "changed": outcome.changed,
                })));
            }
            let results: Vec<_> = outcomes
                .into_iter()
                .map(|outcome| {
                    json!({
                        "id": outcome.id,
                        "ref": outcome.r#ref,
                        "changed": outcome.changed,
                    })
                })
                .collect();
            print_rows_compact(
                &mark(json!({
                    "ok": true,
                    "results": results,
                })),
                Rows::Field("results"),
            )
        }

        TasksOp::Remove {
            id,
            target,
            force,
            reason,
            integrity,
        } => {
            let path = store::resolve_store_path(target.slug.as_deref(), target.file.as_deref())?;
            let outcome = remove::remove(&path, &integrity, id, force, reason.as_deref())?;
            let mut envelope = json!({
                "ok": true,
                "id": outcome.id,
                "ref": outcome.r#ref,
                "rewired": outcome.rewired,
            });
            // Present only when a record still names the id, as `advisories`
            // is on `add`.
            if !outcome.plan_refs.is_empty() {
                envelope["plan_refs"] = outcome
                    .plan_refs
                    .iter()
                    .map(|entry| json!({"kind": entry.kind, "id": entry.id, "field": entry.field}))
                    .collect();
            }
            print_json_compact(&envelope)
        }

        TasksOp::Show {
            ids,
            target,
            with,
            integrity,
        } => show::dispatch(&ids.into_ids(), target, with, integrity),

        TasksOp::List {
            target,
            count,
            with,
            query,
            integrity,
        } => list::dispatch(target, count, with, query, integrity),

        TasksOp::Edges {
            target,
            kind,
            dot,
            integrity,
        } => edges::dispatch(target, kind, dot, integrity),

        TasksOp::Ready {
            target,
            in_flight,
            milestone,
            integrity,
        } => {
            let path = store::resolve_store_path(target.slug.as_deref(), target.file.as_deref())?;
            let store = store::load(&path, &integrity)?;
            let frontier = match milestone {
                Some(milestone) => ready::ready_in_milestone(&store, &in_flight, &milestone)?,
                None => ready::ready(&store, &in_flight)?,
            };
            print_json(&frontier)
        }

        TasksOp::Closure {
            target,
            milestone,
            task,
            up,
            down,
            integrity,
        } => {
            let path = store::resolve_store_path(target.slug.as_deref(), target.file.as_deref())?;
            let mode = closure_target(milestone, task, up, down)?;
            let store = store::load(&path, &integrity)?;
            print_json(&closure::closure(&store, mode)?)
        }

        TasksOp::Check {
            target,
            in_flight,
            integrity,
        } => {
            let path = store::resolve_store_path(target.slug.as_deref(), target.file.as_deref())?;
            let store = store::load(&path, &integrity)?;
            let mut findings = check::check(&store, &in_flight);
            findings.extend(backlog_refs::linked_backlog_findings(
                &store,
                target.slug.as_deref(),
            )?);
            let code = check::exit_code(&findings);
            let rendered: Vec<_> = findings.iter().map(finding_json).collect();
            print_report(
                json!({ "ok": code == 0, "findings": rendered }),
                Rows::Field("findings"),
            )?;
            if code != 0 {
                return Err(crate::invocation::ExitWith(code).into());
            }
            Ok(())
        }

        TasksOp::Snapshot { target, integrity } => {
            let path = store::resolve_store_path(target.slug.as_deref(), target.file.as_deref())?;
            // Under `--file` there is no slug; the flow directory's name is
            // the slug a `--slug` read of the same store would carry.
            let slug = match target.slug {
                Some(slug) => slug,
                None => path
                    .parent()
                    .and_then(Path::file_name)
                    .map(|name| name.to_string_lossy().into_owned())
                    .unwrap_or_default(),
            };
            let snap = super::snapshot(&slug, &path, &integrity, None)?
                .expect("no known revision always builds");
            print_report(snap, Rows::Field("tasks"))
        }
    }
}

/// `advisories` is present only when a row raised one. A captured stderr never
/// shows the line, so the envelope is what reaches a carrier.
fn with_advisories(
    mut envelope: serde_json::Value,
    outcomes: &[add::AddOutcome],
) -> serde_json::Value {
    let advisories: Vec<&str> = outcomes
        .iter()
        .filter_map(|outcome| outcome.advisory.as_deref())
        .collect();
    for advisory in &advisories {
        advise!("tomlctl: {advisory}");
    }
    if !advisories.is_empty() {
        envelope["advisories"] = json!(advisories);
    }
    envelope
}

/// The shapes `Target` cannot express and clap's pairwise `conflicts_with`
/// does not catch: no mode at all, and a direction with no task to walk from.
/// A direction alongside `--milestone` is refused, not ignored.
fn closure_target(
    milestone: Option<String>,
    task: Option<u32>,
    up: bool,
    down: bool,
) -> Result<Target> {
    match (milestone, task) {
        (Some(id), _) if up || down => Err(refuse(format!(
            "--up/--down walk one task: pass --task <N>, or drop them to print milestone `{id}`"
        ))),
        (Some(id), _) => Ok(Target::Milestone(id)),
        (None, Some(id)) if up => Ok(Target::Task {
            id,
            direction: Direction::Up,
        }),
        (None, Some(id)) if down => Ok(Target::Task {
            id,
            direction: Direction::Down,
        }),
        (None, Some(_)) => Err(refuse(
            "--task needs a direction: pass --up (dependencies) or --down (dependents)".to_string(),
        )),
        (None, None) => Err(refuse(
            "no closure target: pass --milestone <ID> or --task <N> --up|--down".to_string(),
        )),
    }
}

fn refuse(message: String) -> anyhow::Error {
    tagged_err(ErrorKind::Validation, None, message)
}
