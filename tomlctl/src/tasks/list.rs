//! The `list` read verb, over the shared query surface.
//!
//! The store's array is named `items`, so every `items list` predicate,
//! projection, aggregation and output encoding applies to task rows unchanged
//! and this module adds no query semantics of its own. `--count` is wired here
//! because it lives on the CLI variant rather than in `QueryArgs`. `--with`
//! keeps the query's row choice and prints each picked row as `show` does.

use std::io::Write as _;

use anyhow::{Result, anyhow};
use serde_json::Value as JsonValue;

use super::schema::{self, Store};
use super::{show, store};
use crate::cli::{
    LegacyShortcuts, QueryArgs, ReadIntegrityArgs, ShowPart, TasksTarget, read_integrity_opts,
};
use crate::io::{read_doc, strict_read_check};
use crate::output::{self, OutputOpts, Rows, Shape, Style};
use crate::query::{self, Query};

/// The array the store keeps its rows in, and the reason the whole `items`
/// query machinery applies to them.
const ARRAY_ITEMS: &str = "items";

/// The text fields `--grep` searches when no `--grep-field` is given.
const GREP_FIELDS: &[&str] = &["title", "ref", "action", "detail", "acceptance", "files"];

pub(crate) fn dispatch(
    target: TasksTarget,
    count: bool,
    with: Vec<ShowPart>,
    query_args: QueryArgs,
    integrity: ReadIntegrityArgs,
) -> Result<()> {
    let path = store::resolve_store_path(target.slug.as_deref(), target.file.as_deref())?;
    if !with.is_empty() {
        let store = store::load(&path, &integrity)?;
        let rows = shown_rows(&store, &with, &query_args, output::opts())?;
        return print_shown(rows);
    }
    strict_read_check(&path, integrity.strict_read)?;
    let opts = read_integrity_opts(&integrity);
    let q = build_query(count, &query_args, output::opts())?;
    read_doc(&path, opts, |doc| {
        output::print_query_list(doc, ARRAY_ITEMS, &q)
    })
}

/// The store carries none of the legacy shortcut fields, so `--count` is the
/// only slot filled here; every other predicate arrives through `QueryArgs`.
fn build_query(count: bool, query_args: &QueryArgs, out: &OutputOpts) -> Result<Query> {
    let unset: Option<String> = None;
    let legacy = LegacyShortcuts {
        status: &unset,
        category: &unset,
        file: &unset,
        newer_than: &unset,
        count,
    };
    let mut input = query_args.to_query_input(&legacy, out);
    input.default_grep_fields = GREP_FIELDS;
    Query::from_query_input(&input)
}

/// The rows the predicates, `--sort-by` and `--offset` pick, each in the
/// `tasks show` shape for `with`. `--select` and `--limit` are left to the
/// printer, which shapes the shown rows rather than the stored ones.
fn shown_rows(
    store: &Store,
    with: &[ShowPart],
    query_args: &QueryArgs,
    out: &OutputOpts,
) -> Result<Vec<JsonValue>> {
    let unshaped = OutputOpts {
        select: None,
        limit: None,
        ..out.clone()
    };
    let q = build_query(false, query_args, &unshaped)?;
    let (picked, _) = query::run_counted(&schema::to_toml(store), ARRAY_ITEMS, &q)?;
    picked
        .as_array()
        .into_iter()
        .flatten()
        .map(|row| {
            let id = row["id"]
                .as_u64()
                .and_then(|id| u32::try_from(id).ok())
                .ok_or_else(|| anyhow!("a listed row carries no task id: {row}"))?;
            show::show(store, id, with)
        })
        .collect()
}

/// Prints the shown rows under every output option but the `--where*`
/// filters, which the query has already applied: a second pass over rows a
/// part left a filtered field out of would drop them all.
fn print_shown(rows: Vec<JsonValue>) -> Result<()> {
    let opts = OutputOpts {
        filters: Default::default(),
        ..output::opts().clone()
    };
    let emitted = output::emit(
        JsonValue::Array(rows),
        Shape::Rows(Rows::Top),
        Style::Pretty,
        &opts,
    )?;
    output::stdout_stream(|out| Ok(out.write_all(&emitted.stdout)?))?;
    if !opts.json_errors {
        emitted
            .warnings
            .iter()
            .chain(&emitted.notice)
            .for_each(crate::invocation::stderr_line);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::query;
    use crate::tasks::schema::{self, DEFAULT_HEADING_DEPTH, Effort, Status, Store, TaskRow};
    use clap::Parser;
    use serde_json::Value as JsonValue;
    use toml::Value as TomlValue;

    /// `QueryArgs` is a flattened `Args` bundle, not a `Parser`, so a throwaway
    /// wrapper gives the tests the real clap surface.
    #[derive(Parser)]
    struct QueryHarness {
        #[command(flatten)]
        q: QueryArgs,
    }

    fn query_args(args: &[&str]) -> QueryArgs {
        let mut argv = vec!["harness"];
        argv.extend_from_slice(args);
        QueryHarness::try_parse_from(argv).unwrap().q
    }

    fn row(id: u32, status: Status) -> TaskRow {
        TaskRow {
            id,
            r#ref: format!("task-{id}"),
            title: format!("Task {id}"),
            effort: Effort::S,
            status,
            checkpoint: "A".to_string(),
            phase: String::new(),
            phase_depth: 0,
            heading_depth: DEFAULT_HEADING_DEPTH,
            files: vec![format!("tomlctl/src/tasks/t{id}.rs")],
            needs: Vec::new(),
            coupling: Vec::new(),
            deps_note: String::new(),
            action: String::new(),
            detail: String::new(),
            acceptance: String::new(),
            agent: String::new(),
            commit: String::new(),
        }
    }

    /// Interleaved statuses, so a filtered pluck cannot accidentally agree with
    /// the unfiltered row order.
    fn doc() -> TomlValue {
        schema::to_toml(&Store {
            items: vec![
                row(1, Status::Done),
                row(2, Status::Pending),
                row(3, Status::InProgress),
                row(4, Status::Pending),
                row(5, Status::Pending),
            ],
            ..Store::default()
        })
    }

    fn run_with(args: &[&str], count: bool, out: &OutputOpts) -> JsonValue {
        let q = build_query(count, &query_args(args), out).expect("the query builds");
        query::run(&doc(), ARRAY_ITEMS, &q).expect("the query runs")
    }

    fn run(args: &[&str], count: bool) -> JsonValue {
        run_with(args, count, &OutputOpts::default())
    }

    #[test]
    fn a_filtered_pluck_returns_the_matching_ids_in_id_order() {
        let out = run(&["--where", "status=pending", "--pluck", "id"], false);
        assert_eq!(out, serde_json::json!([2, 4, 5]), "{out}");
    }

    #[test]
    fn count_returns_the_row_total() {
        let out = run(&[], true);
        assert_eq!(out, serde_json::json!({ "count": 5 }), "{out}");
    }

    #[test]
    fn the_whole_predicate_surface_reaches_task_rows() {
        let select = OutputOpts {
            select: Some(vec!["id".into(), "status".into()]),
            ..OutputOpts::default()
        };
        let out = run_with(&["--where-in", "id=2,3"], false, &select);
        assert_eq!(
            out,
            serde_json::json!([
                { "id": 2, "status": "pending" },
                { "id": 3, "status": "in-progress" },
            ]),
            "{out}"
        );
    }
}
