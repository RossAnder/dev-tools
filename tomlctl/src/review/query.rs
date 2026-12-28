//! `review list` and `review show` — store reads through role projections.
//!
//! Every row is projected by [`fields::project`]; this module only selects
//! rows, builds each projection's context and adds what a role needs beside
//! the row: a finder's cell assignment (catalogue paths, pack, baselines),
//! the method's worked-example paths for the agent roles, the rule-outs other
//! cells recorded at a finding's place for the verifier and the audit, the
//! audit's cited lines, and the backlog's `backlog add` object.

use std::collections::HashMap;
use std::path::Path;

use anyhow::Result;
use clap::Args;
use globset::{GlobBuilder, GlobMatcher};
use serde_json::{Map, Value as JsonValue, json};

use super::add::str_of;
use super::bounds;
use super::catalogue::{self, Catalogue, EntryType, run_catalogue};
use super::fields::{
    self, FIELDS, Family, FindingStatus, Kind, ProjectCtx, Record, Role, Route, Ty,
};
use super::invalid;
use super::matching::rule_outs_at;
use super::store::{self, Cell, Finding, Row, Run, Store, Target, View};
use crate::cli::{ItemIds, ReadIntegrityArgs, ReviewStore, ids_help};
use crate::convert::toml_to_json;
use crate::errors::{ErrorKind, tagged_err};
use crate::io::{relativise, repo_or_cwd_root, slashed_display};
use crate::output::{Rows, print_report};

#[derive(Args)]
pub(crate) struct ReviewListArgs {
    #[command(flatten)]
    pub(crate) store: ReviewStore,
    #[arg(long = "kind", value_name = "KIND", help = "defect|cleanup|advisory")]
    pub(crate) kind: Option<String>,
    #[arg(long = "lens", value_name = "LENS", help = "Lens id or `probe:<slug>`")]
    pub(crate) lens: Option<String>,
    #[arg(long = "run", value_name = "RUN")]
    pub(crate) run: Option<String>,
    #[arg(long = "cell", value_name = "CELL")]
    pub(crate) cell: Option<String>,
    #[arg(
        long = "status",
        value_name = "STATUS",
        help = "unverified|superseded|open|refuted|merged|parked|dismissed|deferred|backlogged|converted|resolved|scheduled (default: every status except superseded)"
    )]
    pub(crate) status: Option<String>,
    #[arg(
        long = "route",
        value_name = "ROUTE",
        help = "verifier|panel|checker|none"
    )]
    pub(crate) route: Option<String>,
    #[arg(
        long = "blocked-on",
        value_name = "BLOCK",
        help = "decision|evidence|measurement|alternatives|design, `any` for every blocked finding, `none` for fixable and advisory ones"
    )]
    pub(crate) blocked_on: Option<String>,
    #[arg(
        long = "in",
        value_name = "GLOB",
        help = "Keep findings whose file matches GLOB"
    )]
    pub(crate) in_glob: Option<String>,
    #[arg(
        long = "for",
        value_name = "ROLE",
        help = "finder|verifier|checker|implementer|orchestrator|audit|backlog|report (default: orchestrator)"
    )]
    pub(crate) for_role: Option<String>,
    #[arg(
        long = "count",
        conflicts_with = "count_by",
        help = "Print only the number of rows, as {\"count\": N}"
    )]
    pub(crate) count: bool,
    #[arg(
        long = "count-by",
        value_name = "FIELD",
        help = "Print the number of rows per value of FIELD"
    )]
    pub(crate) count_by: Option<String>,
    #[command(flatten)]
    pub(crate) integrity: ReadIntegrityArgs,
}

#[derive(Args)]
#[command(mut_args(ids_help("Finding (F<n>) or cell (C<n>) ids, comma- or space-separated")))]
pub(crate) struct ReviewShowArgs {
    #[command(flatten)]
    pub(crate) ids: ItemIds,
    #[command(flatten)]
    pub(crate) store: ReviewStore,
    #[arg(
        long = "for",
        value_name = "ROLE",
        help = "finder|verifier|checker|implementer|orchestrator|audit|backlog|report"
    )]
    pub(crate) for_role: String,
    #[arg(
        long = "count",
        conflicts_with = "count_by",
        help = "Print only the number of rows, as {\"count\": N}"
    )]
    pub(crate) count: bool,
    #[arg(
        long = "count-by",
        value_name = "FIELD",
        help = "Print the number of rows per value of FIELD"
    )]
    pub(crate) count_by: Option<String>,
    #[command(flatten)]
    pub(crate) integrity: ReadIntegrityArgs,
}

impl super::Verb for ReviewListArgs {
    fn run(self) -> Result<()> {
        list(&super::store_target(&self.store)?, self)
    }
}

impl super::Verb for ReviewShowArgs {
    fn run(self) -> Result<()> {
        show(&super::store_target(&self.store)?, self)
    }
}

/// What `review list --blocked-on` accepts: each block, `any` and `none`.
pub(crate) const BLOCKED_ON_FILTERS: &[&str] = &[
    "decision",
    "evidence",
    "measurement",
    "alternatives",
    "design",
    "any",
    "none",
];

/// Lines shown either side of a cited line in the audit projection.
const EXCERPT_CONTEXT: usize = 5;
/// The most lines one cited range is expanded to.
const EXCERPT_MAX_LINES: usize = 60;
/// The method skill's worked examples, under its `references/` directory.
const METHOD_REFERENCES: &[(&str, &str)] = &[
    ("finding-kinds", "finding-kinds.md"),
    ("verifying", "verifying.md"),
    ("plan-records", "plan-records.md"),
];

pub(crate) fn list(target: &Target, args: ReviewListArgs) -> Result<()> {
    let role = parse_role(args.for_role.as_deref().unwrap_or("orchestrator"))?;
    check_value("--kind", args.kind.as_deref(), Kind::VALUES)?;
    check_value("--status", args.status.as_deref(), fields::FINDING_STATUSES)?;
    check_value("--route", args.route.as_deref(), Route::VALUES)?;
    check_value(
        "--blocked-on",
        args.blocked_on.as_deref(),
        BLOCKED_ON_FILTERS,
    )?;
    let within = args.in_glob.as_deref().map(Within::new).transpose()?;
    refuse_unprinted(
        "review list",
        role,
        args.count,
        args.count_by.as_deref(),
        false,
    )?;

    let stored = store::load(&target.path, &args.integrity)?;
    let view = View::new(&stored);
    let root = repo_or_cwd_root()?;
    let mut rows = Vec::new();
    for (index, finding) in stored.findings.iter().enumerate() {
        let keep = match args.status.as_deref() {
            Some(status) => finding.status().as_str() == status,
            None => finding.status() != FindingStatus::Superseded,
        } && args
            .kind
            .as_deref()
            .is_none_or(|k| finding.kind.as_str() == k)
            && args.lens.as_deref().is_none_or(|l| finding.lens == l)
            && args.run.as_deref().is_none_or(|r| finding.run == r)
            && args.cell.as_deref().is_none_or(|c| finding.cell == c)
            && args
                .route
                .as_deref()
                .is_none_or(|r| finding.route.unwrap_or(Route::Unrouted).as_str() == r)
            && args.blocked_on.as_deref().is_none_or(|wanted| {
                let blocked = fields::blocked_on(finding);
                match wanted {
                    "any" => blocked.is_some(),
                    "none" => blocked.is_none(),
                    value => blocked.is_some_and(|b| b.as_str() == value),
                }
            })
            && within.as_ref().is_none_or(|w| w.matches(&finding.file));
        if keep {
            rows.push(JsonValue::Object(finding_row(
                &view, &stored, role, index, &root,
            )));
        }
    }
    if args.count || args.count_by.is_some() {
        filter_rows(&mut rows)?;
        if let Some(shape) = aggregate(&rows, args.count, args.count_by.as_deref()) {
            return print_aggregate(shape);
        }
    }
    let mut report = Map::new();
    report.insert("for".into(), json!(role.as_str()));
    report.insert("count".into(), json!(rows.len()));
    if let Some(refs) = references(role) {
        report.insert("references".into(), refs);
    }
    report.insert("findings".into(), JsonValue::Array(rows));
    print_report(JsonValue::Object(report), Rows::Field("findings"))
}

pub(crate) fn show(target: &Target, args: ReviewShowArgs) -> Result<()> {
    let role = parse_role(&args.for_role)?;
    let stored = store::load(&target.path, &args.integrity)?;
    let root = repo_or_cwd_root()?;

    let ids = args.ids.into_ids();
    let missing: Vec<&str> = ids
        .iter()
        .map(|id| id.trim())
        .filter(|id| {
            !stored.findings.iter().any(|f| f.id == *id)
                && !stored.cells.iter().any(|c| c.id == *id)
        })
        .collect();
    if !missing.is_empty() {
        return Err(tagged_err(
            ErrorKind::NotFound,
            Some(target.path.clone()),
            format!(
                "review show: no finding or cell {} in this store",
                missing.join(", ")
            ),
        ));
    }
    let asks_cell = ids
        .iter()
        .any(|id| stored.cells.iter().any(|c| c.id == id.trim()));
    if asks_cell && !role_sees(role, Record::Cell) {
        return Err(invalid(format!(
            "review show: a cell has no {} projection; use --for finder, orchestrator or report",
            role.as_str()
        )));
    }
    let asks_finding = ids
        .iter()
        .any(|id| stored.findings.iter().any(|f| f.id == id.trim()));
    if asks_finding {
        refuse_unprinted(
            "review show",
            role,
            args.count,
            args.count_by.as_deref(),
            asks_cell,
        )?;
    }

    let view = View::new(&stored);
    let mut catalogues: HashMap<String, Catalogue> = HashMap::new();
    let mut items = Vec::new();
    for id in ids.iter().map(|id| id.trim()) {
        if let Some(index) = stored.findings.iter().position(|f| f.id == id) {
            items.push(JsonValue::Object(finding_row(
                &view, &stored, role, index, &root,
            )));
            continue;
        }
        let index = stored
            .cells
            .iter()
            .position(|c| c.id == id)
            .expect("every id was checked against the store");
        let mut row = fields::project(role, Record::Cell, view.cell(index), &ProjectCtx::default());
        if role == Role::Finder {
            let cell = &stored.cells[index];
            let run = stored
                .runs
                .iter()
                .find(|r| r.id == cell.run)
                .ok_or_else(|| {
                    invalid(format!(
                        "review show: cell {} names run {}, which is not in this store",
                        cell.id, cell.run
                    ))
                })?;
            assignment(&mut row, cell, run, target, &root, &mut catalogues)?;
        }
        items.push(JsonValue::Object(row));
    }

    if args.count || args.count_by.is_some() {
        filter_rows(&mut items)?;
        if let Some(shape) = aggregate(&items, args.count, args.count_by.as_deref()) {
            return print_aggregate(shape);
        }
    }
    let mut report = Map::new();
    report.insert("for".into(), json!(role.as_str()));
    if let Some(refs) = references(role) {
        report.insert("references".into(), refs);
    }
    report.insert("items".into(), JsonValue::Array(items));
    print_report(JsonValue::Object(report), Rows::Field("items"))
}

/// Applies the global `--where*` filters to the rows an aggregation counts.
fn filter_rows(rows: &mut Vec<JsonValue>) -> Result<()> {
    crate::query::json_rows::filter(rows, &crate::output::opts().filters.predicates()?)
}

/// Prints an aggregation object; the filters were applied to its rows, so
/// the output path must not filter the object again.
fn print_aggregate(shape: JsonValue) -> Result<()> {
    crate::output::print_query(shape, crate::output::opts().lines, None, false)
}

/// `--count` and `--count-by` replace the report with the aggregation over
/// the projected rows, the shapes `items list` prints.
fn aggregate(rows: &[JsonValue], count: bool, count_by: Option<&str>) -> Option<JsonValue> {
    if count {
        Some(crate::query::apply_aggregation_count(rows))
    } else {
        count_by.map(|field| crate::query::apply_aggregation_count_by(rows, field))
    }
}

fn parse_role(text: &str) -> Result<Role> {
    Role::parse(text).ok_or_else(|| {
        invalid(format!(
            "--for {text:?}: expected one of {}",
            Role::VALUES.join(", ")
        ))
    })
}

fn check_value(flag: &str, value: Option<&str>, allowed: &[&str]) -> Result<()> {
    match value {
        Some(v) if !allowed.contains(&v) => Err(invalid(format!(
            "{flag} {v:?}: expected one of {}",
            allowed.join(", ")
        ))),
        _ => Ok(()),
    }
}

/// Whether `role` sees any field of `record`.
fn role_sees(role: Role, record: Record) -> bool {
    FIELDS.iter().any(|s| s.record == record && s.shows(role))
}

/// Refuses a `--select`, `--where*` or `--count-by` field of a finding that
/// `role` never prints, which would otherwise match no row and read as an
/// empty answer. With `cells` among the rows, a field of theirs passes too.
fn refuse_unprinted(
    verb: &str,
    role: Role,
    count: bool,
    count_by: Option<&str>,
    cells: bool,
) -> Result<()> {
    let opts = crate::output::opts();
    // An aggregation's own keys are what `--select` reads, not the rows'.
    let select = opts
        .select
        .iter()
        .flatten()
        .filter(|_| !count && count_by.is_none())
        .map(|path| ("--select", path.as_str()));
    let filters = opts
        .filters
        .families()
        .into_iter()
        .flat_map(|(flag, values)| values.iter().map(move |v| (flag, v.as_str())))
        .map(|(flag, v)| (flag, v.split_once('=').map_or(v, |(key, _)| key)));
    let count_by = count_by.map(|field| ("--count-by", field));

    for (flag, path) in select.chain(filters).chain(count_by) {
        let name = path.split('.').next().unwrap_or(path);
        if fields::spec(Record::Finding, name, None).is_none()
            || row_carries(role, name)
            || (cells && fields::prints(role, Record::Cell, name))
        {
            continue;
        }
        let printing: Vec<&str> = Role::ALL
            .iter()
            .filter(|r| fields::prints(**r, Record::Finding, name) && row_carries(**r, name))
            .map(|r| r.as_str())
            .collect();
        return Err(invalid(format!(
            "{verb}: {flag} {path}: the {} role never prints a finding's `{name}`; use --for {}",
            role.as_str(),
            printing.join(", ")
        )));
    }
    Ok(())
}

/// Whether some finding row of `role` carries `name`. The backlog's rows have
/// the keys [`backlog_row`] writes, read off a finding that has every field.
fn row_carries(role: Role, name: &str) -> bool {
    if role != Role::Backlog {
        return fields::prints(role, Record::Finding, name);
    }
    let full: Row = FIELDS
        .iter()
        .filter(|s| s.record == Record::Finding && s.shows(role))
        .map(|s| {
            let value = match s.ty {
                Ty::Int => json!(1),
                _ => json!("a/b"),
            };
            (s.name.to_string(), value)
        })
        .collect();
    backlog_row(&full).contains_key(name)
}

/// The absolute paths of the method skill's worked examples, for the roles
/// that read them. A preloaded skill reports no base directory, so an agent
/// can reach them only through these.
fn references(role: Role) -> Option<JsonValue> {
    if !matches!(role, Role::Finder | Role::Verifier | Role::Checker) {
        return None;
    }
    let dir = catalogue::claude_dir()?
        .join("skills")
        .join(crate::layout::METHOD_SKILL_DIR)
        .join("references");
    let refs: Map<String, JsonValue> = METHOD_REFERENCES
        .iter()
        .map(|(name, file)| ((*name).to_string(), json!(slashed_display(&dir.join(file)))))
        .collect();
    Some(JsonValue::Object(refs))
}

/// Finding `index` of `store` as `view` projects it for `role`, with its
/// `same_as` target, the verifier's and audit's matching rule-outs, and the
/// audit's excerpts or the backlog's object.
fn finding_row(view: &View, store: &Store, role: Role, index: usize, root: &Path) -> Row {
    let mut row = view.project(role, index, true);
    let finding = &store.findings[index];
    if matches!(role, Role::Verifier | Role::Audit) {
        let ruled_out: Vec<JsonValue> = rule_outs_at(&store.cells, finding)
            .map(|(c, entry)| json!({"cell": c.id, "reason": entry.reason}))
            .collect();
        if !ruled_out.is_empty() {
            row.insert("ruled_out".into(), JsonValue::Array(ruled_out));
        }
    }
    match role {
        Role::Audit => {
            row.insert(
                "excerpts".into(),
                excerpts(root, finding, view.verdicts(index)),
            );
        }
        Role::Backlog => row = backlog_row(&row),
        _ => {}
    }
    row
}

/// What a finder needs beyond the cell's projection: the absolute paths of
/// its facets and of the methods its bound concerns cite, the run's pack and
/// the commit the flow's work began from (the run's base alone, for the
/// context-free finder) and its recorded baseline logs.
fn assignment(
    row: &mut Row,
    cell: &Cell,
    run: &Run,
    target: &Target,
    root: &Path,
    catalogues: &mut HashMap<String, Catalogue>,
) -> Result<()> {
    let mut methods: Vec<&str> = Vec::new();
    for method in cell.bound.iter().flat_map(|b| &b.methods) {
        if !methods.contains(&method.as_str()) {
            methods.push(method);
        }
    }
    if !cell.facets.is_empty() || !methods.is_empty() {
        if !catalogues.contains_key(&run.id) {
            catalogues.insert(run.id.clone(), run_catalogue(root, run)?);
        }
        let catalogue = &catalogues[&run.id];
        let paths = |ty: EntryType, ids: &mut dyn Iterator<Item = &str>| -> JsonValue {
            ids.map(|id| {
                let path = catalogue
                    .entries()
                    .iter()
                    .find(|e| e.ty == ty && e.id == id)
                    .map(|e| e.path_text());
                json!({"id": id, "path": path})
            })
            .collect()
        };
        row.insert(
            "facet_paths".into(),
            paths(
                EntryType::Facet,
                &mut cell.facets.iter().map(String::as_str),
            ),
        );
        row.insert(
            "method_paths".into(),
            paths(EntryType::Method, &mut methods.iter().copied()),
        );
    }
    // The context-free finder reads the diff against the run's base instead
    // of the pack.
    if cell.agent == fields::FINDER_CF {
        row.insert("base".into(), json!(run.base));
        if let Some(head) = &run.head {
            row.insert("head".into(), json!(head));
        }
    } else {
        let pack = target.run_dir(&run.id)?.join("pack.md");
        row.insert("pack".into(), json!(relativise(root, &pack)));
        if let Some(base) =
            super::add::store_slug(target).and_then(|slug| bounds::flow_base(root, &slug))
        {
            row.insert("flow_base".into(), json!(base));
        }
    }
    // A plan-family agent reviews these documents, which need not be the flow's plan.
    if run.family == Family::Plan {
        row.insert("plan_documents".into(), json!(run.scope));
        // Present only in flow mode, so an agent can tell a flow from a markdown plan.
        if let Some(slug) = super::add::store_slug(target)
            && matches!(super::add::flow_plan(&slug), Ok(Some(_)))
        {
            row.insert("flow".into(), json!(slug));
        }
    }
    let baselines = run
        .rest
        .get("baselines")
        .map_or_else(|| JsonValue::Object(Map::new()), toml_to_json);
    row.insert("baselines".into(), baselines);
    Ok(())
}

/// `--in`: a glob matched as a `:(glob)` pathspec, `*` staying within a
/// segment; a plain path also matches everything under it.
struct Within {
    text: String,
    matcher: GlobMatcher,
}

impl Within {
    fn new(glob: &str) -> Result<Self> {
        let text = glob
            .trim_start_matches("./")
            .trim_end_matches('/')
            .to_string();
        let matcher = GlobBuilder::new(&text)
            .literal_separator(true)
            .build()
            .map_err(|e| invalid(format!("--in {glob:?}: {e}")))?
            .compile_matcher();
        Ok(Self { text, matcher })
    }

    fn matches(&self, path: &str) -> bool {
        let under = path
            .strip_prefix(&self.text)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'));
        (!self.text.is_empty() && under) || self.matcher.is_match(path)
    }
}

/// ±[`EXCERPT_CONTEXT`] lines around the finding's own `file:line` and each
/// verdict citation of the form `path:line` or `path:a-b`, read with `\r\n`
/// as `\n`. Citations holding command output or a `#id` are not excerpted.
fn excerpts(root: &Path, finding: &Finding, verdicts: &[Row]) -> JsonValue {
    let mut cites: Vec<String> = Vec::new();
    if let Some(line) = finding.line {
        cites.push(format!("{}:{line}", finding.file));
    }
    for verdict in verdicts {
        if let Some(c) = verdict.get("citation").and_then(JsonValue::as_str)
            && !cites.iter().any(|seen| seen == c)
        {
            cites.push(c.to_string());
        }
    }
    cites
        .iter()
        .filter_map(|cite| {
            let (path, from, to) = parse_citation(cite)?;
            Some(excerpt(root, cite, path, from, to))
        })
        .collect()
}

/// A citation's repo-relative path and 1-based line range, or `None` when it
/// is not a `path:line` / `path:a-b` citation inside the repository. Only the
/// first position counts: a column or later list entry is ignored.
pub(super) fn parse_citation(cite: &str) -> Option<(&str, usize, usize)> {
    if cite.chars().any(char::is_whitespace) {
        return None;
    }
    let path = crate::convert::site_path(cite);
    let position = cite.strip_prefix(path)?.strip_prefix(':')?;
    let lines = position.split([':', ',']).next()?;
    let (from, to) = match lines.split_once('-') {
        Some((a, b)) => (a.parse().ok()?, b.parse().ok()?),
        None => {
            let n = lines.parse().ok()?;
            (n, n)
        }
    };
    if super::fields::path_problem(path, "paths").is_some() || from == 0 || to < from {
        return None;
    }
    Some((path, from, to))
}

fn excerpt(root: &Path, cite: &str, path: &str, from: usize, to: usize) -> JsonValue {
    let Ok(bytes) = std::fs::read(root.join(path)) else {
        return json!({"citation": cite, "error": "file not found"});
    };
    let text = String::from_utf8_lossy(&bytes).replace("\r\n", "\n");
    let all: Vec<&str> = text.lines().collect();
    let start = from.saturating_sub(EXCERPT_CONTEXT).max(1);
    let end = (to + EXCERPT_CONTEXT)
        .min(all.len())
        .min(start + EXCERPT_MAX_LINES - 1);
    if start > all.len() {
        return json!({"citation": cite, "error": format!("{path} has {} lines", all.len())});
    }
    let lines: Vec<String> = (start..=end)
        .map(|n| format!("{n}: {}", all[n - 1]))
        .collect();
    json!({"citation": cite, "lines": lines})
}

/// The backlog projection as a `backlog add` object, carrying the finding id
/// as `id`, which `add` replaces with the minted one. `summary`, `kind`,
/// `area` and `tags` are also the `backlog check` probe.
fn backlog_row(projected: &Row) -> Row {
    let text = |key: &str| str_of(projected, key);
    let kind = match (text("kind"), text("angle")) {
        (Some("advisory"), Some("risk" | "probe")) => "question",
        (Some("advisory"), _) => "direction",
        (Some("defect"), _) => "defect",
        _ => "debt",
    };
    let file = text("file").unwrap_or_default();
    let area = file.rsplit_once('/').map_or("", |(dir, _)| dir);

    let mut out = Map::new();
    if let Some(id) = text("id") {
        out.insert("id".into(), json!(id));
    }
    out.insert("summary".into(), json!(text("summary").unwrap_or_default()));
    out.insert("kind".into(), json!(kind));
    if !area.is_empty() {
        out.insert("area".into(), json!(area));
    }
    if let Some(lens) = text("lens") {
        out.insert("tags".into(), json!([lens]));
    }
    let line = projected.get("line").and_then(JsonValue::as_u64);
    if let (false, Some(line)) = (file.is_empty(), line) {
        out.insert("evidence".into(), json!([format!("{file}:{line}")]));
    }
    let mut problem = Vec::new();
    if let Some(rationale) = text("rationale") {
        problem.push(rationale.to_string());
    }
    if let Some(challenges) = text("challenges") {
        problem.push(format!("Challenges: {challenges}"));
    }
    if !problem.is_empty() {
        out.insert("problem".into(), json!(problem.join("\n")));
    }
    if let Some(alternative) = text("alternative") {
        out.insert("proposal".into(), json!(alternative));
    }
    if let Some(cost) = text("adoption_cost") {
        out.insert("value".into(), json!(format!("Adoption cost: {cost}")));
    }
    out.insert("origin".into(), json!("review"));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn review_list_count_and_buckets() {
        let rows = vec![
            json!({"id": "F1", "kind": "defect"}),
            json!({"id": "F2", "kind": "cleanup"}),
            json!({"id": "F3", "kind": "defect"}),
        ];
        assert_eq!(aggregate(&rows, true, None), Some(json!({"count": 3})));
        assert_eq!(
            aggregate(&rows, false, Some("kind")),
            Some(json!({"defect": 2, "cleanup": 1}))
        );
        assert_eq!(aggregate(&rows, false, None), None);
    }

    #[test]
    fn blocked_on_filters_are_every_block_then_any_and_none() {
        let expected: Vec<&str> = fields::BlockedOn::VALUES
            .iter()
            .copied()
            .chain(["any", "none"])
            .collect();
        assert_eq!(BLOCKED_ON_FILTERS, expected.as_slice());
    }

    #[test]
    fn backlog_rows_carry_only_the_keys_of_the_backlog_object() {
        for carried in ["id", "summary", "kind", "evidence", "proposal"] {
            assert!(row_carries(Role::Backlog, carried), "{carried}");
        }
        for withheld in ["file", "line", "lens", "cell", "rationale", "status"] {
            assert!(!row_carries(Role::Backlog, withheld), "{withheld}");
        }
    }

    #[test]
    fn every_finding_field_is_printed_by_some_role() {
        for spec in FIELDS.iter().filter(|s| s.record == Record::Finding) {
            assert!(
                Role::ALL.iter().any(|r| row_carries(*r, spec.name)),
                "{}",
                spec.name
            );
        }
    }

    #[test]
    fn citation_forms() {
        assert_eq!(parse_citation("src/a.rs:12"), Some(("src/a.rs", 12, 12)));
        assert_eq!(parse_citation("src/a.rs:3-9"), Some(("src/a.rs", 3, 9)));
        assert_eq!(parse_citation("src/a.rs:12:7"), Some(("src/a.rs", 12, 12)));
        assert_eq!(parse_citation("src/a.rs:1,5-9"), Some(("src/a.rs", 1, 1)));
        for rejected in [
            "src/a.rs",
            "x.toml#R3",
            "cargo test a → 1 failed",
            "../a.rs:3",
            "/a.rs:3",
            "C:/a.rs:3",
            "src/a.rs:0",
            "src/a.rs:9-3",
        ] {
            assert_eq!(parse_citation(rejected), None, "{rejected}");
        }
    }

    #[test]
    fn within_matches_plain_dirs_and_segment_globs() {
        let dir = Within::new("src/review/").unwrap();
        assert!(dir.matches("src/review/add.rs"));
        assert!(!dir.matches("src/reviewer.rs"));
        let glob = Within::new("src/*.rs").unwrap();
        assert!(glob.matches("src/a.rs"));
        assert!(!glob.matches("src/review/a.rs"));
    }
}
