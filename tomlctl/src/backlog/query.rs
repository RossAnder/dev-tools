//! `backlog list`, `backlog show` and `backlog get` — the read paths over the
//! store.
//!
//! `list` narrows the `backlog` array by the filters in `Filters`, then
//! hands the narrowed array to the generic query engine, so the whole
//! `--where-*` / projection / aggregation surface still applies. Most are
//! here because no predicate family expresses them: `--live` is an OR over
//! statuses (`--where` only ANDs), `--tag` tests array membership,
//! `--area-prefix` matches on path-component boundaries (which
//! `--where-prefix` does not), `--touching` compares whole path components
//! against area and evidence, and `--has-evidence` reads the filesystem.
//!
//! Evidence is derived from the directory on every call. The store records
//! nothing about it, so a listing cannot be stale — and an absent directory
//! stays distinguishable from an empty one.

use std::collections::BTreeSet;
use std::path::Path;
use std::sync::LazyLock;

use anyhow::Result;
use serde_json::{Value as JsonValue, json};
use toml::Value as TomlValue;

use super::evidence;
use super::fields::FIELDS;
use super::normalise::{evidence_components, path_components};
use super::schema::{
    self, ARRAY_BACKLOG, ARRAY_COMPACTED, FIELD_AREA, FIELD_EVIDENCE, FIELD_FLOW, FIELD_ID,
    FIELD_KIND, FIELD_NEED, FIELD_RELATED, FIELD_STATUS, FIELD_SUMMARY, FIELD_TAGS,
    RELATION_FIELDS, STATUS_OPEN,
};
use crate::cli::{LegacyShortcuts, QueryArgs, ReadIntegrityArgs};
use crate::convert::toml_to_json;
use crate::errors::{ErrorKind, tagged_arg_err, tagged_err};
use crate::io::{items_array, relativise, relativise_under, repo_or_cwd_root};
use crate::output::{self, OutputOpts, print_one_or_rows};
use crate::query::Query;

const DIRECTION_OUT: &str = "out";
const DIRECTION_IN: &str = "in";

/// The fields `--grep` searches when no `--grep-field` is given.
static GREP_FIELDS: LazyLock<Vec<&'static str>> = LazyLock::new(|| {
    FIELDS
        .iter()
        .filter(|field| field.searched && field.is_live())
        .map(|field| field.name)
        .collect()
});

// One parameter per `BacklogOp::List` field, so the dispatch fan-out stays a
// mechanical destructure.
#[allow(clippy::too_many_arguments)]
pub(crate) fn dispatch_list(
    status: Option<String>,
    kind: Option<String>,
    tag: Vec<String>,
    open: bool,
    live: bool,
    area_prefix: Vec<String>,
    has_evidence: bool,
    touching: Vec<String>,
    need: Option<String>,
    unsorted: bool,
    flow: Option<String>,
    count: bool,
    query: QueryArgs,
    integrity: ReadIntegrityArgs,
) -> Result<()> {
    let root = repo_or_cwd_root()?;
    let touching = touching
        .iter()
        .map(|raw| settle_touching(&root, raw))
        .collect::<Result<Vec<_>>>()?;
    let doc = schema::read_store(&integrity)?;

    let filters = Filters {
        flow: flow.as_deref(),
        live,
        tags: &tag,
        area_prefixes: &area_prefix,
        has_evidence,
        touching: &touching,
        need: need.as_deref(),
        unsorted,
    };
    let narrowed = narrowed_doc(filter_backlog(items_array(&doc, ARRAY_BACKLOG), &filters)?);

    let q = build_query(&status, &kind, open, count, &query, output::opts())?;
    output::print_query_list(&narrowed, ARRAY_BACKLOG, &q)
}

/// An id named twice, in any spelling that resolves to the same row, prints
/// once at its first position; a single distinct id prints one object.
pub(crate) fn dispatch_show(ids: &[String], integrity: ReadIntegrityArgs) -> Result<()> {
    let doc = schema::read_store(&integrity)?;
    print_one_or_rows(
        resolve_distinct(&doc, ids)?
            .iter()
            .map(|id| build_show_resolved(&doc, id))
            .collect::<Result<Vec<_>>>()?,
    )
}

/// `show`'s id contract, printing each stored row bare.
pub(crate) fn dispatch_get(ids: &[String], integrity: ReadIntegrityArgs) -> Result<()> {
    let doc = schema::read_store(&integrity)?;
    print_one_or_rows(build_get(&doc, ids)?)
}

fn build_get(doc: &TomlValue, ids: &[String]) -> Result<Vec<JsonValue>> {
    resolve_distinct(doc, ids)?
        .iter()
        .map(|id| stored_row(doc, id).map(toml_to_json))
        .collect()
}

/// Every id is resolved before any row is built, so an unknown id fails the
/// call without partial output.
fn resolve_distinct(doc: &TomlValue, ids: &[String]) -> Result<Vec<String>> {
    let resolved = ids
        .iter()
        .map(|id| evidence::resolve_id(doc, id))
        .collect::<Result<Vec<_>>>()?;
    let mut seen = BTreeSet::new();
    Ok(resolved
        .into_iter()
        .filter(|id| seen.insert(id.clone()))
        .collect())
}

/// Filters applied before the query engine sees the array.
struct Filters<'a> {
    /// Exact match on the row's `flow`; `None` applies no flow filter.
    flow: Option<&'a str>,
    live: bool,
    tags: &'a [String],
    /// Kept when the area matches any; empty applies no area filter.
    area_prefixes: &'a [String],
    has_evidence: bool,
    /// Kept when the row's area or evidence is, contains or lies under any
    /// path; empty applies no filter.
    touching: &'a [String],
    /// Exact match on the row's `need`.
    need: Option<&'a str>,
    /// Keep only rows with no `need`.
    unsorted: bool,
}

fn filter_backlog(items: &[TomlValue], f: &Filters<'_>) -> Result<Vec<TomlValue>> {
    let mut kept = Vec::new();
    for item in items {
        if f.live && !schema::is_live(row_str(item, FIELD_STATUS).unwrap_or_default()) {
            continue;
        }
        if f.flow
            .is_some_and(|slug| row_str(item, FIELD_FLOW) != Some(slug))
        {
            continue;
        }
        if !f.tags.iter().all(|t| has_tag(item, t)) {
            continue;
        }
        if !f.area_prefixes.is_empty() {
            let area = row_str(item, FIELD_AREA).unwrap_or_default();
            if !f.area_prefixes.iter().any(|p| area_matches(area, p)) {
                continue;
            }
        }
        if !f.touching.is_empty() && !f.touching.iter().any(|path| touches(item, path)) {
            continue;
        }
        let need = row_str(item, FIELD_NEED).filter(|n| !n.is_empty());
        if f.need.is_some_and(|wanted| need != Some(wanted)) || (f.unsorted && need.is_some()) {
            continue;
        }
        if f.has_evidence
            && !evidence_files(row_str(item, FIELD_ID).unwrap_or_default())?
                .is_some_and(|files| !files.is_empty())
        {
            continue;
        }
        kept.push(item.clone());
    }
    Ok(kept)
}

/// `lumina/server` selects `lumina/server/pty/x.rs` and `lumina/server`
/// itself, never `lumina/server-extras/y.rs`. An empty prefix selects
/// everything.
fn area_matches(area: &str, prefix: &str) -> bool {
    path_components(area).starts_with(&path_components(prefix))
}

/// A `--touching` value as a path comparable with the stored repo-relative
/// ones. One that can name nothing stored is refused, because the empty
/// listing it would give reads as "nothing is known here".
fn settle_touching(root: &Path, raw: &str) -> Result<String> {
    let refuse = |why: &str| {
        tagged_arg_err(
            ErrorKind::Validation,
            "touching",
            format!("`--touching {raw}` {why}; a repo-relative path is expected"),
        )
    };
    if path_components(raw).iter().any(|part| part == "..") {
        return Err(refuse("holds `..`"));
    }
    let path = Path::new(raw);
    let settled = if path.is_absolute() {
        relativise_under(root, path).ok_or_else(|| refuse("is outside the repo"))?
    } else {
        raw.to_owned()
    };
    if path_components(&settled).is_empty() {
        return Err(refuse("names no path inside the repo"));
    }
    Ok(settled)
}

/// Whether the row's area, or a file its evidence names, is, contains or lies
/// under `path`, comparing whole components. An empty area names nothing.
fn touches(item: &TomlValue, path: &str) -> bool {
    let probe = path_components(path);
    let evidence = item
        .get(FIELD_EVIDENCE)
        .and_then(TomlValue::as_array)
        .into_iter()
        .flatten()
        .filter_map(TomlValue::as_str)
        .map(evidence_components);
    let area = path_components(row_str(item, FIELD_AREA).unwrap_or_default());
    std::iter::once(area).chain(evidence).any(|own| {
        !own.is_empty() && !probe.is_empty() && own.iter().zip(&probe).all(|(a, b)| a == b)
    })
}

fn has_tag(item: &TomlValue, tag: &str) -> bool {
    item.get(FIELD_TAGS)
        .and_then(TomlValue::as_array)
        .is_some_and(|tags| tags.iter().any(|t| t.as_str() == Some(tag)))
}

/// `--status` and `--open` both land on the legacy `status` slot's equality
/// predicate; `--kind` rides the same `--where` family. Passing `--open`
/// alongside a contradictory `--status` ANDs the two, as every other filter
/// pair does, and yields nothing.
fn build_query(
    status: &Option<String>,
    kind: &Option<String>,
    open: bool,
    count: bool,
    query: &QueryArgs,
    out: &OutputOpts,
) -> Result<Query> {
    let unset: Option<String> = None;
    let legacy = LegacyShortcuts {
        status,
        category: &unset,
        file: &unset,
        count,
    };
    let mut input = query.to_query_input(&legacy, out);
    input.default_grep_fields = &GREP_FIELDS;
    if open {
        input
            .filters
            .where_eq
            .push(format!("{FIELD_STATUS}={STATUS_OPEN}"));
    }
    if let Some(k) = kind {
        input.filters.where_eq.push(format!("{FIELD_KIND}={k}"));
    }
    Query::from_query_input(&input)
}

fn narrowed_doc(items: Vec<TomlValue>) -> TomlValue {
    let mut table = toml::map::Map::new();
    table.insert(ARRAY_BACKLOG.to_string(), TomlValue::Array(items));
    TomlValue::Table(table)
}

#[cfg(test)]
fn build_show(doc: &TomlValue, id: &str) -> Result<JsonValue> {
    build_show_resolved(doc, &evidence::resolve_id(doc, id)?)
}

fn stored_row<'a>(doc: &'a TomlValue, resolved: &str) -> Result<&'a TomlValue> {
    stored_rows(doc)
        .find(|r| row_str(r, FIELD_ID) == Some(resolved))
        .ok_or_else(|| {
            tagged_err(
                ErrorKind::NotFound,
                schema::backlog_path().ok(),
                format!("no backlog item with id \"{resolved}\""),
            )
        })
}

fn build_show_resolved(doc: &TomlValue, resolved: &str) -> Result<JsonValue> {
    let row = stored_row(doc, resolved)?;
    let resolved = resolved.to_string();

    let mut edges: BTreeSet<(String, &'static str, &'static str)> = BTreeSet::new();
    for &relation in RELATION_FIELDS {
        for peer in relation_targets(row, relation) {
            if peer != resolved {
                edges.insert((peer, relation, DIRECTION_OUT));
            }
        }
    }
    for other in stored_rows(doc) {
        let Some(other_id) = row_str(other, FIELD_ID) else {
            continue;
        };
        if other_id == resolved {
            continue;
        }
        for &relation in RELATION_FIELDS {
            if relation_targets(other, relation).contains(&resolved) {
                edges.insert((other_id.to_string(), relation, DIRECTION_IN));
            }
        }
    }

    let mut neighbours = Vec::with_capacity(edges.len());
    for (peer_id, relation, direction) in edges {
        let peer = stored_rows(doc).find(|r| row_str(r, FIELD_ID) == Some(peer_id.as_str()));
        neighbours.push(json!({
            "id": peer_id,
            "relation": relation,
            "direction": direction,
            "summary": optional_str(peer.and_then(|p| row_str(p, FIELD_SUMMARY))),
            "status": optional_str(peer.and_then(|p| row_str(p, FIELD_STATUS))),
            "evidence": evidence_shape(&peer_id)?,
        }));
    }

    Ok(json!({
        "item": toml_to_json(row),
        "evidence": evidence_shape(&resolved)?,
        "neighbours": neighbours,
    }))
}

/// `null` when the directory is absent, `files: []` when only the marker is
/// there, one entry per file otherwise.
fn evidence_shape(id: &str) -> Result<JsonValue> {
    let Some(files) = evidence_files(id)? else {
        return Ok(JsonValue::Null);
    };
    let dir = evidence::dir_for(id)?;
    Ok(json!({
        "dir": relativise(&repo_or_cwd_root()?, &dir),
        "files": files
            .into_iter()
            .map(|(name, bytes)| json!({ "name": name, "bytes": bytes }))
            .collect::<Vec<_>>(),
    }))
}

fn evidence_files(id: &str) -> Result<Option<Vec<(String, u64)>>> {
    // An id that is not a single path component can own no directory, so it
    // reads as absent rather than as an error — one hand-edited row must not
    // fail the whole listing.
    let Ok(dir) = evidence::dir_for(id) else {
        return Ok(None);
    };
    evidence::list_dir(&dir)
}

fn relation_targets(row: &TomlValue, relation: &str) -> Vec<String> {
    if relation == FIELD_RELATED {
        return row
            .get(FIELD_RELATED)
            .and_then(TomlValue::as_array)
            .map(|a| {
                a.iter()
                    .filter_map(TomlValue::as_str)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .collect()
            })
            .unwrap_or_default();
    }
    row_str(row, relation)
        .filter(|s| !s.is_empty())
        .map(|s| vec![s.to_string()])
        .unwrap_or_default()
}

fn stored_rows(doc: &TomlValue) -> impl Iterator<Item = &TomlValue> {
    items_array(doc, ARRAY_BACKLOG)
        .iter()
        .chain(items_array(doc, ARRAY_COMPACTED).iter())
}

fn row_str<'a>(row: &'a TomlValue, field: &str) -> Option<&'a str> {
    row.get(field).and_then(TomlValue::as_str)
}

fn optional_str(s: Option<&str>) -> JsonValue {
    s.map_or(JsonValue::Null, |s| JsonValue::String(s.to_string()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::with_root;
    use clap::Parser;
    use std::fs;
    use std::path::PathBuf;

    /// `QueryArgs` is a flattened `Args` bundle, not a `Parser`, so a
    /// throwaway wrapper gives the tests the real clap surface instead of a
    /// 26-field hand-built literal.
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

    /// `super::build_query` with no global output options set.
    fn build_query(
        status: &Option<String>,
        kind: &Option<String>,
        open: bool,
        count: bool,
        query: &QueryArgs,
    ) -> Result<Query> {
        super::build_query(status, kind, open, count, query, &OutputOpts::default())
    }

    fn doc(s: &str) -> TomlValue {
        toml::from_str(s).unwrap()
    }

    fn evidence_dir(root: &Path, id: &str) -> PathBuf {
        let dir = root.join(".claude").join("backlog-evidence").join(id);
        fs::create_dir_all(&dir).unwrap();
        fs::write(dir.join(evidence::MARKER_NAME), "marker").unwrap();
        dir
    }

    fn ids(items: &[TomlValue]) -> Vec<&str> {
        items.iter().filter_map(|i| row_str(i, FIELD_ID)).collect()
    }

    fn kind_of(err: &anyhow::Error) -> &'static str {
        err.downcast_ref::<crate::errors::TaggedError>()
            .map_or("other", |tagged| tagged.kind.as_str())
    }

    const AREAS: &str = r#"
[[backlog]]
id = "B-1"
summary = "under the server tree"
status = "open"
area = "lumina/server/pty/x.rs"

[[backlog]]
id = "B-2"
summary = "a different subtree"
status = "open"
area = "lumina/web/y.ts"

[[backlog]]
id = "B-3"
summary = "sibling sharing a textual prefix"
status = "open"
area = "lumina/server-extras/z.rs"

[[backlog]]
id = "B-4"
summary = "the prefix directory itself"
status = "open"
area = "lumina/server"

[[backlog]]
id = "B-5"
summary = "no area at all"
status = "open"
"#;

    #[test]
    fn area_prefix_matches_on_component_boundaries() {
        let d = doc(AREAS);
        let f = Filters {
            flow: None,
            live: false,
            tags: &[],
            area_prefixes: &[String::from("lumina/server")],
            has_evidence: false,
            touching: &[],
            need: None,
            unsorted: false,
        };
        let kept = filter_backlog(items_array(&d, ARRAY_BACKLOG), &f).unwrap();
        assert_eq!(ids(&kept), ["B-1", "B-4"]);
    }

    #[test]
    fn repeated_area_prefixes_or_across_repeats() {
        let d = doc(AREAS);
        let both = [String::from("lumina/server"), String::from("lumina/web")];
        let f = Filters {
            flow: None,
            live: false,
            tags: &[],
            area_prefixes: &both,
            has_evidence: false,
            touching: &[],
            need: None,
            unsorted: false,
        };
        let kept = filter_backlog(items_array(&d, ARRAY_BACKLOG), &f).unwrap();
        assert_eq!(ids(&kept), ["B-1", "B-2", "B-4"]);
    }

    #[test]
    fn area_prefix_boundary_cases_are_pinned() {
        assert!(area_matches("lumina/server/pty/x.rs", "lumina/server"));
        assert!(area_matches("lumina/server", "lumina/server"));
        assert!(area_matches("lumina/server/pty/x.rs", "lumina/server/"));
        assert!(!area_matches("lumina/server-extras/z.rs", "lumina/server"));
        assert!(!area_matches("lumina/web/y.ts", "lumina/server"));
        assert!(!area_matches("", "lumina/server"));
        assert!(area_matches("lumina/web/y.ts", ""));
        // A Windows-authored `area` still resolves against a repo prefix.
        assert!(area_matches("lumina\\server\\pty\\x.rs", "lumina/server"));
        assert!(area_matches("./lumina/server/pty/", "lumina/server"));
        assert!(area_matches("lumina/server/pty", "./lumina/server"));
        assert!(!area_matches("./lumina/server-extras", "./lumina/server"));
    }

    const TAGGED: &str = r#"
[[backlog]]
id = "B-1"
summary = "carries both"
status = "open"
tags = ["ci", "windows", "flake"]

[[backlog]]
id = "B-2"
summary = "carries only one"
status = "open"
tags = ["ci"]

[[backlog]]
id = "B-3"
summary = "carries neither"
status = "open"
tags = ["macos"]

[[backlog]]
id = "B-4"
summary = "carries no tags field"
status = "open"
"#;

    #[test]
    fn repeated_tags_and_across_repeats() {
        let d = doc(TAGGED);
        let both = [String::from("ci"), String::from("windows")];
        let f = Filters {
            flow: None,
            live: false,
            tags: &both,
            area_prefixes: &[],
            has_evidence: false,
            touching: &[],
            need: None,
            unsorted: false,
        };
        let kept = filter_backlog(items_array(&d, ARRAY_BACKLOG), &f).unwrap();
        assert_eq!(ids(&kept), ["B-1"]);

        let one = [String::from("ci")];
        let f = Filters {
            flow: None,
            live: false,
            tags: &one,
            area_prefixes: &[],
            has_evidence: false,
            touching: &[],
            need: None,
            unsorted: false,
        };
        let kept = filter_backlog(items_array(&d, ARRAY_BACKLOG), &f).unwrap();
        assert_eq!(ids(&kept), ["B-1", "B-2"]);
    }

    const STATUSES: &str = r#"
[[backlog]]
id = "B-1"
summary = "still open"
status = "open"
kind = "defect"

[[backlog]]
id = "B-2"
summary = "already dealt with"
status = "resolved"
kind = "defect"
resolved = 2026-09-01
resolution = "fixed upstream"

[[backlog]]
id = "B-3"
summary = "open but another kind"
status = "open"
kind = "debt"
"#;

    fn run_ids(d: &TomlValue, q: &Query) -> Vec<String> {
        crate::query::run(d, ARRAY_BACKLOG, q)
            .unwrap()
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v[FIELD_ID].as_str().unwrap().to_string())
            .collect()
    }

    #[test]
    fn open_shorthand_excludes_a_resolved_item() {
        let d = doc(STATUSES);
        let q = build_query(&None, &None, true, false, &query_args(&[])).unwrap();
        assert_eq!(run_ids(&d, &q), ["B-1", "B-3"]);
    }

    #[test]
    fn status_and_kind_reach_the_predicate_surface() {
        let d = doc(STATUSES);
        let q = build_query(
            &Some("resolved".into()),
            &None,
            false,
            false,
            &query_args(&[]),
        )
        .unwrap();
        assert_eq!(run_ids(&d, &q), ["B-2"]);

        let q = build_query(&None, &Some("defect".into()), true, false, &query_args(&[])).unwrap();
        assert_eq!(run_ids(&d, &q), ["B-1"]);
    }

    #[test]
    fn the_generic_query_surface_still_applies() {
        let d = doc(STATUSES);
        let limit = OutputOpts {
            limit: Some(1),
            ..OutputOpts::default()
        };
        let q = super::build_query(&None, &None, true, false, &query_args(&[]), &limit).unwrap();
        assert_eq!(run_ids(&d, &q), ["B-1"]);

        let q = build_query(
            &None,
            &None,
            false,
            false,
            &query_args(&["--count-by", "status"]),
        )
        .unwrap();
        let out = crate::query::run(&d, ARRAY_BACKLOG, &q).unwrap();
        assert_eq!(out["open"], json!(2));
        assert_eq!(out["resolved"], json!(1));
    }

    #[test]
    fn count_reaches_the_aggregation_shape() {
        let d = doc(STATUSES);
        let q = build_query(&None, &None, true, true, &query_args(&[])).unwrap();
        assert_eq!(
            crate::query::run(&d, ARRAY_BACKLOG, &q).unwrap(),
            json!({ "count": 2 })
        );

        let q = build_query(&None, &None, true, false, &query_args(&[])).unwrap();
        assert!(
            crate::query::run(&d, ARRAY_BACKLOG, &q).unwrap().is_array(),
            "without --count the same filters still list rows"
        );
    }

    const LIFECYCLE: &str = r#"
[[backlog]]
id = "B-1"
summary = "untriaged"
status = "open"

[[backlog]]
id = "B-2"
summary = "claimed by a flow"
status = "promoted"
promoted = 2026-09-01
promoted_to = "some-flow"

[[backlog]]
id = "B-3"
summary = "not worth doing"
status = "dismissed"
dismissed = 2026-09-01
dismiss_reason = "wontfix"

[[backlog]]
id = "B-4"
summary = "done"
status = "resolved"
resolved = 2026-09-01
resolution = "fixed"
"#;

    #[test]
    fn list_flow_filter_keeps_only_that_flows_rows() {
        let d = doc(r#"
[[backlog]]
id = "B-1"
summary = "a"
status = "open"
flow = "alpha"

[[backlog]]
id = "B-2"
summary = "b"
status = "open"
flow = "alpha-two"

[[backlog]]
id = "B-3"
summary = "c"
status = "open"
"#);
        let f = Filters {
            flow: Some("alpha"),
            live: false,
            tags: &[],
            area_prefixes: &[],
            has_evidence: false,
            touching: &[],
            need: None,
            unsorted: false,
        };
        let kept = filter_backlog(items_array(&d, ARRAY_BACKLOG), &f).unwrap();
        assert_eq!(ids(&kept), ["B-1"]);
    }

    #[test]
    fn live_keeps_open_and_promoted_rows() {
        let d = doc(LIFECYCLE);
        let f = Filters {
            flow: None,
            live: true,
            tags: &[],
            area_prefixes: &[],
            has_evidence: false,
            touching: &[],
            need: None,
            unsorted: false,
        };
        let kept = filter_backlog(items_array(&d, ARRAY_BACKLOG), &f).unwrap();
        assert_eq!(ids(&kept), ["B-1", "B-2"]);
    }

    fn parse_list(args: &[&str]) -> Result<crate::cli::Cli, clap::Error> {
        let mut argv = vec!["tomlctl", "backlog", "list"];
        argv.extend_from_slice(args);
        crate::test_support::on_cli_stack(|| crate::cli::Cli::try_parse_from(argv))
    }

    #[test]
    fn live_parses_alone_and_conflicts_with_the_status_filters() {
        assert!(parse_list(&["--live"]).is_ok());
        for other in [&["--open"][..], &["--status", "open"][..]] {
            let mut args = vec!["--live"];
            args.extend_from_slice(other);
            // `Cli` is not `Debug`, so `unwrap_err` is unavailable here.
            let Err(err) = parse_list(&args) else {
                panic!("--live with {other:?} must not parse");
            };
            assert_eq!(err.kind(), clap::error::ErrorKind::ArgumentConflict);
        }
    }

    const RELATED: &str = r#"
[[backlog]]
id = "B-1"
summary = "the subject"
status = "open"
related = ["B-3"]

[[backlog]]
id = "B-2"
summary = "peer that points at the subject"
status = "open"
related = ["B-1"]

[[backlog]]
id = "B-3"
summary = "peer the subject points at"
status = "open"

[[backlog]]
id = "B-4"
summary = "peer that supersedes the subject"
status = "open"
supersedes = "B-1"

[[compacted]]
id = "B-5"
summary = "aged-out duplicate of the subject"
status = "dismissed"
duplicate_of = "B-1"
"#;

    fn neighbour_keys(out: &JsonValue) -> Vec<(String, String, String)> {
        out["neighbours"]
            .as_array()
            .unwrap()
            .iter()
            .map(|n| {
                (
                    n["id"].as_str().unwrap().to_string(),
                    n["relation"].as_str().unwrap().to_string(),
                    n["direction"].as_str().unwrap().to_string(),
                )
            })
            .collect()
    }

    #[test]
    fn show_reports_both_edge_directions() {
        let out = with_root(|_| build_show(&doc(RELATED), "B-1").unwrap());
        assert_eq!(out["item"][FIELD_ID], json!("B-1"));
        assert_eq!(
            neighbour_keys(&out),
            [
                ("B-2".into(), "related".into(), "in".into()),
                ("B-3".into(), "related".into(), "out".into()),
                ("B-4".into(), "supersedes".into(), "in".into()),
                ("B-5".into(), "duplicate_of".into(), "in".into()),
            ]
        );
        let inbound = &out["neighbours"][0];
        assert_eq!(inbound["summary"], json!("peer that points at the subject"));
        assert_eq!(inbound["status"], json!("open"));
    }

    #[test]
    fn show_resolves_a_compacted_row_and_its_reverse_edge() {
        let out = with_root(|_| build_show(&doc(RELATED), "B-5").unwrap());
        assert_eq!(out["item"][FIELD_ID], json!("B-5"));
        assert_eq!(
            neighbour_keys(&out),
            [("B-1".into(), "duplicate_of".into(), "out".into())]
        );
    }

    #[test]
    fn show_errors_not_found_on_an_unknown_id() {
        let err = with_root(|_| build_show(&doc(RELATED), "B-deadbeef").unwrap_err());
        assert_eq!(kind_of(&err), "not_found");
        assert!(format!("{err:#}").contains("B-deadbeef"));
    }

    #[test]
    fn show_reads_the_three_evidence_shapes_from_the_directory() {
        let out = with_root(|root| {
            evidence_dir(root, "B-2");
            let dir = evidence_dir(root, "B-3");
            fs::write(dir.join("trace.har"), b"12345").unwrap();
            fs::write(dir.join("shot.png"), b"1234").unwrap();
            build_show(&doc(RELATED), "B-1").unwrap()
        });

        // The subject has no directory at all.
        assert_eq!(out["evidence"], JsonValue::Null);

        let marker_only = &out["neighbours"][0]["evidence"];
        assert_eq!(marker_only["dir"], json!(".claude/backlog-evidence/B-2"));
        assert_eq!(marker_only["files"], json!([]));

        let populated = &out["neighbours"][1]["evidence"];
        assert_eq!(
            populated["files"],
            json!([
                { "name": "shot.png", "bytes": 4 },
                { "name": "trace.har", "bytes": 5 },
            ])
        );
    }

    #[test]
    fn has_evidence_keeps_only_populated_directories() {
        let kept = with_root(|root| {
            evidence_dir(root, "B-2");
            let dir = evidence_dir(root, "B-3");
            fs::write(dir.join("shot.png"), b"1234").unwrap();
            let d = doc(RELATED);
            let f = Filters {
                flow: None,
                live: false,
                tags: &[],
                area_prefixes: &[],
                has_evidence: true,
                touching: &[],
                need: None,
                unsorted: false,
            };
            filter_backlog(items_array(&d, ARRAY_BACKLOG), &f).unwrap()
        });
        assert_eq!(ids(&kept), ["B-3"]);
    }

    #[test]
    fn a_missing_store_lists_empty() {
        with_root(|_| {
            let d = schema::read_store(&ReadIntegrityArgs {
                verify_integrity: false,
                strict_read: false,
            })
            .unwrap();
            assert!(items_array(&d, ARRAY_BACKLOG).is_empty());
            let q = build_query(&None, &None, true, false, &query_args(&[])).unwrap();
            assert_eq!(crate::query::run(&d, ARRAY_BACKLOG, &q).unwrap(), json!([]));
        });
    }
}
