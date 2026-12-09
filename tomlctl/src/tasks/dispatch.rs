//! `TasksOp` fan-out to the verb modules.
//!
//! Every variant is destructured field-by-field with no `..` rest pattern, so
//! a flag added to a variant fails to compile here rather than being silently
//! dropped on the way to its leaf.
//!
//! `store::resolve_store_path` raises the empty-target refusal, so no arm
//! repeats it. The one validation clap cannot express stays here: `closure`'s
//! mode paired with its direction. `render` and `check --plan` reach their
//! plan through `import_plan`, so the recorded `plan_path` — file-controlled
//! input that `atomic_write` accepts unguarded — is validated in exactly one
//! place.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde_json::{Value as JsonValue, json};

use super::closure::{Direction, Target};
use super::finding::finding_json;
use super::schema::Store;
use super::{
    add, backlog_refs, batches, check, closure, edges, import_plan, list, ready, remove, render,
    show, store, train, update,
};
use crate::cli::TasksOp;
use crate::errors::{ErrorKind, tagged_err};
use crate::io::{advise, atomic_write, read_ndjson_source, relativise, repo_or_cwd_root};
use crate::output::{Rows, print_json, print_json_compact, print_report, print_rows_compact};

pub(crate) fn dispatch(op: TasksOp) -> Result<()> {
    match op {
        TasksOp::ImportPlan {
            target,
            plan,
            reconcile_record,
            dry_run,
            integrity,
        } => {
            if target.slug.is_some() || target.file.is_some() {
                let path =
                    store::resolve_store_path(target.slug.as_deref(), target.file.as_deref())?;
                refuse_v2_flow(&path, "import-plan")?;
            }
            let request = import_plan::ImportRequest {
                slug: target.slug.as_deref(),
                file: target.file.as_deref(),
                plan: plan.as_deref(),
                reconcile_record,
                dry_run,
            };
            let import_plan::ImportOutcome {
                added,
                updated,
                unchanged,
                added_refs,
                removed_refs,
                adopted_refs,
                unmatched_refs,
                cleared_checkpoint_refs,
                findings,
            } = import_plan::import_plan(&request, &integrity)?;
            // A write that got this far refused nothing, so only `--dry-run`
            // can carry an error-class finding into the envelope.
            print_json_compact(&json!({
                "ok": check::exit_code(&findings) == 0,
                "added": added,
                "updated": updated,
                "unchanged": unchanged,
                "removed_refs": removed_refs,
                "added_refs": added_refs,
                "adopted_refs": adopted_refs,
                "unmatched_refs": unmatched_refs,
                "cleared_checkpoint_refs": cleared_checkpoint_refs,
                "findings": findings.iter().map(finding_json).collect::<Vec<_>>(),
            }))
        }

        TasksOp::Add {
            target,
            title,
            title_file,
            effort,
            files,
            needs,
            coupling,
            deps_note,
            checkpoint,
            action,
            action_file,
            detail,
            detail_file,
            acceptance,
            acceptance_file,
            integrity,
        } => {
            let path = store::resolve_store_path(target.slug.as_deref(), target.file.as_deref())?;
            let task = add::NewTask {
                title: add::literal_or_file(title, title_file, "title")?.unwrap_or_default(),
                effort,
                files,
                needs,
                coupling,
                deps_note: deps_note.unwrap_or_default(),
                checkpoint: checkpoint.unwrap_or_default(),
                action: add::body(action, action_file)?,
                detail: add::body(detail, detail_file)?,
                acceptance: add::body(acceptance, acceptance_file)?,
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
            checkpoint,
            task_ref,
            unlock,
            relock,
            set,
            ndjson,
            dry_run,
            integrity,
        } => {
            let path = store::resolve_store_path(target.slug.as_deref(), target.file.as_deref())?;
            let outcomes = match ndjson {
                Some(src) => {
                    let rows =
                        update::rows_from_ndjson(&read_ndjson_source(&src)?, unlock, relock)?;
                    update::update_rows(&path, &integrity, &rows, dry_run)?
                }
                None => {
                    let fields = update::UpdateFields {
                        status,
                        agent,
                        commit,
                        checkpoint,
                        task_ref,
                        unlock,
                        relock,
                        set,
                    };
                    update::update_many(&path, &integrity, &ids.into_ids(), fields, dry_run)?
                }
            };
            // A real update's envelope carries no `dry_run` key, so its output
            // is what it was before the flag existed.
            let mark = |mut envelope: JsonValue| {
                if dry_run {
                    envelope["dry_run"] = json!(true);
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
                "pruned_override_fields": outcome.pruned_override_fields,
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
            checkpoint,
            integrity,
        } => {
            let path = store::resolve_store_path(target.slug.as_deref(), target.file.as_deref())?;
            let store = store::load(&path, &integrity)?;
            let frontier = match checkpoint {
                Some(checkpoint) => ready::ready_in_checkpoint(&store, &in_flight, &checkpoint)?,
                None => ready::ready(&store, &in_flight)?,
            };
            print_json(&frontier)
        }

        TasksOp::Batches { target, integrity } => {
            let path = store::resolve_store_path(target.slug.as_deref(), target.file.as_deref())?;
            let store = store::load(&path, &integrity)?;
            print_report(batches::batches(&store)?, Rows::Field("batches"))
        }

        TasksOp::Train {
            target,
            checkpoint,
            ids,
            granularity,
            integrity,
        } => {
            let path = store::resolve_store_path(target.slug.as_deref(), target.file.as_deref())?;
            let store = store::load(&path, &integrity)?;
            let report = train::train(&store, &checkpoint, &ids, granularity)?;
            print_report(report, Rows::Field("groups"))
        }

        TasksOp::Closure {
            target,
            checkpoint,
            task,
            up,
            down,
            integrity,
        } => {
            let path = store::resolve_store_path(target.slug.as_deref(), target.file.as_deref())?;
            let mode = closure_target(checkpoint, task, up, down)?;
            let store = store::load(&path, &integrity)?;
            print_json(&closure::closure(&store, mode)?)
        }

        TasksOp::Check {
            target,
            plan,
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
            if plan && !store::is_v2_flow(&path) {
                let plan_path = plan_target(target.slug.as_deref(), &store)?;
                findings.extend(render::check_render_drift(&store, &read_plan(&plan_path)?)?);
            }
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

        TasksOp::Render {
            target,
            stdout,
            check: check_only,
            integrity,
        } => {
            let path = store::resolve_store_path(target.slug.as_deref(), target.file.as_deref())?;
            refuse_v2_flow(&path, "render")?;
            let store = store::load(&path, &integrity)?;
            let plan_path = plan_target(target.slug.as_deref(), &store)?;
            let source = read_plan(&plan_path)?;
            let relative = relativise(&repo_or_cwd_root()?, &plan_path);

            // Both non-writing modes branch before the render lands anywhere:
            // `--check` is a report and `--stdout` a preview, so neither may
            // leave a byte behind on a plan it disagrees with.
            if check_only {
                let drift = render::check_render_drift(&store, &source)?;
                let code = i32::from(drift.is_some());
                print_json(&json!({
                    "ok": code == 0,
                    "path": relative,
                    "findings": drift.iter().map(finding_json).collect::<Vec<_>>(),
                }))?;
                if code != 0 {
                    return Err(crate::invocation::ExitWith(code).into());
                }
                return Ok(());
            }

            let plan = render::render_into_plan(&store, &source)?;
            if stdout {
                crate::output::print_text(&plan)?;
                return Ok(());
            }

            // Derived output, like `flow render-progress-log`: no `.sha256`
            // sidecar, so the write goes straight through `atomic_write`.
            atomic_write(&plan_path, plan.as_bytes())?;
            print_json_compact(&json!({
                "ok": true,
                "path": relative,
                "sections": render::SECTION_TITLES,
            }))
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

fn read_plan(path: &Path) -> Result<String> {
    fs::read_to_string(path).with_context(|| format!("reading plan `{}`", path.display()))
}

/// The plan `render` rewrites and `check --plan` compares against: the flow
/// context's `plan_path` under `--slug`, the store's own under `--file`.
fn plan_target(slug: Option<&str>, store: &Store) -> Result<PathBuf> {
    match slug {
        Some(slug) => import_plan::resolve_recorded_plan_path(slug, store),
        None => import_plan::resolve_store_plan_path(store),
    }
}

/// The shapes `Target` cannot express and clap's pairwise `conflicts_with`
/// does not catch: no mode at all, and a direction with no task to walk from.
/// A direction alongside `--checkpoint` is refused, not ignored.
fn closure_target(
    checkpoint: Option<String>,
    task: Option<u32>,
    up: bool,
    down: bool,
) -> Result<Target> {
    match (checkpoint, task) {
        (Some(id), _) if up || down => Err(refuse(format!(
            "--up/--down walk one task: pass --task <N>, or drop them to print checkpoint `{id}`"
        ))),
        (Some(id), _) => Ok(Target::Checkpoint(id)),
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
            "no closure target: pass --checkpoint <ID> or --task <N> --up|--down".to_string(),
        )),
    }
}

/// A flow with a `plan.toml` has no plan document to import or render.
fn refuse_v2_flow(store_path: &Path, verb: &str) -> Result<()> {
    if store::is_v2_flow(store_path) {
        return Err(refuse(format!(
            "`tasks {verb}` does not apply to a flow with a plan.toml: it has no plan document; use `plan view`"
        )));
    }
    Ok(())
}

fn refuse(message: String) -> anyhow::Error {
    tagged_err(ErrorKind::Validation, None, message)
}
