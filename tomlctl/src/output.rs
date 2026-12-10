//! Output helpers. Every `{"ok":true,...}` / pretty-printed-JSON /
//! bare-scalar emitter lives here so the dispatch module stays focused on
//! routing and the render contract (pretty vs compact vs raw) is defined in
//! one file.
//!
//! These helpers don't depend on any clap-derive type. They take `&JsonValue`
//! plus an optional `OutputShape` and write to stdout. That's why they're a
//! top-level sibling of `cli/` rather than scoped under it: nothing about their
//! shape says "CLI".

mod template;
mod text;

use anyhow::Result;
use serde_json::Value as JsonValue;
use std::borrow::Cow;
use std::io::{BufWriter, Write};
use std::sync::OnceLock;

use crate::convert::{
    RowHeader, WILDCARD, is_wildcard_path, json_type_name, navigate_json, navigate_json_all,
    project, validate_paths, validate_row_paths,
};
use crate::errors::{ErrorKind, tagged_err};
use crate::io::ScalarMutationPlan;
use crate::items::MutationPlan;
pub(crate) use crate::query::WhereFilters;
use crate::query::{self, Cut, OutputShape, RawArrayHint, ShapeDispatch};
use template::{Template, truncate_text, value_text};

/// The global output options, applied by every emitter in this module.
/// `json_errors` mirrors `--error-format json`, under which stderr carries
/// only the error envelope, so the truncation notice is withheld.
#[derive(Clone, Debug, Default)]
pub(crate) struct OutputOpts {
    pub(crate) select: Option<Vec<String>>,
    pub(crate) limit: Option<usize>,
    pub(crate) lines: bool,
    pub(crate) get: Option<String>,
    pub(crate) template: Option<String>,
    pub(crate) quiet: bool,
    pub(crate) json_errors: bool,
    pub(crate) rows: Option<String>,
    pub(crate) header: bool,
    pub(crate) max_chars: Option<usize>,
    pub(crate) omit: Option<Vec<String>>,
    pub(crate) text_view: bool,
    pub(crate) filters: WhereFilters,
    /// The leading words of the command line, from `command_words`, which a
    /// refusal on text output reads to name the command's JSON form.
    pub(crate) command: Vec<String>,
}

/// The global flags that take a value, whose value `command_words` skips.
const GLOBAL_VALUE_FLAGS: &[&str] = &[
    "--error-format",
    "--select",
    "--limit",
    "--get",
    "--template",
    "--rows",
    "--max-chars",
    "--omit",
];

/// The words of `argv` (program name excluded) that are neither a flag nor a
/// global flag's value, so a subcommand path leads them: `tomlctl --get id
/// plan view --slug s` gives `plan view s`. A local flag's value is kept.
pub(crate) fn command_words<I>(argv: I) -> Vec<String>
where
    I: IntoIterator,
    I::Item: AsRef<std::ffi::OsStr>,
{
    let mut words = Vec::new();
    let mut skip_value = false;
    for arg in argv {
        let arg = arg.as_ref().to_string_lossy();
        if std::mem::take(&mut skip_value) {
            continue;
        }
        if arg == "--" {
            break;
        }
        if arg.starts_with('-') {
            skip_value = !arg.contains('=')
                && (GLOBAL_VALUE_FLAGS.contains(&arg.as_ref())
                    || WhereFilters::FLAGS.contains(&arg.as_ref()));
            continue;
        }
        words.push(arg.into_owned());
    }
    words
}

/// The JSON form of a command that prints text, keyed by its subcommand
/// path; `None` for a command with no JSON form.
const JSON_FORMS: &[(&str, Option<&str>)] = &[
    (
        "plan view",
        Some("`plan view --for digest`, or `tasks show <id> --with spec` for one task"),
    ),
    ("plan check", None),
    ("json get", Some("`json get` without `--raw`")),
    ("get", Some("`get` without `--raw`")),
    ("tasks edges", Some("`tasks edges` without `--dot`")),
    ("items list", Some("`items list` without `--raw`")),
];

/// The JSON form `JSON_FORMS` names for the command `words` lead with.
fn json_form(words: &[String]) -> Option<&'static str> {
    JSON_FORMS
        .iter()
        .find(|(path, _)| {
            path.split(' ')
                .enumerate()
                .all(|(i, w)| words.get(i).is_some_and(|got| got == w))
        })
        .and_then(|(_, form)| *form)
}

/// Refuse `--where*` values given on both sides of the subcommand. For a
/// repeatable global clap keeps only the values after the subcommand, so
/// fewer parsed values than `--where*` tokens in `argv` means some were
/// dropped. Tokens after a bare `--` are positionals and not counted.
pub(crate) fn check_where_placement<I>(argv: I, parsed: &WhereFilters) -> Result<()>
where
    I: IntoIterator,
    I::Item: AsRef<std::ffi::OsStr>,
{
    let mut tokens = 0usize;
    for arg in argv {
        let Some(arg) = arg.as_ref().to_str() else {
            continue;
        };
        if arg == "--" {
            break;
        }
        let name = arg.split_once('=').map_or(arg, |(name, _)| name);
        if WhereFilters::FLAGS.contains(&name) {
            tokens += 1;
        }
    }
    if parsed.len() < tokens {
        return Err(invalid(
            "give every `--where*` on one side of the subcommand: values before it are dropped when more follow it",
        ));
    }
    Ok(())
}

static OPTS: OnceLock<OutputOpts> = OnceLock::new();

static UNCONFIGURED: OutputOpts = OutputOpts {
    select: None,
    limit: None,
    lines: false,
    get: None,
    template: None,
    quiet: false,
    json_errors: false,
    rows: None,
    header: false,
    max_chars: None,
    omit: None,
    text_view: false,
    filters: WhereFilters::EMPTY,
    command: Vec::new(),
};

fn invalid(msg: impl Into<String>) -> anyhow::Error {
    tagged_err(ErrorKind::Validation, None, msg)
}

impl OutputOpts {
    /// The flags other than `-q` that are set, by their CLI spelling.
    fn shaping_flags(&self) -> Vec<&'static str> {
        let mut set = Vec::new();
        if self.select.is_some() {
            set.push("--select");
        }
        if self.limit.is_some() {
            set.push("--limit");
        }
        if self.lines {
            set.push("--lines");
        }
        if self.get.is_some() {
            set.push("--get");
        }
        if self.template.is_some() {
            set.push("--template");
        }
        if self.rows.is_some() {
            set.push("--rows");
        }
        if self.header {
            set.push("--header");
        }
        if self.max_chars.is_some() {
            set.push("--max-chars");
        }
        if self.omit.is_some() {
            set.push("--omit");
        }
        if self.text_view {
            set.push("--text-view");
        }
        set.extend(
            self.filters
                .families()
                .into_iter()
                .filter(|(_, values)| !values.is_empty())
                .map(|(flag, _)| flag),
        );
        set
    }

    fn is_inert(&self) -> bool {
        !self.quiet && self.shaping_flags().is_empty()
    }

    /// The flag conflicts clap cannot enforce on a global typed before the
    /// subcommand, and a parse of `--template` and the `--where*` predicates
    /// so a malformed one fails before any command runs, not after a write.
    pub(crate) fn validate(&self) -> Result<()> {
        if let Some(paths) = &self.select {
            if paths.is_empty() {
                return Err(invalid("--select: empty path list"));
            }
            if let Some(i) = paths.iter().position(String::is_empty) {
                return Err(invalid(format!(
                    "--select: empty path at position {}",
                    i + 1
                )));
            }
        }
        if let Some(paths) = &self.omit {
            if paths.is_empty() {
                return Err(invalid("--omit: empty path list"));
            }
            if let Some(i) = paths.iter().position(String::is_empty) {
                return Err(invalid(format!("--omit: empty path at position {}", i + 1)));
            }
        }
        if self.get.as_deref() == Some("") {
            return Err(invalid("--get: empty path"));
        }
        if self.rows.as_deref() == Some("") {
            return Err(invalid("--rows: empty path"));
        }
        if self.quiet
            && let Some(other) = self.shaping_flags().first()
        {
            return Err(invalid(format!("`-q` cannot be combined with `{other}`")));
        }
        if self.get.is_some() && self.select.is_some() {
            return Err(invalid("`--get` cannot be combined with `--select`"));
        }
        if self.get.is_some() && self.template.is_some() {
            return Err(invalid("`--get` cannot be combined with `--template`"));
        }
        if self.rows.is_some() && self.header {
            return Err(invalid("`--rows` cannot be combined with `--header`"));
        }
        if self.text_view {
            let other = [
                (self.get.is_some(), "--get"),
                (self.template.is_some(), "--template"),
                (self.lines, "--lines"),
            ]
            .into_iter()
            .find_map(|(set, flag)| set.then_some(flag));
            if let Some(other) = other {
                return Err(invalid(format!(
                    "`--text-view` cannot be combined with `{other}`"
                )));
            }
        }
        if self.omit.is_some() {
            let other = [
                (self.select.is_some(), "--select"),
                (self.get.is_some(), "--get"),
                (self.template.is_some(), "--template"),
            ]
            .into_iter()
            .find_map(|(set, flag)| set.then_some(flag));
            if let Some(other) = other {
                return Err(invalid(format!(
                    "`--omit` cannot be combined with `{other}`"
                )));
            }
        }
        if let Some(t) = &self.template {
            let t = Template::parse(t)?;
            if self.select.is_some()
                && let Some(p) = t.paths().find(|p| p.split('.').next() == Some(WILDCARD))
            {
                return Err(invalid(format!(
                    "--template path `{p}` starts with `*`, so no --select path can carry it; drop --select"
                )));
            }
        }
        query::prepare_predicates(&self.filters.predicates()?)
    }

    /// Extend `--select` with each `--template` path it does not cover, cut
    /// before its first `*` segment, so the template reads what it names on
    /// a projected row. Runs after `validate`, which refuses a path that is
    /// all wildcard.
    fn imply_template_select(&mut self) {
        let (Some(select), Some(t)) = (&mut self.select, self.template.as_deref()) else {
            return;
        };
        let Ok(t) = Template::parse(t) else {
            return;
        };
        for p in t.paths() {
            if is_selected(select, p) {
                continue;
            }
            let plain = p
                .split('.')
                .take_while(|seg| *seg != WILDCARD)
                .collect::<Vec<_>>()
                .join(".");
            if !plain.is_empty() && !select.contains(&plain) {
                select.push(plain);
            }
        }
    }
}

/// Whether `path` is a `*`-free `--select` path or lies below one, and so
/// resolves the same on the projected row as on the unprojected one.
fn is_selected(select: &[String], path: &str) -> bool {
    select.iter().any(|s| {
        !is_wildcard_path(s)
            && path
                .strip_prefix(s.as_str())
                .is_some_and(|rest| rest.is_empty() || rest.starts_with('.'))
    })
}

/// Spell out each dotted, `*`-free key a `--select` projection wrote as
/// nested objects, shallowest first, so a template path below a selected
/// path resolves on the projected row. A key that already resolves, or whose
/// parent is not an object, is left alone.
fn nest_selected(row: &mut JsonValue) {
    let Some(obj) = row.as_object() else {
        return;
    };
    let mut dotted: Vec<(String, JsonValue)> = obj
        .iter()
        .filter(|(k, _)| k.contains('.') && !is_wildcard_path(k))
        .map(|(k, v)| (k.clone(), v.clone()))
        .collect();
    dotted.sort_by_key(|(k, _)| k.matches('.').count());
    for (key, value) in dotted {
        if navigate_json(row, &key).is_some() {
            continue;
        }
        if let Some((parent, last)) = key.rsplit_once('.') {
            insert_nested(row, parent, last, value);
        }
    }
}

fn insert_nested(root: &mut JsonValue, parent: &str, last: &str, value: JsonValue) {
    let mut cur = root;
    for seg in parent.split('.') {
        let JsonValue::Object(map) = cur else {
            return;
        };
        cur = map
            .entry(seg)
            .or_insert_with(|| JsonValue::Object(serde_json::Map::new()));
    }
    if let JsonValue::Object(map) = cur {
        map.insert(last.to_string(), value);
    }
}

/// Validate and install the output options: for the installed invocation's
/// run when there is one, which leaks one `OutputOpts` per run so `opts`
/// keeps its `'static` borrow, otherwise for the process. A second call on
/// the process is a bug.
pub(crate) fn configure(mut opts: OutputOpts) -> Result<()> {
    opts.validate()?;
    opts.imply_template_select();
    if crate::invocation::is_active() {
        crate::invocation::set_opts(Box::leak(Box::new(opts)));
        return Ok(());
    }
    let first = OPTS.set(opts).is_ok();
    debug_assert!(first, "output::configure called twice");
    Ok(())
}

/// The installed options, or the inert defaults for a caller that never
/// configured them (the library facade, unit tests, a run not yet configured).
pub(crate) fn opts() -> &'static OutputOpts {
    match crate::invocation::opts() {
        Some(run) => run.unwrap_or(&UNCONFIGURED),
        None => OPTS.get().unwrap_or(&UNCONFIGURED),
    }
}

/// How a report is laid out: one value, or rows somewhere in it.
#[derive(Clone, Copy)]
pub(crate) enum Shape {
    One,
    Rows(Rows),
}

/// The JSON encoding used when neither `--lines` nor a text flag applies.
#[derive(Clone, Copy)]
pub(crate) enum Style {
    Pretty,
    Compact,
}

/// What an emitter writes: the stdout bytes, plus the truncation notice that
/// belongs on stderr when `--limit` cut rows from header-less text output,
/// and one stderr warning per `--template` path that matched nothing.
#[derive(Debug, Default)]
pub(crate) struct Emitted {
    pub(crate) stdout: Vec<u8>,
    pub(crate) notice: Option<String>,
    pub(crate) warnings: Vec<String>,
}

fn template_warnings(template: Option<&Template>, rows: &[JsonValue]) -> Vec<String> {
    template.map_or_else(Vec::new, |t| {
        t.unmatched_paths(rows)
            .into_iter()
            .map(|p| format!("tomlctl: --template path {p} matched nothing"))
            .collect()
    })
}

/// Where `emit` takes a report's rows from: its declared `Rows`, or the
/// dotted `--rows` path.
#[derive(Clone, Copy)]
enum RowsAt<'a> {
    Top,
    Field(&'a str),
}

impl From<Rows> for RowsAt<'static> {
    fn from(rows: Rows) -> Self {
        match rows {
            Rows::Top => RowsAt::Top,
            Rows::Field(key) => RowsAt::Field(key),
        }
    }
}

fn json_path_mut<'a>(root: &'a mut JsonValue, path: &str) -> Option<&'a mut JsonValue> {
    let mut cur = root;
    for seg in path.split('.') {
        cur = match cur {
            JsonValue::Object(map) => map.get_mut(seg)?,
            JsonValue::Array(arr) => arr.get_mut(seg.parse::<usize>().ok()?)?,
            _ => return None,
        };
    }
    Some(cur)
}

fn row_slot<'r>(report: &'r mut JsonValue, at: RowsAt<'_>) -> Option<&'r mut Vec<JsonValue>> {
    match at {
        RowsAt::Top => report.as_array_mut(),
        RowsAt::Field(path) => json_path_mut(report, path)?.as_array_mut(),
    }
}

/// Remove the value at `path`, leaving the report's header.
fn detach(report: &mut JsonValue, path: &str) {
    let (parent, last) = match path.rsplit_once('.') {
        Some((parent, last)) => (json_path_mut(report, parent), last),
        None => (Some(report), path),
    };
    match parent {
        Some(JsonValue::Object(map)) => {
            map.shift_remove(last);
        }
        Some(JsonValue::Array(arr)) => {
            if let Ok(i) = last.parse::<usize>()
                && i < arr.len()
            {
                arr.remove(i);
            }
        }
        _ => {}
    }
}

fn push_line(out: &mut Vec<u8>, text: &str) {
    out.extend_from_slice(text.as_bytes());
    out.push(b'\n');
}

fn push_json(out: &mut Vec<u8>, v: &JsonValue, style: Style) -> Result<()> {
    match style {
        Style::Pretty => serde_json::to_writer_pretty(&mut *out, v)?,
        Style::Compact => serde_json::to_writer(&mut *out, v)?,
    }
    out.push(b'\n');
    Ok(())
}

const LIMIT_ON_ONE: &str =
    "`--limit` applies to row reports; this command prints a single object (use --get or --select)";

const HEADER_ON_TOP: &str =
    "`--header` applies to a report with rows beside a header; this report is a bare row array";

/// `--rows` given for a report whose rows are already declared elsewhere.
fn rows_on_row_report(rows: Rows) -> anyhow::Error {
    let what = match rows {
        Rows::Top => "this report is already a row array".to_string(),
        Rows::Field(key) => format!("this report's rows are already its `{key}` field"),
    };
    invalid(format!(
        "`--rows` applies to a single-object report; {what}"
    ))
}

/// The array `--rows` names on a single report.
fn check_rows_path(report: &JsonValue, path: &str) -> Result<()> {
    validate_paths(std::slice::from_ref(report), [path], "--rows")?;
    if is_wildcard_path(path) {
        return Err(invalid(format!(
            "--rows path `{path}`: `*` is not allowed; name one array"
        )));
    }
    match navigate_json(report, path) {
        Some(JsonValue::Array(_)) => Ok(()),
        Some(v) => Err(invalid(format!(
            "--rows path `{path}` is not an array (found {})",
            json_type_name(v)
        ))),
        None => Err(invalid(format!("--rows path `{path}` matches no field"))),
    }
}

/// `header` is set only where `--header` is accepted, so the hint it adds
/// never names a flag the command would refuse.
fn validate_shaping_paths(
    rows: &[JsonValue],
    header: Option<RowHeader<'_>>,
    opts: &OutputOpts,
    template: Option<&Template>,
) -> Result<()> {
    if let Some(paths) = &opts.select {
        validate_row_paths(rows, header, paths.iter().map(String::as_str), "--select")?;
    }
    if let Some(path) = &opts.get {
        validate_row_paths(rows, header, [path.as_str()], "--get")?;
    }
    if let Some(t) = template {
        validate_row_paths(rows, header, t.paths(), "--template")?;
    }
    Ok(())
}

/// `--omit` paths are valid when some row carries one, or failing that the
/// header does: either is a place the paths are dropped from.
fn validate_omit_paths(
    rows: &[JsonValue],
    header: Option<&JsonValue>,
    paths: &[String],
) -> Result<()> {
    let names = || paths.iter().map(String::as_str);
    let on_rows = validate_paths(rows, names(), "--omit");
    match header {
        Some(h)
            if on_rows.is_err()
                && validate_paths(std::slice::from_ref(h), names(), "--omit").is_ok() =>
        {
            Ok(())
        }
        _ => on_rows,
    }
}

/// Remove the value at `segs` from `v`; a `*` segment walks every element
/// or value, and a branch that does not resolve is left alone.
fn omit_path(v: &mut JsonValue, segs: &[&str]) {
    let Some((&seg, rest)) = segs.split_first() else {
        return;
    };
    if rest.is_empty() {
        match v {
            JsonValue::Object(map) if seg == WILDCARD => map.clear(),
            JsonValue::Object(map) => {
                map.shift_remove(seg);
            }
            JsonValue::Array(arr) if seg == WILDCARD => arr.clear(),
            JsonValue::Array(arr) => {
                if let Ok(i) = seg.parse::<usize>()
                    && i < arr.len()
                {
                    arr.remove(i);
                }
            }
            _ => {}
        }
        return;
    }
    match v {
        JsonValue::Object(map) if seg == WILDCARD => {
            map.values_mut().for_each(|c| omit_path(c, rest));
        }
        JsonValue::Object(map) => {
            if let Some(c) = map.get_mut(seg) {
                omit_path(c, rest);
            }
        }
        JsonValue::Array(arr) if seg == WILDCARD => {
            arr.iter_mut().for_each(|c| omit_path(c, rest));
        }
        JsonValue::Array(arr) => {
            if let Some(c) = seg.parse::<usize>().ok().and_then(|i| arr.get_mut(i)) {
                omit_path(c, rest);
            }
        }
        _ => {}
    }
}

fn omit_paths(v: &mut JsonValue, paths: &[String]) {
    for p in paths {
        omit_path(v, &p.split('.').collect::<Vec<_>>());
    }
}

/// Cut every string inside `v` to `n` Unicode scalars, marking how many were
/// cut. Not idempotent (the marker lengthens a cut string), so each value is
/// walked once.
fn cap_strings(v: &mut JsonValue, n: usize) {
    match v {
        JsonValue::String(s) => {
            if s.char_indices().nth(n).is_some() {
                *s = truncate_text(s, n).into_owned();
            }
        }
        JsonValue::Array(arr) => arr.iter_mut().for_each(|c| cap_strings(c, n)),
        JsonValue::Object(map) => map.values_mut().for_each(|c| cap_strings(c, n)),
        _ => {}
    }
}

/// `--omit` then `--max-chars` over one row, header or single report.
fn trim(v: &mut JsonValue, opts: &OutputOpts) {
    if let Some(paths) = &opts.omit {
        omit_paths(v, paths);
    }
    if let Some(n) = opts.max_chars {
        cap_strings(v, n);
    }
}

/// The path segment that names a report's row set whatever its field is
/// called.
const ROWS_ALIAS: &str = "rows";

/// The field a single-object report keeps its row set in: the one top-level
/// field holding an array, when the report has no `rows` field of its own.
fn row_set_field(report: &JsonValue) -> Option<&str> {
    let obj = report.as_object()?;
    if obj.contains_key(ROWS_ALIAS) {
        return None;
    }
    let mut arrays = obj
        .iter()
        .filter(|(_, v)| v.is_array())
        .map(|(k, _)| k.as_str());
    let field = arrays.next()?;
    arrays.next().is_none().then_some(field)
}

fn names_rows(path: &str) -> bool {
    path.split('.').next() == Some(ROWS_ALIAS)
}

/// The report and options with `rows` standing for the row-set field:
/// `--rows rows` re-roots on that field, and a `--select`, `--get` or
/// `--template` path under `rows` reads a copy of it under that name. `None`
/// when no option names `rows` or the report has no row-set field to alias.
fn alias_rows(report: &JsonValue, opts: &OutputOpts) -> Option<(JsonValue, OutputOpts)> {
    let field = row_set_field(report)?.to_string();
    let rerooted = opts.rows.as_deref() == Some(ROWS_ALIAS);
    let in_template = || {
        opts.template
            .as_deref()
            .and_then(|t| Template::parse(t).ok())
            .is_some_and(|t| t.paths().any(names_rows))
    };
    let in_paths = opts.rows.is_none()
        && (opts
            .select
            .iter()
            .flatten()
            .chain(&opts.get)
            .any(|p| names_rows(p))
            || in_template());
    if !rerooted && !in_paths {
        return None;
    }
    let mut report = report.clone();
    let mut opts = opts.clone();
    if rerooted {
        opts.rows = Some(field);
    } else if let Some(obj) = report.as_object_mut() {
        let rows = obj[&field].clone();
        obj.insert(ROWS_ALIAS.to_string(), rows);
    }
    Some((report, opts))
}

/// `emit` for a single-object report, by reference: only `--select`,
/// `--omit`, `--max-chars` and `--rows` build a new value, so the report
/// itself is otherwise never cloned. `--header` is a no-op here: the whole
/// report is its header.
fn emit_one(report: &JsonValue, style: Style, opts: &OutputOpts) -> Result<Emitted> {
    if opts.quiet {
        return Ok(Emitted::default());
    }
    if let Some((report, opts)) = alias_rows(report, opts) {
        return emit_one(&report, style, &opts);
    }
    if let Some(path) = &opts.rows {
        check_rows_path(report, path)?;
        let at = RowsAt::Field(path);
        let mut report = report.clone();
        let rows = row_slot(&mut report, at)
            .map(std::mem::take)
            .unwrap_or_default();
        return emit_rows(report, at, rows, style, opts, None);
    }
    let template = opts.template.as_deref().map(Template::parse).transpose()?;
    validate_shaping_paths(std::slice::from_ref(report), None, opts, template.as_ref())?;
    let warnings = template_warnings(template.as_ref(), std::slice::from_ref(report));
    if let Some(paths) = &opts.omit {
        validate_omit_paths(std::slice::from_ref(report), None, paths)?;
    }
    if opts.limit.is_some() {
        return Err(invalid(LIMIT_ON_ONE));
    }
    if let Some(flag) = opts.filters.first_set() {
        return Err(invalid(format!(
            "`{flag}` applies to row reports; this command prints a single object (use --rows <PATH> to filter one of its arrays)"
        )));
    }
    // A template reads only selected paths (`imply_template_select`), which
    // resolve the same unprojected, so it skips the projection.
    let mut shaped = match (&opts.select, &template) {
        (Some(paths), None) => Cow::Owned(project(report, paths)),
        _ => Cow::Borrowed(report),
    };
    if opts.omit.is_some() || opts.max_chars.is_some() {
        trim(shaped.to_mut(), opts);
    }
    let report: &JsonValue = &shaped;
    let mut out = Vec::new();
    if let Some(path) = &opts.get {
        // A plain path naming an array spreads it one element per line; a
        // `*` path prints each match on its own line, an array match whole.
        let wildcard = is_wildcard_path(path);
        for v in navigate_json_all(report, path) {
            match v {
                JsonValue::Array(items) if !wildcard => items
                    .iter()
                    .for_each(|v| push_line(&mut out, &value_text(v))),
                v => push_line(&mut out, &value_text(v)),
            }
        }
    } else if let Some(t) = &template {
        push_line(&mut out, &t.render(report));
    } else if opts.text_view {
        out.extend_from_slice(text::render(report).as_bytes());
    } else {
        let style = if opts.lines { Style::Compact } else { style };
        push_json(&mut out, report, style)?;
    }
    Ok(Emitted {
        stdout: out,
        notice: None,
        warnings,
    })
}

/// Apply `opts` to one report. Order: `-q`, `--rows` / `--header`, path
/// validation against every row, `--where*`, `--limit`, `--omit` /
/// `--select`, `--max-chars`, then `--get` / `--template` / `--text-view`,
/// then `--lines` or `style`. A report without its declared rows is emitted as one object.
///
/// The list verbs filter in their query engine and reach this through
/// `print_query_list`, whose `query_opts` drops `--where*`. A list-like verb
/// that calls `print_report` over rows already filtered by its `QueryArgs`
/// would filter twice, and after a `--select` projection the second pass
/// could drop every row.
pub(crate) fn emit(
    mut report: JsonValue,
    shape: Shape,
    style: Style,
    opts: &OutputOpts,
) -> Result<Emitted> {
    let (declared, rows) = match shape {
        Shape::Rows(r) => match row_slot(&mut report, r.into()) {
            Some(slot) => (r, std::mem::take(slot)),
            None => return emit_one(&report, style, opts),
        },
        Shape::One => return emit_one(&report, style, opts),
    };
    if opts.quiet {
        return Ok(Emitted::default());
    }
    // `--rows` naming the declared row field, or `rows` for it, is a no-op;
    // any other path is refused, since a row report has no single object to
    // re-root.
    let opts = match (&opts.rows, declared) {
        (None, _) => Cow::Borrowed(opts),
        (Some(path), Rows::Field(key)) if path == key || path == ROWS_ALIAS => {
            Cow::Owned(OutputOpts {
                rows: None,
                ..opts.clone()
            })
        }
        (Some(_), _) => return Err(rows_on_row_report(declared)),
    };
    let opts: &OutputOpts = &opts;
    let header_only = match declared {
        Rows::Field(key) => header_only_paths(&report, key, &rows, opts),
        Rows::Top => false,
    };
    if opts.header || header_only {
        let Rows::Field(key) = declared else {
            return Err(invalid(HEADER_ON_TOP));
        };
        detach(&mut report, key);
        let opts = OutputOpts {
            header: false,
            ..opts.clone()
        };
        return emit_one(&report, style, &opts);
    }
    emit_rows(report, declared.into(), rows, style, opts, None)
}

/// Whether a row report without `--header` reads its requested paths from the
/// header instead: no requested path resolves on any row, the header carries
/// every one, and no `--where*` or `--limit` asks for rows. A path a row
/// carries is always read from the rows.
fn header_only_paths(
    report: &JsonValue,
    rows_field: &str,
    rows: &[JsonValue],
    opts: &OutputOpts,
) -> bool {
    if opts.limit.is_some() || opts.filters.first_set().is_some() {
        return false;
    }
    if opts
        .template
        .as_deref()
        .is_some_and(|t| Template::parse(t).is_err())
    {
        return false;
    }
    let paths = requested_paths(opts);
    let resolves =
        |on: &[JsonValue], p: &str| !on.is_empty() && validate_paths(on, [p], "--get").is_ok();
    if paths.is_empty() || paths.iter().any(|p| resolves(rows, p)) {
        return false;
    }
    let mut header = report.clone();
    detach(&mut header, rows_field);
    let header = std::slice::from_ref(&header);
    paths.iter().all(|p| resolves(header, p))
}

/// `emit` once the rows are out of `report`; `at` is where they go back.
/// `precut` reports rows a query engine's `--limit` already dropped, in the
/// same `limited` form a cut made here takes.
fn emit_rows(
    mut report: JsonValue,
    at: RowsAt<'_>,
    mut rows: Vec<JsonValue>,
    style: Style,
    opts: &OutputOpts,
    precut: Option<Cut>,
) -> Result<Emitted> {
    let template = opts.template.as_deref().map(Template::parse).transpose()?;
    let header = match at {
        RowsAt::Field(rows_field) if opts.rows.is_none() => Some(RowHeader {
            report: &report,
            rows_field,
        }),
        _ => None,
    };
    validate_shaping_paths(&rows, header, opts, template.as_ref())?;
    let warnings = template_warnings(template.as_ref(), &rows);
    if let Some(paths) = &opts.omit {
        let header = matches!(at, RowsAt::Field(_)).then_some(&report);
        validate_omit_paths(&rows, header, paths)?;
    }
    query::json_rows::filter(&mut rows, &opts.filters.predicates()?)?;

    let mut limited = precut;
    if let Some(n) = opts.limit
        && rows.len() > n
    {
        limited = Some(Cut {
            shown: n,
            total: rows.len(),
        });
        rows.truncate(n);
    }

    // A template reads only selected paths, as in `emit_one`.
    if let Some(paths) = &opts.select
        && template.is_none()
    {
        rows.iter_mut().for_each(|r| *r = project(r, paths));
    }
    let trims = opts.omit.is_some() || opts.max_chars.is_some();
    if trims {
        rows.iter_mut().for_each(|r| trim(r, opts));
    }

    let notice = limited.map(Cut::notice);
    let mut out = Vec::new();
    if opts.get.is_some() || template.is_some() {
        // A row lacking a plain `--get` path prints an empty line, as
        // `--template` renders a missing key, so output stays one line per
        // row. A `*` path prints one line per match instead, none for a row
        // without any.
        for r in &rows {
            match (&opts.get, &template) {
                (Some(path), _) if is_wildcard_path(path) => navigate_json_all(r, path)
                    .into_iter()
                    .for_each(|v| push_line(&mut out, &value_text(v))),
                (Some(path), _) => push_line(
                    &mut out,
                    &navigate_json(r, path).map(value_text).unwrap_or_default(),
                ),
                (None, Some(t)) => push_line(&mut out, &t.render(r)),
                (None, None) => {}
            }
        }
        return Ok(Emitted {
            stdout: out,
            notice,
            warnings,
        });
    }
    // The header is trimmed while its row slot is still empty, so no row is
    // walked twice. Omitting the row field itself drops the rows with it.
    if trims && matches!(at, RowsAt::Field(_)) {
        trim(&mut report, opts);
    }
    if opts.text_view {
        let text = match at {
            RowsAt::Top => text::render_rows(None, &rows),
            RowsAt::Field(path) => {
                let kept = row_slot(&mut report, at).is_some();
                detach(&mut report, path);
                text::render_rows(Some(&report), if kept { &rows } else { &[] })
            }
        };
        return Ok(Emitted {
            stdout: text.into_bytes(),
            notice,
            ..Emitted::default()
        });
    }
    if let Some(slot) = row_slot(&mut report, at) {
        *slot = rows;
    }

    match (at, limited.map(Cut::header)) {
        (RowsAt::Field(_), Some(l)) => {
            if let Some(obj) = report.as_object_mut() {
                obj.insert("limited".to_string(), l);
            }
        }
        (RowsAt::Top, Some(l)) if !opts.lines => {
            report = serde_json::json!({ "rows": report, "limited": l });
        }
        (RowsAt::Top, Some(l)) => {
            push_json(
                &mut out,
                &serde_json::json!({ "limited": l }),
                Style::Compact,
            )?;
        }
        (_, None) => {}
    }

    if opts.lines {
        for line in &lines_at(report, at) {
            push_json(&mut out, line, Style::Compact)?;
        }
    } else {
        push_json(&mut out, &report, style)?;
    }
    Ok(Emitted {
        stdout: out,
        ..Emitted::default()
    })
}

/// A stdout write refused because the reader closed the pipe, as `head` does
/// once it has its lines. `run` exits quietly with success on it; a broken
/// pipe anywhere else stays an error.
#[derive(Debug)]
struct StdoutClosed(std::io::Error);

impl std::fmt::Display for StdoutClosed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("stdout was closed by its reader")
    }
}

impl std::error::Error for StdoutClosed {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        Some(&self.0)
    }
}

/// Whether `err` comes from a stdout write the reader cut short.
pub(crate) fn is_stdout_closed(err: &anyhow::Error) -> bool {
    err.chain().any(|e| e.is::<StdoutClosed>())
}

/// Stdout, remembering the first write that failed with a broken pipe so
/// the caller can tell that failure apart from any other error its closure
/// returns, including one that wraps the `io::Error` (as `serde_json` does).
struct StdoutSink<W> {
    inner: W,
    closed: Option<std::io::Error>,
}

impl<W: Write> StdoutSink<W> {
    fn note<T>(&mut self, r: std::io::Result<T>) -> std::io::Result<T> {
        r.inspect_err(|e| {
            if e.kind() == std::io::ErrorKind::BrokenPipe && self.closed.is_none() {
                self.closed = Some(std::io::Error::new(e.kind(), e.to_string()));
            }
        })
    }
}

impl<W: Write> Write for StdoutSink<W> {
    fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
        let r = self.inner.write(buf);
        self.note(r)
    }

    fn flush(&mut self) -> std::io::Result<()> {
        let r = self.inner.flush();
        self.note(r)
    }
}

/// Run `f` against the installed invocation's stdout buffer, or locked
/// stdout without one, and flush it. When a write failed because the reader
/// went away, the error is `StdoutClosed` whatever `f` returned.
fn with_stdout<T>(f: impl FnOnce(&mut dyn Write) -> Result<T>) -> Result<T> {
    let mut f = Some(f);
    let buffered = crate::invocation::with_stdout_buffer(|buf| f.take().map(|f| with_sink(buf, f)));
    if let Some(Some(out)) = buffered {
        return out;
    }
    let Some(f) = f else {
        unreachable!("the stdout buffer took the writer and returned its result");
    };
    with_sink(std::io::stdout().lock(), f)
}

fn with_sink<W: Write, T>(inner: W, f: impl FnOnce(&mut dyn Write) -> Result<T>) -> Result<T> {
    let mut sink = StdoutSink {
        inner,
        closed: None,
    };
    let out = f(&mut sink).and_then(|out| {
        sink.flush()?;
        Ok(out)
    });
    match (out, sink.closed) {
        (Err(_), Some(io)) => Err(StdoutClosed(io).into()),
        (out, _) => out,
    }
}

fn write_stdout(bytes: &[u8]) -> Result<()> {
    if bytes.is_empty() {
        return Ok(());
    }
    write_stdout_parts(&[bytes])
}

/// Write `parts` to stdout through one buffer.
fn write_stdout_parts(parts: &[&[u8]]) -> Result<()> {
    with_stdout(|w| {
        let mut out = BufWriter::new(w);
        for part in parts {
            out.write_all(part)?;
        }
        out.flush()?;
        Ok(())
    })
}

/// Write `emitted`; the warnings and notice go straight to stderr rather than
/// through `io::advise!`, which stays silent when stderr is not a terminal.
fn write_emitted(emitted: Emitted, opts: &OutputOpts) -> Result<()> {
    write_stdout(&emitted.stdout)?;
    if opts.json_errors {
        return Ok(());
    }
    for warning in &emitted.warnings {
        crate::invocation::stderr_line(warning);
    }
    if let Some(notice) = emitted.notice {
        crate::invocation::stderr_line(notice);
    }
    Ok(())
}

fn write_json(v: &JsonValue, style: Style) -> Result<()> {
    let mut out = Vec::new();
    push_json(&mut out, v, style)?;
    write_stdout(&out)
}

pub(crate) fn print_json(v: &JsonValue) -> Result<()> {
    let o = opts();
    if o.is_inert() {
        return write_json(v, Style::Pretty);
    }
    write_emitted(emit_one(v, Style::Pretty, o)?, o)
}

/// Compact single-line `print_json` for read verbs: a shaping failure is an
/// error, as in `print_json`. Write envelopes use `print_json_compact`.
pub(crate) fn print_json_line(v: &JsonValue) -> Result<()> {
    let o = opts();
    if o.is_inert() {
        return write_json(v, Style::Compact);
    }
    write_emitted(emit_one(v, Style::Compact, o)?, o)
}

/// `print_json_compact`'s core. A shaping failure yields the unshaped value
/// and a warning instead of an error: this emitter carries write envelopes,
/// and an exit of 1 after a landed write invites a retry that applies it
/// twice. Under `json_errors` the warning is one compact JSON line, since
/// stderr then carries only JSON.
fn compact_lenient(
    v: &JsonValue,
    shape: Shape,
    opts: &OutputOpts,
) -> Result<(Emitted, Option<String>)> {
    let shaped = match shape {
        Shape::One => emit_one(v, Style::Compact, opts),
        Shape::Rows(_) => emit(v.clone(), shape, Style::Compact, opts),
    };
    match shaped {
        Ok(emitted) => Ok((emitted, None)),
        Err(err) => {
            let mut stdout = Vec::new();
            push_json(&mut stdout, v, Style::Compact)?;
            let message = format!("{err:#}; printed the unshaped output");
            let warning = if opts.json_errors {
                let kind = err
                    .downcast_ref::<crate::errors::TaggedError>()
                    .map_or("other", |t| t.kind.as_str());
                serde_json::json!({ "warning": { "kind": kind, "message": message } }).to_string()
            } else {
                format!("tomlctl: warning: {message}")
            };
            Ok((
                Emitted {
                    stdout,
                    ..Emitted::default()
                },
                Some(warning),
            ))
        }
    }
}

/// Run the query engine's streaming writer against stdout, or against a sink
/// under `-q` so its errors still decide the exit code. Under `--get` or
/// `--template` the caller takes the non-streaming path through
/// `print_query` instead.
pub(crate) fn stdout_stream<T>(f: impl FnOnce(&mut dyn Write) -> Result<T>) -> Result<T> {
    if opts().quiet {
        return f(&mut std::io::sink());
    }
    with_stdout(f)
}

/// Report on stderr a `--limit` cut that a query list's output has no place
/// for; withheld under `-q`, and under `--error-format json` as in
/// `write_emitted`.
fn report_cut(cut: Option<Cut>, opts: &OutputOpts) -> Result<()> {
    if opts.quiet {
        return Ok(());
    }
    let emitted = Emitted {
        notice: cut.map(Cut::notice),
        ..Emitted::default()
    };
    write_emitted(emitted, opts)
}

/// Whether the output options leave a query list free to stream: every
/// option the engine does not consume needs the whole row set.
pub(crate) fn streaming_allowed() -> bool {
    let o = opts();
    o.get.is_none()
        && o.template.is_none()
        && o.omit.is_none()
        && o.max_chars.is_none()
        && !o.text_view
}

/// The options that still apply to a query list's output once its engine
/// has consumed `--select`, `--limit`, `--lines` and the `--where*` filters,
/// which reach it through the list verb's merged `QueryArgs`. `lines` is the
/// engine's own line encoding, which this output has to reproduce when the
/// options kept it from streaming.
fn query_opts(opts: &OutputOpts, lines: bool) -> OutputOpts {
    OutputOpts {
        get: opts.get.clone(),
        template: opts.template.clone(),
        omit: opts.omit.clone(),
        max_chars: opts.max_chars,
        text_view: opts.text_view,
        quiet: opts.quiet,
        json_errors: opts.json_errors,
        lines,
        ..OutputOpts::default()
    }
}

/// A list verb's rows are its listed items, so `--rows` and `--header` have
/// nothing to reshape; refused rather than dropped by `query_opts`.
fn refuse_row_flags_on_list(opts: &OutputOpts) -> Result<()> {
    let flag = if opts.rows.is_some() {
        "--rows"
    } else if opts.header {
        "--header"
    } else {
        return Ok(());
    };
    Err(invalid(format!(
        "`{flag}` does not apply to a list verb: its rows are the listed items"
    )))
}

/// Emit a query list's engine output: rows when it is an array, one value
/// otherwise; `lines` writes a streamable shape one row per line. `cut` is
/// the rows the engine's `--limit` dropped: a `limited` header when
/// `in_band` (wrapping pretty rows, or leading the lines), a stderr notice
/// otherwise.
pub(crate) fn print_query(
    out: JsonValue,
    lines: bool,
    cut: Option<Cut>,
    in_band: bool,
) -> Result<()> {
    let o = query_opts(opts(), lines);
    let emitted = match out {
        JsonValue::Array(rows) if in_band && cut.is_some() && !o.quiet => emit_rows(
            JsonValue::Array(Vec::new()),
            RowsAt::Top,
            rows,
            Style::Pretty,
            &o,
            cut,
        )?,
        out => {
            let shape = if out.is_array() {
                Shape::Rows(Rows::Top)
            } else {
                Shape::One
            };
            let mut emitted = emit(out, shape, Style::Pretty, &o)?;
            if !in_band && !o.quiet && emitted.notice.is_none() {
                emitted.notice = cut.map(Cut::notice);
            }
            emitted
        }
    };
    write_emitted(emitted, &o)
}

/// Run `q` over `doc`'s `array` and emit the result: streamed line by line
/// when `--ndjson`/`--lines` meets a streamable shape and no output option
/// needs the whole row set, otherwise buffered through `emit_list_raw` or
/// `print_query`. A `--limit` cut of row or pluck output is reported per
/// `Query::cut_in_band`; an aggregate's is not reported.
pub(crate) fn print_query_list(doc: &toml::Value, array: &str, q: &query::Query) -> Result<()> {
    refuse_row_flags_on_list(opts())?;
    // Aggregation shapes ignore `--ndjson`: their output is one value. A
    // streamed `--pluck` mirrors `apply_pluck`'s null/missing drop, and under
    // `--raw` writes bare values per line.
    let line_rows = q.per_line() && q.shape.is_streamable();
    if line_rows && streaming_allowed() {
        let cut = stdout_stream(|mut w| query::run_streaming(doc, array, q, &mut w))?;
        if q.cut_in_band() {
            return Ok(());
        }
        return report_cut(cut, opts());
    }
    let (mut out, cut) = query::run_counted(doc, array, q)?;
    let cut = cut.filter(|_| q.shape.is_streamable());
    // The engine has already projected the rows, so a template below a
    // dotted `--select` path needs that path nested again.
    if q.select.is_some()
        && opts().template.is_some()
        && let JsonValue::Array(rows) = &mut out
    {
        rows.iter_mut().for_each(nest_selected);
    }
    if q.raw {
        emit_list_raw(&out, &q.shape)?;
        report_cut(cut, opts())
    } else {
        print_query(out, line_rows, cut, q.cut_in_band())
    }
}

/// Whether text output may be written: `false` under `-q`, an error for any
/// flag in `refused`.
fn text_allowed(opts: &OutputOpts, refused: &[&str]) -> Result<bool> {
    text_allowed_unless(opts, |f| refused.contains(&f))
}

/// `text_allowed` refusing every flag `shaping_flags` reports but
/// `--max-chars`, which the caller applies with `cap_text`, so a new shaping
/// flag is refused here without a second list to update.
fn unshaped_text_allowed(opts: &OutputOpts) -> Result<bool> {
    text_allowed_unless(opts, |f| f != "--max-chars")
}

/// The refusal names the command's JSON form when `JSON_FORMS` has one.
fn text_allowed_unless(opts: &OutputOpts, refuses: impl Fn(&str) -> bool) -> Result<bool> {
    if opts.quiet {
        return Ok(false);
    }
    if let Some(flag) = opts.shaping_flags().into_iter().find(|f| refuses(f)) {
        let instead = json_form(&opts.command)
            .map(|form| format!("; for JSON use {form}"))
            .unwrap_or_default();
        return Err(invalid(format!(
            "`{flag}` does not apply to this command's text output{instead}"
        )));
    }
    Ok(true)
}

/// `text` cut by `--max-chars` as one string, a trailing newline kept out of
/// the count and restored after the `…(+K)` marker.
fn cap_text<'a>(text: &'a str, opts: &OutputOpts) -> Cow<'a, str> {
    let Some(n) = opts.max_chars else {
        return Cow::Borrowed(text);
    };
    let (body, newline) = match text.strip_suffix('\n') {
        Some(body) => (body, "\n"),
        None => (text, ""),
    };
    match truncate_text(body, n) {
        Cow::Borrowed(_) => Cow::Borrowed(text),
        Cow::Owned(cut) => Cow::Owned(cut + newline),
    }
}

/// Write non-JSON output verbatim, cut by `--max-chars`; the caller supplies
/// any trailing newline.
pub(crate) fn print_text(text: &str) -> Result<()> {
    let o = opts();
    if unshaped_text_allowed(o)? {
        write_stdout(cap_text(text, o).as_bytes())?;
    }
    Ok(())
}

/// Build the `--dry-run` JSON envelope for `items remove --dry-run`
/// and `items apply --dry-run`. Kept separate from `emit_dry_run_plan` so the
/// envelope shape is testable without capturing stdout, mirroring the
/// scalar-side `build_dry_run_scalar_envelope` split. The shape is
/// a single compact JSON object:
///
/// ```text
/// {"ok":true,"dry_run":true,"would_change":{"kind":"items","added":N,"updated":N,"removed":N,"skipped":N,"ids":[...]},"...": "..."}
/// ```
///
/// `ids` is the concatenation `[...added, ...updated, ...removed]` in
/// that order, matching `MutationPlan::union_ids`. `N` values are plain
/// integer counts (not arrays) so the output stays stable and terse
/// across both dispatch arms. `skipped` surfaces the dedupe-skipped row
/// count from `MutationPlan.skipped`.
///
/// The `kind` discriminator — placed first inside `would_change` — lets
/// consumers branch on `would_change.kind` rather than on which
/// subcommand they invoked. Items-shape envelopes carry `kind:"items"`;
/// scalar-shape envelopes (built by `build_dry_run_scalar_envelope`)
/// carry `kind:"scalar"`. It is additive to the rest of the envelope:
/// consumers reading `added`/`updated`/`removed`/`skipped`/`ids` are
/// unaffected by it.
/// The common keys above are stable; commands may add further top-level fields.
pub(crate) fn build_dry_run_plan_envelope(plan: &MutationPlan) -> JsonValue {
    serde_json::json!({
        "ok": true,
        "dry_run": true,
        "would_change": {
            "kind": "items",
            "added": plan.added.len(),
            "updated": plan.updated.len(),
            "removed": plan.removed.len(),
            "skipped": plan.skipped.len(),
            "ids": plan.union_ids(),
        },
    })
}

/// Emit the `--dry-run` summary for `items remove --dry-run` and
/// `items apply --dry-run`. Thin I/O wrapper over
/// `build_dry_run_plan_envelope`; companion to `emit_dry_run_scalar`.
/// Both dry-run dispatch arms funnel through `print_json_compact` so the
/// compact-line format is byte-stable across every dry-run emitter.
pub(crate) fn emit_dry_run_plan(plan: &MutationPlan) -> Result<()> {
    let envelope = build_dry_run_plan_envelope(plan);
    print_json_compact(&envelope)
}

/// Compact single-line sibling of `print_json`, used for the `{"ok":true,...}`
/// terminal status lines emitted by write-path and dry-run dispatch arms.
/// Integration tests assert on these compact bytes with
/// `.contains(r#"{"ok":true,"added":N}"#)`, so the single-line form is
/// load-bearing. A shaping failure prints the unshaped value with a stderr
/// warning and returns `Ok` (see `compact_lenient`); a read verb that prints
/// compact JSON uses `print_json_line`, which fails instead.
pub(crate) fn print_json_compact(v: &JsonValue) -> Result<()> {
    let o = opts();
    if o.is_inert() {
        return write_json(v, Style::Compact);
    }
    let (emitted, warning) = compact_lenient(v, Shape::One, o)?;
    if let Some(w) = warning {
        crate::invocation::stderr_line(w);
    }
    write_emitted(emitted, o)
}

/// `print_json_compact` for a write envelope that carries per-row results in
/// one field, so `--select` / `--get` / `--template` / `--limit` act on those
/// rows and `--lines` emits the rest of the envelope as a header line first.
pub(crate) fn print_rows_compact(v: &JsonValue, rows: Rows) -> Result<()> {
    let o = opts();
    if o.is_inert() {
        return write_json(v, Style::Compact);
    }
    let (emitted, warning) = compact_lenient(v, Shape::Rows(rows), o)?;
    if let Some(w) = warning {
        crate::invocation::stderr_line(w);
    }
    write_emitted(emitted, o)
}

/// Where a report's rows sit, which is what `--lines` splits on.
#[derive(Clone, Copy)]
pub(crate) enum Rows {
    /// The report is the row array itself.
    Top,
    /// The rows are this field of the report object.
    Field(&'static str),
}

/// The `--lines` encoding of a report: with rows at a field, the rest of the
/// report as one header line first (so a truncated read keeps the totals and
/// hazards), omitted when it is an empty object; then one line per row. A
/// report that does not have the declared shape is one line.
fn lines_at(mut report: JsonValue, at: RowsAt<'_>) -> Vec<JsonValue> {
    let RowsAt::Field(path) = at else {
        return match report {
            JsonValue::Array(rows) => rows,
            report => vec![report],
        };
    };
    let Some(rows) = row_slot(&mut report, at).map(std::mem::take) else {
        return vec![report];
    };
    detach(&mut report, path);
    let mut lines = Vec::with_capacity(rows.len() + 1);
    if !report.as_object().is_some_and(serde_json::Map::is_empty) {
        lines.push(report);
    }
    lines.extend(rows);
    lines
}

/// Emit a read verb's report: pretty JSON, or under `--lines` the
/// `lines_at` encoding.
pub(crate) fn print_report(report: JsonValue, rows: Rows) -> Result<()> {
    let o = opts();
    write_emitted(emit(report, Shape::Rows(rows), Style::Pretty, o)?, o)
}

/// `print_report` for a top-level row array a query has already filtered:
/// every output option applies but the `--where*` filters, since a second
/// pass over rows a projection left a filtered field out of would drop them
/// all.
pub(crate) fn print_filtered_rows(rows: Vec<JsonValue>) -> Result<()> {
    let o = OutputOpts {
        filters: Default::default(),
        ..opts().clone()
    };
    let report = JsonValue::Array(rows);
    write_emitted(emit(report, Shape::Rows(Rows::Top), Style::Pretty, &o)?, &o)
}

/// The multi-id read contract: one row prints as the single object, any other
/// count as a top-level row array.
pub(crate) fn print_one_or_rows(mut rows: Vec<JsonValue>) -> Result<()> {
    if rows.len() == 1 {
        return print_json(&rows.remove(0));
    }
    print_report(JsonValue::Array(rows), Rows::Top)
}

/// `print_one_or_rows`, accepting each `--omit` path in `satisfied` that no
/// row carries rather than refusing it; one a row carries is still dropped.
pub(crate) fn print_one_or_rows_satisfied(
    mut rows: Vec<JsonValue>,
    satisfied: &[String],
) -> Result<()> {
    let o = opts();
    let Some(omit) = &o.omit else {
        return print_one_or_rows(rows);
    };
    let kept: Vec<String> = omit
        .iter()
        .filter(|p| !satisfied.contains(p) || validate_paths(&rows, [p.as_str()], "--omit").is_ok())
        .cloned()
        .collect();
    if kept.len() == omit.len() {
        return print_one_or_rows(rows);
    }
    let o = OutputOpts {
        omit: (!kept.is_empty()).then_some(kept),
        ..o.clone()
    };
    if rows.len() == 1 {
        let row = rows.remove(0);
        if o.is_inert() {
            return write_json(&row, Style::Pretty);
        }
        return write_emitted(emit_one(&row, Style::Pretty, &o)?, &o);
    }
    let report = JsonValue::Array(rows);
    write_emitted(emit(report, Shape::Rows(Rows::Top), Style::Pretty, &o)?, &o)
}

/// Every path `--select`, `--get`, `--template` and `--rows` name, so a verb
/// that builds its report in parts can build the parts they read.
pub(crate) fn requested_paths(opts: &OutputOpts) -> Vec<String> {
    let mut paths: Vec<String> = opts.select.iter().flatten().cloned().collect();
    paths.extend(opts.get.iter().cloned());
    if let Some(t) = opts
        .template
        .as_deref()
        .and_then(|t| Template::parse(t).ok())
    {
        paths.extend(t.paths().map(str::to_string));
    }
    paths.extend(opts.rows.iter().cloned());
    paths
}

/// Emit one bare-scalar value to stdout, followed by exactly one
/// trailing newline. The trailing `\n` is deliberate — bash `read -r N`
/// consumes up to a newline, so agents piping tomlctl output into
/// variable-binding shell loops expect every bare-value emission to end
/// in one. For the `--lines --raw --pluck` streaming path this helper is
/// NOT called per line (that path uses `query::emit_raw` directly into a
/// pre-locked writer for throughput); the semantics are the same.
///
/// The scalar-rendering rules live in `query::emit_raw` — this
/// helper is the I/O wrapper that adds stdout locking, buffering, and
/// the trailing newline. Keeping `emit_raw` in `query` keeps the module
/// layering honest (cli depends on query, not the reverse). `hint` picks the
/// remedy an array target's error advises; nothing is written on error.
pub(crate) fn print_raw_value(v: &JsonValue, hint: RawArrayHint) -> Result<()> {
    let o = opts();
    let print = unshaped_text_allowed(o)?;
    let rendered = query::emit_raw(v, hint)?;
    if !print {
        return Ok(());
    }
    write_stdout_parts(&[cap_text(&rendered, o).as_bytes(), b"\n"])
}

/// `items list --raw` dispatch-side wrapper. The per-shape
/// render logic lives in `ShapeDispatch::raw_emit` on `OutputShape`, so
/// adding a new shape variant forces one edit there rather than here PLUS
/// a second match on `shape` in this file. This function's only job
/// is the stdout lock + buffered write + trailing newline — the same
/// I/O discipline `print_raw_value` applies to a single scalar, but
/// called once with the shape-rendered bytes.
///
/// Called only when `q.raw` is set AND the caller did NOT take the
/// streaming path (which handles its own emission inline).
///
/// Error strings are load-bearing: the pluck N==0 and N>1 errors, and
/// the count-by / group-by errors, appear byte-for-byte in integration
/// tests. Those strings are pinned inside `ShapeDispatch::raw_emit` —
/// see the trait impl in `query.rs`.
pub(crate) fn emit_list_raw(v: &JsonValue, shape: &OutputShape) -> Result<()> {
    let o = opts();
    let print = text_allowed(o, &["--get", "--template", "--omit", "--text-view"])?;
    let capped;
    let v = match o.max_chars {
        Some(n) => {
            let mut c = v.clone();
            cap_strings(&mut c, n);
            capped = c;
            &capped
        }
        None => v,
    };
    let rendered = shape.raw_emit(v)?;
    if !print {
        return Ok(());
    }
    write_stdout_parts(&[rendered.as_bytes(), b"\n"])
}

/// Build the dry-run JSON envelope for a single-scalar mutation (`set` /
/// `set-json` `--dry-run`). Extracted from `emit_dry_run_scalar` so the
/// envelope shape is testable without capturing stdout. The shape is:
///
/// ```json
/// {"ok":true,"dry_run":true,"would_change":{"kind":"scalar","path":"<p>","old":<json|null>,"new":<json>}}
/// ```
///
/// `old_value: None` (auto-vivify case) renders as `"old": null`.
///
/// The `kind` discriminator — placed first inside `would_change` — lets
/// consumers branch on `would_change.kind` rather than on which
/// subcommand they invoked. Scalar-shape envelopes carry `kind:"scalar"`;
/// items-shape envelopes (built by `emit_dry_run_plan`) carry
/// `kind:"items"`. It is additive to the rest of the envelope: consumers
/// reading `path`/`old`/`new` are unaffected by it.
pub(crate) fn build_dry_run_scalar_envelope(plan: &ScalarMutationPlan) -> JsonValue {
    serde_json::json!({
        "ok": true,
        "dry_run": true,
        "would_change": {
            "kind": "scalar",
            "path": plan.path,
            "old": plan.old_value.clone().unwrap_or(JsonValue::Null),
            "new": plan.new_value,
        },
    })
}

/// Emit the `--dry-run` envelope for `set` / `set-json`. Companion to
/// `emit_dry_run_plan` (`items remove` / `items apply`); the two share
/// `print_json_compact` so the compact-line format is byte-stable across
/// every dry-run dispatch arm.
pub(crate) fn emit_dry_run_scalar(plan: &ScalarMutationPlan) -> Result<()> {
    let envelope = build_dry_run_scalar_envelope(plan);
    print_json_compact(&envelope)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn with(f: impl FnOnce(&mut OutputOpts)) -> OutputOpts {
        let mut o = OutputOpts::default();
        f(&mut o);
        o
    }

    fn out(report: JsonValue, shape: Shape, style: Style, o: &OutputOpts) -> String {
        String::from_utf8(emit(report, shape, style, o).unwrap().stdout).unwrap()
    }

    fn err(report: JsonValue, shape: Shape, o: &OutputOpts) -> String {
        format!("{:#}", emit(report, shape, Style::Pretty, o).unwrap_err())
    }

    fn rows3() -> JsonValue {
        json!([
            { "id": 1, "ref": "a", "deps": [2] },
            { "id": 2, "ref": "b" },
            { "id": 3, "ref": "c", "policy": { "mode": "m" } }
        ])
    }

    const TOP: Shape = Shape::Rows(Rows::Top);
    const FIELD: Shape = Shape::Rows(Rows::Field("items"));

    fn report_lines(report: JsonValue, rows: Rows) -> Vec<JsonValue> {
        lines_at(report, rows.into())
    }

    #[test]
    fn inert_options_keep_the_default_bytes() {
        let v = json!({ "a": [1, 2], "b": "x" });
        let o = OutputOpts::default();
        assert_eq!(
            out(v.clone(), Shape::One, Style::Pretty, &o),
            format!("{}\n", serde_json::to_string_pretty(&v).unwrap())
        );
        assert_eq!(
            out(v.clone(), Shape::One, Style::Compact, &o),
            format!("{}\n", serde_json::to_string(&v).unwrap())
        );
        assert_eq!(
            out(rows3(), TOP, Style::Pretty, &o),
            format!("{}\n", serde_json::to_string_pretty(&rows3()).unwrap())
        );
        assert!(opts().is_inert());
    }

    #[test]
    fn limit_applies_before_select_and_select_before_get() {
        let o = with(|o| {
            o.limit = Some(2);
            o.select = Some(vec!["ref".into()]);
            o.lines = true;
        });
        assert_eq!(
            out(rows3(), TOP, Style::Pretty, &o),
            "{\"limited\":{\"shown\":2,\"total\":3}}\n{\"ref\":\"a\"}\n{\"ref\":\"b\"}\n"
        );
        let o = with(|o| {
            o.limit = Some(1);
            o.get = Some("ref".into());
        });
        let e = emit(rows3(), TOP, Style::Pretty, &o).unwrap();
        assert_eq!(String::from_utf8(e.stdout).unwrap(), "a\n");
        assert_eq!(e.notice.as_deref(), Some("tomlctl: showing 1 of 3 rows"));
    }

    #[test]
    fn select_paths_are_validated_before_limit_cuts_rows() {
        let o = with(|o| {
            o.limit = Some(1);
            o.select = Some(vec!["policy.mode".into()]);
        });
        let s = out(rows3(), TOP, Style::Compact, &o);
        assert_eq!(s, "{\"rows\":[{}],\"limited\":{\"shown\":1,\"total\":3}}\n");
    }

    #[test]
    fn limited_header_on_a_field_report() {
        let report = json!({ "total": 3, "items": rows3() });
        let o = with(|o| {
            o.limit = Some(2);
            o.lines = true;
            o.select = Some(vec!["id".into()]);
        });
        assert_eq!(
            out(report.clone(), FIELD, Style::Pretty, &o),
            "{\"total\":3,\"limited\":{\"shown\":2,\"total\":3}}\n{\"id\":1}\n{\"id\":2}\n"
        );
        let o = with(|o| o.limit = Some(1));
        let pretty: JsonValue =
            serde_json::from_str(&out(report, FIELD, Style::Pretty, &o)).unwrap();
        assert_eq!(pretty["limited"], json!({ "shown": 1, "total": 3 }));
        assert_eq!(pretty["items"].as_array().unwrap().len(), 1);
    }

    #[test]
    fn limited_wraps_a_bare_array_in_pretty_mode() {
        let o = with(|o| o.limit = Some(2));
        let v: JsonValue = serde_json::from_str(&out(rows3(), TOP, Style::Pretty, &o)).unwrap();
        assert_eq!(v["limited"], json!({ "shown": 2, "total": 3 }));
        assert_eq!(v["rows"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn a_limit_that_cuts_nothing_adds_no_header() {
        let o = with(|o| {
            o.limit = Some(3);
            o.lines = true;
        });
        let e = emit(rows3(), TOP, Style::Pretty, &o).unwrap();
        assert_eq!(String::from_utf8(e.stdout).unwrap().lines().count(), 3);
        assert_eq!(e.notice, None);
    }

    #[test]
    fn template_rows_carry_the_truncation_notice() {
        let o = with(|o| {
            o.limit = Some(2);
            o.template = Some("{id}={ref}".into());
        });
        let e = emit(rows3(), TOP, Style::Pretty, &o).unwrap();
        assert_eq!(String::from_utf8(e.stdout).unwrap(), "1=a\n2=b\n");
        assert_eq!(e.notice.as_deref(), Some("tomlctl: showing 2 of 3 rows"));
    }

    #[test]
    fn limit_on_a_single_report_is_refused() {
        let o = with(|o| o.limit = Some(1));
        let msg = "`--limit` applies to row reports; this command prints a single object (use --get or --select)";
        assert_eq!(err(json!({ "a": 1 }), Shape::One, &o), msg);
        assert_eq!(err(json!({ "a": 1 }), FIELD, &o), msg);
    }

    #[test]
    fn select_keys_dotted_paths_by_the_path_string() {
        let o = with(|o| o.select = Some(vec!["policy.mode".into(), "deps.0".into()]));
        let v = json!({ "policy": { "mode": "m" }, "deps": [7], "x": 1 });
        assert_eq!(
            out(v, Shape::One, Style::Compact, &o),
            "{\"policy.mode\":\"m\",\"deps.0\":7}\n"
        );
    }

    #[test]
    fn select_omits_a_key_missing_from_some_rows() {
        let o = with(|o| {
            o.select = Some(vec!["id".into(), "deps".into()]);
            o.lines = true;
        });
        assert_eq!(
            out(rows3(), TOP, Style::Pretty, &o),
            "{\"id\":1,\"deps\":[2]}\n{\"id\":2}\n{\"id\":3}\n"
        );
    }

    #[test]
    fn select_keeps_a_path_no_row_carries_beside_one_that_matches() {
        let o = with(|o| {
            o.select = Some(vec!["id".into(), "promoted_to".into()]);
            o.lines = true;
        });
        assert_eq!(
            out(rows3(), TOP, Style::Pretty, &o),
            "{\"id\":1}\n{\"id\":2}\n{\"id\":3}\n"
        );
        let o = with(|o| o.select = Some(vec!["nope".into(), "also_nope".into()]));
        assert!(err(rows3(), TOP, &o).starts_with("--select path `nope` matches no field"));
    }

    #[test]
    fn an_unknown_path_lists_the_available_fields() {
        let o = with(|o| o.select = Some(vec!["nope".into()]));
        assert_eq!(
            err(rows3(), TOP, &o),
            "--select path `nope` matches no field; available fields: id, ref, deps, policy"
        );
        let o = with(|o| o.get = Some("nope".into()));
        assert!(err(json!({ "a": 1 }), Shape::One, &o).contains("available fields: a"));
        let o = with(|o| o.template = Some("{nope}".into()));
        assert!(err(rows3(), TOP, &o).starts_with("--template path `nope`"));
        let tag = emit(rows3(), TOP, Style::Pretty, &o).unwrap_err();
        let tag = tag.downcast_ref::<crate::errors::TaggedError>().unwrap();
        assert_eq!(tag.kind.as_str(), "validation");
    }

    #[test]
    fn an_empty_row_set_prints_its_empty_result() {
        for o in [
            with(|o| o.select = Some(vec!["class".into()])),
            with(|o| o.get = Some("class".into())),
            with(|o| o.template = Some("{class}".into())),
        ] {
            let e = emit(json!([]), TOP, Style::Pretty, &o).unwrap();
            let s = String::from_utf8(e.stdout).unwrap();
            assert!(s.is_empty() || s == "[]\n", "{s:?}");
            let report = json!({ "ok": true, "items": [] });
            emit(report, FIELD, Style::Pretty, &o).unwrap();
        }
    }

    #[test]
    fn get_spreads_an_array_on_a_single_report() {
        let o = with(|o| o.get = Some("files".into()));
        let v = json!({ "files": ["a.rs", "b.rs"], "n": 2 });
        assert_eq!(out(v, Shape::One, Style::Pretty, &o), "a.rs\nb.rs\n");
        let o = with(|o| o.get = Some("ref".into()));
        assert_eq!(
            out(json!({ "ref": "x" }), Shape::One, Style::Pretty, &o),
            "x\n"
        );
    }

    #[test]
    fn get_prints_one_line_per_row() {
        let o = with(|o| o.get = Some("deps".into()));
        assert_eq!(out(rows3(), TOP, Style::Pretty, &o), "[2]\n\n\n");
        let o = with(|o| o.get = Some("id".into()));
        let report = json!({ "total": 3, "items": rows3() });
        assert_eq!(out(report, FIELD, Style::Pretty, &o), "1\n2\n3\n");
    }

    #[test]
    fn lines_on_a_single_report_is_one_compact_line() {
        let o = with(|o| o.lines = true);
        assert_eq!(
            out(json!({ "a": [1, 2] }), Shape::One, Style::Pretty, &o),
            "{\"a\":[1,2]}\n"
        );
    }

    #[test]
    fn quiet_prints_nothing() {
        let o = with(|o| o.quiet = true);
        let e = emit(rows3(), TOP, Style::Pretty, &o).unwrap();
        assert!(e.stdout.is_empty() && e.notice.is_none());
        assert!(!unshaped_text_allowed(&o).unwrap());
    }

    #[test]
    fn quiet_refuses_every_other_flag() {
        type Setter = fn(&mut OutputOpts);
        let cases: [(Setter, &str); 5] = [
            (|o| o.select = Some(vec!["a".into()]), "--select"),
            (|o| o.limit = Some(1), "--limit"),
            (|o| o.lines = true, "--lines"),
            (|o| o.get = Some("a".into()), "--get"),
            (|o| o.template = Some("{a}".into()), "--template"),
        ];
        for (set, flag) in cases {
            let o = with(|o| {
                o.quiet = true;
                set(o);
            });
            let e = format!("{:#}", o.validate().unwrap_err());
            assert_eq!(e, format!("`-q` cannot be combined with `{flag}`"));
        }
    }

    #[test]
    fn get_conflicts_with_select_and_template() {
        let both = |f: fn(&mut OutputOpts)| format!("{:#}", with(f).validate().unwrap_err());
        assert_eq!(
            both(|o| {
                o.get = Some("a".into());
                o.select = Some(vec!["a".into()]);
            }),
            "`--get` cannot be combined with `--select`"
        );
        assert_eq!(
            both(|o| {
                o.get = Some("a".into());
                o.template = Some("{a}".into());
            }),
            "`--get` cannot be combined with `--template`"
        );
        assert!(with(|o| o.template = Some("{a".into())).validate().is_err());
        assert!(
            with(|o| {
                o.limit = Some(2);
                o.lines = true;
                o.get = Some("a".into());
            })
            .validate()
            .is_ok()
        );
    }

    #[test]
    fn template_renders_after_select_from_selected_paths_only() {
        let select = |paths: &[&str], t: &str| {
            with(|o| {
                o.select = Some(paths.iter().map(|p| p.to_string()).collect());
                o.template = Some(t.into());
            })
        };
        let o = select(&["id", "policy"], "{id}:{policy.mode}");
        o.validate().unwrap();
        assert_eq!(out(rows3(), TOP, Style::Pretty, &o), "1:\n2:\n3:m\n");
        let o = select(&["deps"], "{deps.0.ref}");
        o.validate().unwrap();
        assert_eq!(out(show_report(), Shape::One, Style::Pretty, &o), "a\n");

        let o = select(&["id"], "{id} {ref}");
        o.validate().unwrap();
        assert_eq!(out(rows3(), TOP, Style::Pretty, &o), "1 a\n2 b\n3 c\n");

        for (paths, t) in [(&["id"][..], "{*.ref}"), (&["deps.*.ref"][..], "{*.ref}")] {
            let msg = conflict(|o| *o = select(paths, t));
            assert!(
                msg.starts_with("--template path `*.ref` starts with `*`"),
                "{msg}"
            );
        }
    }

    #[test]
    fn nest_selected_spells_dotted_keys_out_for_a_template() {
        let mut row =
            json!({ "id": 1, "a.b.c": 3, "a.b": { "c": 3, "d": 4 }, "f.0": "x", "w.*.z": [1] });
        nest_selected(&mut row);
        assert_eq!(row["a"], json!({ "b": { "c": 3, "d": 4 } }));
        assert_eq!(row["f"], json!({ "0": "x" }));
        assert!(row.get("w").is_none());
        let t = Template::parse("{id} {a.b.d} {f.0}").unwrap();
        assert_eq!(t.render(&row), "1 4 x");
        let mut row = json!({ "files": ["x"], "files.0": "x", "s": "t", "s.k": 1 });
        nest_selected(&mut row);
        assert_eq!(row["files"], json!(["x"]));
        assert_eq!(row["s"], json!("t"));
    }

    #[test]
    fn validate_rejects_a_malformed_where_predicate() {
        type Setter = fn(&mut OutputOpts);
        let bad: [Setter; 8] = [
            |o| o.filters.where_regex = vec!["id=(".into()],
            |o| o.filters.where_eq = vec!["noequals".into()],
            |o| o.filters.where_eq = vec!["deps.*.ref=a".into()],
            |o| o.filters.where_eq = vec!["n=@int:x".into()],
            |o| o.filters.where_gt = vec!["at=@date:2026-13-45".into()],
            |o| o.filters.where_lte = vec!["f=@float:abc".into()],
            |o| o.filters.where_not = vec!["b=@bool:yes".into()],
            |o| o.filters.where_in = vec!["n=1,@int:two".into()],
        ];
        for f in bad {
            let o = with(f);
            assert!(o.validate().is_err(), "{:?}", o.filters);
        }
        let good: [Setter; 3] = [
            |o| o.filters.where_regex = vec!["id=^R".into()],
            |o| o.filters.where_eq = vec!["n=@int:3".into()],
            |o| o.filters.where_gte = vec!["at=@date:2026-01-15".into()],
        ];
        for f in good {
            let o = with(f);
            assert!(o.validate().is_ok(), "{:?}", o.filters);
        }
    }

    struct Failing(std::io::ErrorKind);

    impl Write for Failing {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::from(self.0))
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn only_a_broken_pipe_on_the_sink_reads_as_stdout_closed() {
        use std::io::ErrorKind::{BrokenPipe, PermissionDenied};
        let write = |kind| {
            with_sink(Failing(kind), |w| {
                w.write_all(b"x")?;
                Ok(())
            })
            .unwrap_err()
        };
        assert!(is_stdout_closed(&write(BrokenPipe)));
        assert!(!is_stdout_closed(&write(PermissionDenied)));
        let serde = with_sink(Failing(BrokenPipe), |w| {
            serde_json::to_writer(w, &json!({ "a": 1 }))?;
            Ok(())
        })
        .unwrap_err();
        assert!(is_stdout_closed(&serde));
        let elsewhere = with_sink(Vec::new(), |_| -> Result<()> {
            Err(std::io::Error::from(BrokenPipe).into())
        })
        .unwrap_err();
        assert!(!is_stdout_closed(&elsewhere));
    }

    #[test]
    fn compact_shaping_failure_prints_the_unshaped_value() {
        let v = json!({ "ok": true, "added": 1 });
        let o = with(|o| o.get = Some("missing".into()));
        let (e, warning) = compact_lenient(&v, Shape::One, &o).unwrap();
        assert_eq!(
            String::from_utf8(e.stdout).unwrap(),
            "{\"ok\":true,\"added\":1}\n"
        );
        assert!(warning.unwrap().contains("--get path `missing`"));
        let o = with(|o| o.limit = Some(1));
        let (_, warning) = compact_lenient(&v, Shape::One, &o).unwrap();
        assert!(warning.unwrap().contains(LIMIT_ON_ONE));
        let o = with(|o| o.get = Some("added".into()));
        let (e, warning) = compact_lenient(&v, Shape::One, &o).unwrap();
        assert_eq!(String::from_utf8(e.stdout).unwrap(), "1\n");
        assert!(warning.is_none());
    }

    #[test]
    fn strict_compact_shaping_failure_is_a_validation_error() {
        let v = json!({ "ok": true, "added": 1 });
        let o = with(|o| o.get = Some("missing".into()));
        let err = emit_one(&v, Style::Compact, &o).unwrap_err();
        let tagged = err.downcast_ref::<crate::errors::TaggedError>().unwrap();
        assert_eq!(tagged.kind.as_str(), "validation");
        let o = with(|o| o.lines = true);
        let e = emit_one(&json!({ "a": [1, 2] }), Style::Pretty, &o).unwrap();
        assert_eq!(String::from_utf8(e.stdout).unwrap(), "{\"a\":[1,2]}\n");
    }

    #[test]
    fn compact_rows_shape_the_row_field_and_stay_lenient() {
        let v = json!({
            "ok": true,
            "added": ["B-1"],
            "rows": [{ "line": 1, "action": "added", "id": "B-1" }]
        });
        let rows = Shape::Rows(Rows::Field("rows"));
        let o = with(|o| o.template = Some("{line} {action} {id}".into()));
        let (e, warning) = compact_lenient(&v, rows, &o).unwrap();
        assert_eq!(String::from_utf8(e.stdout).unwrap(), "1 added B-1\n");
        assert!(warning.is_none());
        let o = with(|o| o.lines = true);
        let (e, _) = compact_lenient(&v, rows, &o).unwrap();
        assert_eq!(
            String::from_utf8(e.stdout).unwrap(),
            "{\"ok\":true,\"added\":[\"B-1\"]}\n{\"line\":1,\"action\":\"added\",\"id\":\"B-1\"}\n"
        );
        let o = with(|o| o.get = Some("added".into()));
        let (e, warning) = compact_lenient(&v, rows, &o).unwrap();
        assert_eq!(String::from_utf8(e.stdout).unwrap(), "B-1\n");
        assert!(warning.is_none());
        let o = with(|o| o.get = Some("missing".into()));
        let (e, warning) = compact_lenient(&v, rows, &o).unwrap();
        assert_eq!(
            String::from_utf8(e.stdout).unwrap(),
            format!("{}\n", serde_json::to_string(&v).unwrap())
        );
        assert!(warning.unwrap().contains("--get path `missing`"));
    }

    #[test]
    fn compact_shaping_warning_is_json_under_json_errors() {
        let v = json!({ "ok": true });
        let o = with(|o| {
            o.get = Some("missing".into());
            o.json_errors = true;
        });
        let (_, warning) = compact_lenient(&v, Shape::One, &o).unwrap();
        let warning = warning.unwrap();
        assert!(!warning.contains('\n'), "{warning}");
        let parsed: JsonValue = serde_json::from_str(&warning).unwrap();
        assert_eq!(parsed["warning"]["kind"], "validation");
        let message = parsed["warning"]["message"].as_str().unwrap();
        assert!(message.starts_with("--get path `missing`"), "{message}");
        assert!(
            message.ends_with("; printed the unshaped output"),
            "{message}"
        );
    }

    #[test]
    fn empty_select_and_get_paths_are_refused() {
        let msg = |f: fn(&mut OutputOpts)| {
            let e = with(f).validate().unwrap_err();
            let tag = e.downcast_ref::<crate::errors::TaggedError>().unwrap();
            assert_eq!(tag.kind.as_str(), "validation");
            format!("{e:#}")
        };
        assert_eq!(
            msg(|o| o.select = Some(vec!["id".into(), String::new()])),
            "--select: empty path at position 2"
        );
        assert_eq!(
            msg(|o| o.select = Some(vec![])),
            "--select: empty path list"
        );
        assert_eq!(msg(|o| o.get = Some(String::new())), "--get: empty path");
    }

    #[test]
    fn text_output_refuses_shaping_flags() {
        let o = with(|o| o.lines = true);
        let e = unshaped_text_allowed(&o).unwrap_err();
        assert_eq!(
            format!("{e:#}"),
            "`--lines` does not apply to this command's text output"
        );
        assert!(text_allowed(&o, &["--get", "--template"]).unwrap());
        let o = with(|o| o.get = Some("a".into()));
        assert!(text_allowed(&o, &["--get", "--template"]).is_err());
    }

    #[test]
    fn query_output_ignores_engine_consumed_flags() {
        let o = query_opts(
            &with(|o| {
                o.select = Some(vec!["x".into()]);
                o.limit = Some(1);
                o.lines = true;
                o.get = Some("id".into());
            }),
            false,
        );
        assert_eq!(out(rows3(), TOP, Style::Pretty, &o), "1\n2\n3\n");
    }

    fn long_rows() -> JsonValue {
        json!([
            { "id": 1, "detail": "abcdefghij", "tags": ["0123456789"], "n": { "s": "xyzxyzxyz" } },
            { "id": 2, "detail": "short" }
        ])
    }

    #[test]
    fn max_chars_cuts_every_string_after_projection() {
        let o = with(|o| {
            o.max_chars = Some(4);
            o.lines = true;
        });
        assert_eq!(
            out(long_rows(), TOP, Style::Pretty, &o),
            "{\"id\":1,\"detail\":\"abcd…(+6)\",\"tags\":[\"0123…(+6)\"],\"n\":{\"s\":\"xyzx…(+5)\"}}\n\
             {\"id\":2,\"detail\":\"shor…(+1)\"}\n"
        );
        let o = with(|o| {
            o.max_chars = Some(3);
            o.select = Some(vec!["detail".into()]);
        });
        assert_eq!(
            out(long_rows(), TOP, Style::Compact, &o),
            "[{\"detail\":\"abc…(+7)\"},{\"detail\":\"sho…(+2)\"}]\n"
        );
    }

    #[test]
    fn max_chars_caps_get_output_and_the_header() {
        let o = with(|o| {
            o.max_chars = Some(2);
            o.get = Some("detail".into());
        });
        assert_eq!(
            out(long_rows(), TOP, Style::Pretty, &o),
            "ab…(+8)\nsh…(+3)\n"
        );
        let o = with(|o| {
            o.max_chars = Some(2);
            o.get = Some("title".into());
        });
        assert_eq!(
            out(json!({ "title": "héllo" }), Shape::One, Style::Pretty, &o),
            "hé…(+3)\n"
        );
        let report = json!({ "note": "header text", "items": long_rows() });
        let o = with(|o| {
            o.max_chars = Some(3);
            o.lines = true;
            o.select = Some(vec!["id".into()]);
        });
        assert_eq!(
            out(report, FIELD, Style::Pretty, &o),
            "{\"note\":\"hea…(+8)\"}\n{\"id\":1}\n{\"id\":2}\n"
        );
    }

    #[test]
    fn omit_drops_paths_from_rows_and_the_header() {
        let o = with(|o| {
            o.omit = Some(vec!["detail".into(), "n.s".into(), "note".into()]);
            o.lines = true;
        });
        let report = json!({ "note": "x", "total": 2, "items": long_rows() });
        assert_eq!(
            out(report, FIELD, Style::Pretty, &o),
            "{\"total\":2}\n{\"id\":1,\"tags\":[\"0123456789\"],\"n\":{}}\n{\"id\":2}\n"
        );
        let o = with(|o| o.omit = Some(vec!["deps.*.files".into(), "title".into()]));
        assert_eq!(
            out(show_report(), Shape::One, Style::Compact, &o),
            "{\"id\":3,\"deps\":[{\"id\":1,\"ref\":\"a\"},{\"id\":2,\"ref\":\"b\"}]}\n"
        );
    }

    #[test]
    fn omit_refuses_a_path_nothing_carries() {
        let o = with(|o| o.omit = Some(vec!["nope".into()]));
        let e = emit(long_rows(), TOP, Style::Pretty, &o).unwrap_err();
        assert_eq!(tag(&e), "validation");
        assert_eq!(
            format!("{e:#}"),
            "--omit path `nope` matches no field; available fields: id, detail, tags, n"
        );
        assert!(
            err(show_report(), Shape::One, &o).starts_with("--omit path `nope` matches no field")
        );
        let report = json!({ "note": "x", "items": long_rows() });
        let o = with(|o| o.omit = Some(vec!["note".into()]));
        emit(report, FIELD, Style::Pretty, &o).unwrap();
    }

    #[test]
    fn query_output_keeps_omit_and_max_chars() {
        let o = query_opts(
            &with(|o| {
                o.omit = Some(vec!["n".into(), "tags".into()]);
                o.max_chars = Some(1);
                o.limit = Some(1);
            }),
            true,
        );
        assert_eq!(
            out(long_rows(), TOP, Style::Pretty, &o),
            "{\"id\":1,\"detail\":\"a…(+9)\"}\n{\"id\":2,\"detail\":\"s…(+4)\"}\n"
        );
    }

    #[test]
    fn report_lines_lead_with_the_header_then_one_row_per_line() {
        let report = json!({ "rows": [{ "a": 1 }, { "a": 2 }], "total": 2, "ok": true });
        assert_eq!(
            report_lines(report, Rows::Field("rows")),
            [
                json!({ "total": 2, "ok": true }),
                json!({ "a": 1 }),
                json!({ "a": 2 })
            ]
        );
    }

    #[test]
    fn report_lines_omit_an_empty_header_and_split_a_bare_array() {
        assert_eq!(
            report_lines(json!({ "rows": [[1, 2], [3]] }), Rows::Field("rows")),
            [json!([1, 2]), json!([3])]
        );
        assert_eq!(
            report_lines(json!([{ "a": 1 }, { "a": 2 }]), Rows::Top),
            [json!({ "a": 1 }), json!({ "a": 2 })]
        );
        assert_eq!(report_lines(json!([]), Rows::Top), [] as [JsonValue; 0]);
    }

    #[test]
    fn report_lines_keep_an_off_shape_report_whole() {
        let report = json!({ "rows": null, "total": 0 });
        assert_eq!(report_lines(report.clone(), Rows::Field("rows")), [report]);
        assert_eq!(
            report_lines(json!({ "a": 1 }), Rows::Top),
            [json!({ "a": 1 })]
        );
    }

    #[test]
    fn emit_dry_run_scalar_envelope_shape() {
        let plan = ScalarMutationPlan {
            path: "foo.bar".to_string(),
            old_value: Some(serde_json::json!("old")),
            new_value: serde_json::json!("new"),
        };
        let env = build_dry_run_scalar_envelope(&plan);
        // Compact-serialised form must match the documented envelope byte
        // for byte. `serde_json` is built with `preserve_order` (Cargo.toml),
        // so insertion order in the `json!` macro is the on-wire order.
        // `kind` is the first field inside `would_change`.
        let s = serde_json::to_string(&env).unwrap();
        assert_eq!(
            s,
            r#"{"ok":true,"dry_run":true,"would_change":{"kind":"scalar","path":"foo.bar","old":"old","new":"new"}}"#
        );
        // Pin the discriminator independent of byte-for-byte order, so a
        // future cosmetic key reorder still leaves the contract intact.
        assert_eq!(env["would_change"]["kind"], serde_json::json!("scalar"));
    }

    #[test]
    fn emit_dry_run_scalar_envelope_renders_missing_old_as_null() {
        let plan = ScalarMutationPlan {
            path: "foo.absent".to_string(),
            old_value: None,
            new_value: serde_json::json!(42),
        };
        let env = build_dry_run_scalar_envelope(&plan);
        let s = serde_json::to_string(&env).unwrap();
        assert_eq!(
            s,
            r#"{"ok":true,"dry_run":true,"would_change":{"kind":"scalar","path":"foo.absent","old":null,"new":42}}"#
        );
        assert_eq!(env["would_change"]["kind"], serde_json::json!("scalar"));
    }

    /// Shape test for the items-side dry-run envelope, mirroring the
    /// scalar-side test above. Pins the on-wire byte order (insertion
    /// order is preserved by serde_json's `preserve_order` feature in
    /// Cargo.toml) and the `kind:"items"` discriminator.
    #[test]
    fn build_dry_run_plan_envelope_shape() {
        let plan = MutationPlan {
            // The envelope builder reads only `added`/`updated`/`removed`/
            // `skipped`/`union_ids()`; `new_doc` content is irrelevant to
            // this shape test, so any cheap `toml::Value` constructs it.
            new_doc: toml::Value::Integer(0),
            added: vec!["A1".to_string()],
            updated: vec!["U1".to_string(), "U2".to_string()],
            removed: vec!["R1".to_string()],
            skipped: vec![],
        };
        let env = build_dry_run_plan_envelope(&plan);
        let s = serde_json::to_string(&env).unwrap();
        assert_eq!(
            s,
            r#"{"ok":true,"dry_run":true,"would_change":{"kind":"items","added":1,"updated":2,"removed":1,"skipped":0,"ids":["A1","U1","U2","R1"]}}"#
        );
        // Pin the discriminator independent of byte-for-byte order, so a
        // future cosmetic key reorder still leaves the contract intact.
        assert_eq!(env["would_change"]["kind"], serde_json::json!("items"));
    }

    #[test]
    fn dry_run_plan_envelope_counts_id_less_rows_without_listing_them() {
        let plan = MutationPlan {
            new_doc: toml::Value::Integer(0),
            added: vec![String::new(), String::new()],
            updated: vec![],
            removed: vec![],
            skipped: vec![],
        };
        let env = build_dry_run_plan_envelope(&plan);
        assert_eq!(env["would_change"]["added"], serde_json::json!(2));
        assert_eq!(env["would_change"]["ids"], serde_json::json!([]));
    }

    fn conflict(f: impl FnOnce(&mut OutputOpts)) -> String {
        let e = with(f).validate().unwrap_err();
        let tag = e.downcast_ref::<crate::errors::TaggedError>().unwrap();
        assert_eq!(tag.kind.as_str(), "validation");
        format!("{e:#}")
    }

    #[test]
    fn global_flag_conflict_rows_with_header() {
        assert_eq!(
            conflict(|o| {
                o.rows = Some("deps".into());
                o.header = true;
            }),
            "`--rows` cannot be combined with `--header`"
        );
        assert!(with(|o| o.rows = Some("deps".into())).validate().is_ok());
        assert!(with(|o| o.header = true).validate().is_ok());
    }

    #[test]
    fn global_flag_conflict_omit_with_select_get_and_template() {
        type Setter = fn(&mut OutputOpts);
        let cases: [(Setter, &str); 3] = [
            (|o| o.select = Some(vec!["a".into()]), "--select"),
            (|o| o.get = Some("a".into()), "--get"),
            (|o| o.template = Some("{a}".into()), "--template"),
        ];
        for (set, flag) in cases {
            let msg = conflict(|o| {
                o.omit = Some(vec!["b".into()]);
                set(o);
            });
            assert_eq!(msg, format!("`--omit` cannot be combined with `{flag}`"));
        }
        assert!(
            with(|o| {
                o.omit = Some(vec!["b".into()]);
                o.max_chars = Some(10);
                o.limit = Some(1);
                o.lines = true;
            })
            .validate()
            .is_ok()
        );
    }

    #[test]
    fn global_flag_conflict_quiet_with_each_new_flag() {
        type Setter = fn(&mut OutputOpts);
        let cases: [(Setter, &str); 7] = [
            (|o| o.rows = Some("deps".into()), "--rows"),
            (|o| o.header = true, "--header"),
            (|o| o.max_chars = Some(5), "--max-chars"),
            (|o| o.omit = Some(vec!["a".into()]), "--omit"),
            (|o| o.filters.where_eq = vec!["a=1".into()], "--where"),
            (|o| o.filters.where_not = vec!["a=1".into()], "--where-not"),
            (
                |o| o.filters.where_regex = vec!["a=x".into()],
                "--where-regex",
            ),
        ];
        for (set, flag) in cases {
            let msg = conflict(|o| {
                o.quiet = true;
                set(o);
            });
            assert_eq!(msg, format!("`-q` cannot be combined with `{flag}`"));
        }
    }

    #[test]
    fn global_flag_conflict_empty_omit_and_rows_paths() {
        assert_eq!(
            conflict(|o| o.omit = Some(vec!["a".into(), String::new()])),
            "--omit: empty path at position 2"
        );
        assert_eq!(
            conflict(|o| o.omit = Some(vec![])),
            "--omit: empty path list"
        );
        assert_eq!(
            conflict(|o| o.rows = Some(String::new())),
            "--rows: empty path"
        );
    }

    #[test]
    fn global_flags_are_refused_on_text_output() {
        let o = with(|o| o.filters.where_has = vec!["a".into()]);
        let e = unshaped_text_allowed(&o).unwrap_err();
        assert_eq!(
            format!("{e:#}"),
            "`--where-has` does not apply to this command's text output"
        );
        let o = with(|o| o.max_chars = Some(3));
        assert!(unshaped_text_allowed(&o).unwrap());
    }

    #[test]
    fn max_chars_text_cuts_the_whole_text_and_keeps_its_newline() {
        let o = with(|o| o.max_chars = Some(5));
        assert_eq!(cap_text("abcdefgh\n", &o), "abcde…(+3)\n");
        assert_eq!(cap_text("abcdefgh", &o), "abcde…(+3)");
        assert!(matches!(cap_text("abcde\n", &o), Cow::Borrowed("abcde\n")));
        let o = with(|_| {});
        assert!(matches!(cap_text("abcdefgh\n", &o), Cow::Borrowed(_)));
    }

    #[test]
    fn max_chars_text_leaves_select_refused_naming_the_json_form() {
        let o = with(|o| {
            o.max_chars = Some(5);
            o.select = Some(vec!["id".into()]);
            o.command = command_words(["--max-chars", "5", "plan", "view", "--slug", "s"]);
        });
        let e = format!("{:#}", unshaped_text_allowed(&o).unwrap_err());
        assert_eq!(
            e,
            "`--select` does not apply to this command's text output; for JSON use `plan view --for digest`, or `tasks show <id> --with spec` for one task"
        );
        let o = with(|o| {
            o.select = Some(vec!["id".into()]);
            o.command = command_words(["plan", "check", "--slug", "s"]);
        });
        let e = format!("{:#}", unshaped_text_allowed(&o).unwrap_err());
        assert_eq!(e, "`--select` does not apply to this command's text output");
    }

    #[test]
    fn command_words_skip_flags_and_global_values() {
        assert_eq!(
            command_words(["--get", "id", "--where=a=b", "json", "get", "f", "--raw"]),
            ["json", "get", "f"]
        );
        assert_eq!(
            command_words(["--where-in", "a=b", "--error-format", "json", "get", "f"]),
            ["get", "f"]
        );
    }

    #[test]
    fn command_words_skip_every_value_taking_global() {
        crate::test_support::on_cli_stack(|| {
            use clap::CommandFactory as _;
            let root = crate::cli::Cli::command();
            let mut taking: Vec<String> = root
                .get_arguments()
                .filter(|a| a.is_global_set() && a.get_action().takes_values())
                .filter_map(|a| a.get_long().map(|l| format!("--{l}")))
                .collect();
            taking.sort();
            let mut known: Vec<String> = GLOBAL_VALUE_FLAGS
                .iter()
                .chain(WhereFilters::FLAGS.iter())
                .map(|f| f.to_string())
                .collect();
            known.sort();
            assert_eq!(taking, known);
        });
    }

    #[test]
    fn template_implies_select_extends_the_selection() {
        let mut o = with(|o| {
            o.select = Some(vec!["id".into()]);
            o.template = Some("{id} {title:10} {deps.*.ref} {policy.mode}".into());
        });
        o.validate().unwrap();
        o.imply_template_select();
        assert_eq!(
            o.select.as_deref().unwrap(),
            ["id", "title", "deps", "policy.mode"]
        );
    }

    #[test]
    fn template_implies_select_renders_unselected_paths() {
        let o = with(|o| {
            o.select = Some(vec!["id".into()]);
            o.template = Some("{id}:{ref}".into());
        });
        o.validate().unwrap();
        assert_eq!(out(rows3(), TOP, Style::Pretty, &o), "1:a\n2:b\n3:c\n");
    }

    #[test]
    fn template_implies_select_refuses_a_leading_wildcard() {
        let o = with(|o| {
            o.select = Some(vec!["id".into()]);
            o.template = Some("{*.ref}".into());
        });
        let e = format!("{:#}", o.validate().unwrap_err());
        assert!(
            e.starts_with("--template path `*.ref` starts with `*`"),
            "{e}"
        );
    }

    fn notes() -> JsonValue {
        json!({ "tasks": [{ "id": 1, "title": "a" }, { "id": 2, "title": "b" }] })
    }

    #[test]
    fn rows_alias_names_the_row_set_field_in_select_get_and_template() {
        let o = with(|o| o.get = Some("rows.*.id".into()));
        assert_eq!(out(notes(), Shape::One, Style::Pretty, &o), "1\n2\n");
        let o = with(|o| o.template = Some("{rows.1.title}".into()));
        assert_eq!(out(notes(), Shape::One, Style::Pretty, &o), "b\n");
        let o = with(|o| {
            o.select = Some(vec!["rows".into()]);
            o.lines = true;
        });
        assert_eq!(
            out(notes(), Shape::One, Style::Pretty, &o),
            "{\"rows\":[{\"id\":1,\"title\":\"a\"},{\"id\":2,\"title\":\"b\"}]}\n"
        );
    }

    #[test]
    fn rows_alias_reroots_on_the_row_set_field() {
        let o = with(|o| {
            o.rows = Some("rows".into());
            o.get = Some("title".into());
        });
        assert_eq!(out(notes(), Shape::One, Style::Pretty, &o), "a\nb\n");
        let o = with(|o| {
            o.rows = Some("rows".into());
            o.get = Some("id".into());
        });
        let report = json!({ "total": 3, "items": rows3() });
        assert_eq!(out(report, FIELD, Style::Pretty, &o), "1\n2\n3\n");
    }

    #[test]
    fn rows_alias_defers_to_a_real_rows_field_and_needs_one_array() {
        let own = json!({ "rows": [1], "tasks": [2] });
        let o = with(|o| o.get = Some("rows".into()));
        assert_eq!(out(own, Shape::One, Style::Pretty, &o), "1\n");
        let two = json!({ "a": [1], "b": [2] });
        assert!(err(two, Shape::One, &o).contains("matches no field"));
    }

    fn show_report() -> JsonValue {
        json!({
            "id": 3,
            "title": "t",
            "deps": [
                { "id": 1, "ref": "a", "files": ["x.rs", "y.rs"] },
                { "id": 2, "ref": "b", "files": ["z.rs"] }
            ]
        })
    }

    fn tag(e: &anyhow::Error) -> &'static str {
        e.downcast_ref::<crate::errors::TaggedError>()
            .map_or("untagged", |t| t.kind.as_str())
    }

    #[test]
    fn rows_reroots_a_single_report_onto_a_nested_array() {
        let o = with(|o| {
            o.rows = Some("deps".into());
            o.get = Some("ref".into());
        });
        assert_eq!(out(show_report(), Shape::One, Style::Pretty, &o), "a\nb\n");
        let o = with(|o| {
            o.rows = Some("deps".into());
            o.lines = true;
            o.select = Some(vec!["id".into()]);
        });
        assert_eq!(
            out(show_report(), Shape::One, Style::Pretty, &o),
            "{\"id\":3,\"title\":\"t\"}\n{\"id\":1}\n{\"id\":2}\n"
        );
        let o = with(|o| {
            o.rows = Some("deps".into());
            o.limit = Some(1);
        });
        let v: JsonValue =
            serde_json::from_str(&out(show_report(), Shape::One, Style::Compact, &o)).unwrap();
        assert_eq!(
            v["deps"],
            json!([{ "id": 1, "ref": "a", "files": ["x.rs", "y.rs"] }])
        );
        assert_eq!(v["limited"], json!({ "shown": 1, "total": 2 }));
    }

    #[test]
    fn rows_takes_a_dotted_path() {
        let report = json!({ "ok": true, "plan": { "n": 2, "steps": [{ "s": 1 }, { "s": 2 }] } });
        let o = with(|o| {
            o.rows = Some("plan.steps".into());
            o.lines = true;
        });
        assert_eq!(
            out(report, Shape::One, Style::Pretty, &o),
            "{\"ok\":true,\"plan\":{\"n\":2}}\n{\"s\":1}\n{\"s\":2}\n"
        );
    }

    #[test]
    fn rows_on_a_row_report_is_refused_unless_it_names_the_row_field() {
        let o = with(|o| o.rows = Some("deps".into()));
        let report = json!({ "total": 3, "items": rows3() });
        let e = emit(report.clone(), FIELD, Style::Pretty, &o).unwrap_err();
        assert_eq!(tag(&e), "validation");
        assert_eq!(
            format!("{e:#}"),
            "`--rows` applies to a single-object report; this report's rows are already its `items` field"
        );
        assert!(err(rows3(), TOP, &o).ends_with("this report is already a row array"));

        let same = |f: fn(&mut OutputOpts)| {
            let mut redundant = with(f);
            redundant.rows = Some("items".into());
            assert_eq!(
                out(report.clone(), FIELD, Style::Pretty, &redundant),
                out(report.clone(), FIELD, Style::Pretty, &with(f)),
            );
        };
        same(|_| {});
        same(|o| o.lines = true);
        same(|o| {
            o.limit = Some(1);
            o.get = Some("ref".into());
        });
        let o = with(|o| {
            o.rows = Some("items".into());
            o.get = Some("total".into());
        });
        assert_eq!(out(report, FIELD, Style::Pretty, &o), "3\n");
    }

    #[test]
    fn rows_must_name_one_array() {
        let msg = |path: &str| {
            let o = with(|o| o.rows = Some(path.into()));
            let e = emit(show_report(), Shape::One, Style::Pretty, &o).unwrap_err();
            assert_eq!(tag(&e), "validation");
            format!("{e:#}")
        };
        assert_eq!(
            msg("title"),
            "--rows path `title` is not an array (found string)"
        );
        assert!(
            msg("nope").starts_with(
                "--rows path `nope` matches no field; available fields: id, title, deps"
            )
        );
        assert!(msg("deps.*.files").contains("`*` is not allowed"));
    }

    #[test]
    fn header_shapes_the_report_minus_its_rows() {
        let report = json!({ "verdict": "novel", "dedup_id": "d1", "items": rows3() });
        let o = with(|o| {
            o.header = true;
            o.get = Some("verdict".into());
        });
        assert_eq!(out(report.clone(), FIELD, Style::Pretty, &o), "novel\n");
        let o = with(|o| o.header = true);
        assert_eq!(
            out(report.clone(), FIELD, Style::Compact, &o),
            "{\"verdict\":\"novel\",\"dedup_id\":\"d1\"}\n"
        );
        let o = with(|o| {
            o.header = true;
            o.get = Some("id".into());
        });
        assert!(err(report, FIELD, &o).starts_with("--get path `id` matches no field"));
    }

    #[test]
    fn header_fallback_reads_a_header_only_path_without_header() {
        let report = json!({ "verdict": "novel", "dedup_id": "d1", "items": rows3() });
        let o = with(|o| o.get = Some("verdict".into()));
        assert_eq!(out(report.clone(), FIELD, Style::Pretty, &o), "novel\n");
        let o = with(|o| o.select = Some(vec!["verdict".into(), "dedup_id".into()]));
        assert_eq!(
            out(report.clone(), FIELD, Style::Compact, &o),
            "{\"verdict\":\"novel\",\"dedup_id\":\"d1\"}\n"
        );
        let o = with(|o| o.template = Some("{verdict} {dedup_id}".into()));
        assert_eq!(out(report.clone(), FIELD, Style::Pretty, &o), "novel d1\n");
        let empty = json!({ "ok": true, "items": [] });
        let o = with(|o| o.get = Some("ok".into()));
        assert_eq!(out(empty, FIELD, Style::Pretty, &o), "true\n");
    }

    #[test]
    fn header_fallback_leaves_a_path_any_row_carries_on_the_rows() {
        let report = json!({ "ref": "header", "verdict": "novel", "items": rows3() });
        let o = with(|o| o.get = Some("ref".into()));
        assert_eq!(out(report.clone(), FIELD, Style::Pretty, &o), "a\nb\nc\n");
        let o = with(|o| o.select = Some(vec!["ref".into(), "verdict".into()]));
        let shown = out(report, FIELD, Style::Compact, &o);
        assert!(shown.contains("\"items\":[{\"ref\":\"a\"}"), "{shown}");
    }

    #[test]
    fn header_fallback_is_refused_under_where_or_limit() {
        let report = json!({ "verdict": "novel", "items": rows3() });
        let hint = "; it is a header field — add --header";
        let get = |f: fn(&mut OutputOpts)| {
            let mut o = with(f);
            o.get = Some("verdict".into());
            o
        };
        assert_eq!(
            err(report.clone(), FIELD, &get(|o| o.limit = Some(1))),
            format!(
                "--get path `verdict` matches no field; available fields: id, ref, deps, policy{hint}"
            )
        );
        let o = get(|o| o.filters.where_eq = vec!["ref=a".into()]);
        assert!(err(report.clone(), FIELD, &o).ends_with(hint));
        let o = with(|o| {
            o.limit = Some(1);
            o.template = Some("{verdict}".into());
        });
        assert!(err(report.clone(), FIELD, &o).ends_with(hint));
        for path in ["nope", "items", "items.id"] {
            let o = with(|o| o.get = Some(path.into()));
            assert!(
                !err(report.clone(), FIELD, &o).contains("--header"),
                "{path}"
            );
        }
        let o = with(|o| {
            o.rows = Some("items".into());
            o.get = Some("verdict".into());
        });
        let e = err(report, Shape::One, &o);
        assert!(
            e.starts_with("--get path `verdict` matches no field"),
            "{e}"
        );
        assert!(!e.contains("--header"), "{e}");
    }

    #[test]
    fn header_is_refused_on_a_bare_row_array_and_returns_a_single_report() {
        let o = with(|o| o.header = true);
        let e = emit(rows3(), TOP, Style::Pretty, &o).unwrap_err();
        assert_eq!(tag(&e), "validation");
        assert_eq!(format!("{e:#}"), HEADER_ON_TOP);
        let plain = OutputOpts::default();
        for shape in [Shape::One, FIELD] {
            assert_eq!(
                out(show_report(), shape, Style::Compact, &o),
                out(show_report(), shape, Style::Compact, &plain)
            );
        }
        let o = with(|o| {
            o.header = true;
            o.get = Some("title".into());
        });
        assert_eq!(out(show_report(), Shape::One, Style::Pretty, &o), "t\n");
    }

    #[test]
    fn where_filters_rows_before_limit_counts_them() {
        let o = with(|o| {
            o.filters.where_not = vec!["ref=a".into()];
            o.limit = Some(1);
            o.get = Some("id".into());
        });
        let e = emit(rows3(), TOP, Style::Pretty, &o).unwrap();
        assert_eq!(String::from_utf8(e.stdout).unwrap(), "2\n");
        assert_eq!(e.notice.as_deref(), Some("tomlctl: showing 1 of 2 rows"));
        let o = with(|o| {
            o.filters.where_eq = vec!["deps=2".into()];
            o.get = Some("ref".into());
        });
        assert_eq!(out(rows3(), TOP, Style::Pretty, &o), "a\n");
        let o = with(|o| {
            o.rows = Some("deps".into());
            o.filters.where_eq = vec!["files=z.rs".into()];
            o.get = Some("ref".into());
        });
        assert_eq!(out(show_report(), Shape::One, Style::Pretty, &o), "b\n");
    }

    #[test]
    fn where_on_a_single_report_without_rows_names_rows() {
        let o = with(|o| o.filters.where_has = vec!["deps".into()]);
        let e = emit(show_report(), Shape::One, Style::Pretty, &o).unwrap_err();
        assert_eq!(tag(&e), "validation");
        let msg = format!("{e:#}");
        assert!(
            msg.starts_with("`--where-has` applies to row reports"),
            "{msg}"
        );
        assert!(msg.contains("--rows"), "{msg}");
        let (e, warning) = compact_lenient(&json!({ "ok": true }), Shape::One, &o).unwrap();
        assert_eq!(String::from_utf8(e.stdout).unwrap(), "{\"ok\":true}\n");
        assert!(
            warning
                .unwrap()
                .contains("`--where-has` applies to row reports")
        );
    }

    #[test]
    fn wildcard_get_prints_each_match() {
        let o = with(|o| o.get = Some("deps.*.ref".into()));
        assert_eq!(out(show_report(), Shape::One, Style::Pretty, &o), "a\nb\n");
        let o = with(|o| o.get = Some("deps.*.files".into()));
        assert_eq!(
            out(show_report(), Shape::One, Style::Pretty, &o),
            "[\"x.rs\",\"y.rs\"]\n[\"z.rs\"]\n"
        );
        let o = with(|o| {
            o.rows = Some("deps".into());
            o.get = Some("files.*".into());
        });
        assert_eq!(
            out(show_report(), Shape::One, Style::Pretty, &o),
            "x.rs\ny.rs\nz.rs\n"
        );
        let o = with(|o| o.get = Some("deps.ref".into()));
        assert!(err(show_report(), Shape::One, &o).starts_with(
            "--get path `deps.ref` names a field of an array; did you mean `deps.*.ref`?"
        ));
    }

    #[test]
    fn list_verbs_refuse_rows_and_header() {
        let e = refuse_row_flags_on_list(&with(|o| o.rows = Some("deps".into()))).unwrap_err();
        assert_eq!(tag(&e), "validation");
        assert!(format!("{e:#}").starts_with("`--rows` does not apply to a list verb"));
        let e = refuse_row_flags_on_list(&with(|o| o.header = true)).unwrap_err();
        assert!(format!("{e:#}").starts_with("`--header` does not apply to a list verb"));
        refuse_row_flags_on_list(&with(|o| o.limit = Some(1))).unwrap();
    }

    /// The root-level `--where` values and the `tasks list` engine's own,
    /// read back from one parse of `argv`.
    fn parse_where(argv: &[&str]) -> (WhereFilters, Vec<String>) {
        let argv: Vec<String> = argv.iter().map(|s| s.to_string()).collect();
        crate::test_support::on_cli_stack(move || {
            use clap::{CommandFactory as _, Parser as _};
            let cli = crate::cli::Cli::try_parse_from(&argv)
                .unwrap_or_else(|e| panic!("{argv:?} must parse: {e}"));
            let matches = crate::cli::Cli::command()
                .try_get_matches_from(&argv)
                .unwrap();
            let list = matches
                .subcommand_matches("tasks")
                .and_then(|m| m.subcommand_matches("list"))
                .expect("tasks list matches");
            let engine = list
                .get_many::<String>("where_eq")
                .map(|v| v.cloned().collect())
                .unwrap_or_default();
            (cli.output.filters.to_filters(), engine)
        })
    }

    #[test]
    fn global_where_parses_identically_before_and_after_subcommand() {
        let before = [
            "tomlctl",
            "--where",
            "status=done",
            "tasks",
            "list",
            "--slug",
            "s",
        ];
        let after = [
            "tomlctl",
            "tasks",
            "list",
            "--slug",
            "s",
            "--where",
            "status=done",
        ];
        let (global_before, engine_before) = parse_where(&before);
        let (global_after, engine_after) = parse_where(&after);
        assert_eq!(global_before.where_eq, ["status=done"]);
        assert_eq!(engine_before, ["status=done"]);
        assert_eq!(global_before, global_after);
        assert_eq!(engine_before, engine_after);
        check_where_placement(&before[1..], &global_before).unwrap();
        check_where_placement(&after[1..], &global_after).unwrap();
    }

    #[test]
    fn global_where_split_across_subcommand_is_refused() {
        let split = [
            "tomlctl",
            "--where",
            "a=1",
            "tasks",
            "list",
            "--slug",
            "s",
            "--where=b=2",
        ];
        let (global, engine) = parse_where(&split);
        assert_eq!(global.where_eq, ["b=2"]);
        assert_eq!(engine, ["b=2"]);
        let e = check_where_placement(&split[1..], &global).unwrap_err();
        let tag = e.downcast_ref::<crate::errors::TaggedError>().unwrap();
        assert_eq!(tag.kind.as_str(), "validation");
        assert!(
            format!("{e:#}").contains("one side of the subcommand"),
            "{e:#}"
        );

        let one_side = [
            "tomlctl",
            "tasks",
            "list",
            "--slug",
            "s",
            "--where",
            "a=1",
            "--where-not",
            "b=2",
        ];
        let (global, _) = parse_where(&one_side);
        assert_eq!(global.len(), 2);
        check_where_placement(&one_side[1..], &global).unwrap();
        let positional = ["--", "--where"];
        check_where_placement(positional, &WhereFilters::default()).unwrap();
    }

    fn text_view(f: impl FnOnce(&mut OutputOpts)) -> OutputOpts {
        with(|o| {
            o.text_view = true;
            f(o);
        })
    }

    #[test]
    fn text_view_renders_a_single_object_after_select_omit_and_max_chars() {
        let report = json!({ "id": 3, "body": "one\ntwo", "policy": { "mode": "m", "n": 2 } });
        let o = text_view(|o| o.select = Some(vec!["id".into(), "policy.mode".into()]));
        assert_eq!(
            out(report.clone(), Shape::One, Style::Pretty, &o),
            "id: 3\npolicy.mode: m\n"
        );
        let o = text_view(|o| o.select = Some(vec!["policy".into()]));
        assert_eq!(
            out(report.clone(), Shape::One, Style::Pretty, &o),
            "policy.mode: m\npolicy.n: 2\n"
        );
        let o = text_view(|o| {
            o.omit = Some(vec!["policy".into()]);
            o.max_chars = Some(5);
        });
        assert_eq!(
            out(report, Shape::One, Style::Compact, &o),
            "id: 3\nbody:\n  one\n  t…(+2)\n"
        );
    }

    #[test]
    fn text_view_renders_the_header_then_each_row_and_cuts_on_stderr() {
        let report = json!({ "total": 3, "items": rows3() });
        let o = text_view(|o| o.limit = Some(2));
        let emitted = emit(report, FIELD, Style::Pretty, &o).unwrap();
        assert_eq!(
            String::from_utf8(emitted.stdout).unwrap(),
            "total: 3\n\nid: 1\nref: a\ndeps: 2\n\nid: 2\nref: b\n"
        );
        assert!(emitted.notice.is_some());
        let o = text_view(|o| o.header = true);
        let report = json!({ "total": 3, "items": rows3() });
        assert_eq!(out(report, FIELD, Style::Pretty, &o), "total: 3\n");
        let report = json!({ "note": "n", "list": [{ "a": 1 }] });
        let o = text_view(|o| o.rows = Some("list".into()));
        assert_eq!(
            out(report, Shape::One, Style::Pretty, &o),
            "note: n\n\na: 1\n"
        );
    }

    #[test]
    fn text_view_on_a_list_verb_renders_engine_projected_dotted_keys_once() {
        let rows: Vec<JsonValue> = rows3()
            .as_array()
            .unwrap()
            .iter()
            .map(|r| project(r, &["id".into(), "policy.mode".into()]))
            .collect();
        let o = query_opts(&text_view(|_| {}), false);
        assert_eq!(
            out(JsonValue::Array(rows), TOP, Style::Pretty, &o),
            "id: 1\n\nid: 2\n\nid: 3\npolicy.mode: m\n"
        );
    }

    #[test]
    fn text_view_survives_query_opts_and_counts_as_a_shaping_flag() {
        let o = query_opts(&text_view(|_| {}), true);
        assert!(o.text_view);
        assert_eq!(text_view(|_| {}).shaping_flags(), ["--text-view"]);
    }

    #[test]
    fn text_view_conflicts_with_get_template_lines_and_quiet() {
        for (o, flag) in [
            (text_view(|o| o.get = Some("id".into())), "`--get`"),
            (
                text_view(|o| o.template = Some("{id}".into())),
                "`--template`",
            ),
            (text_view(|o| o.lines = true), "`--lines`"),
            (text_view(|o| o.quiet = true), "`--text-view`"),
        ] {
            let e = o.validate().unwrap_err();
            assert_eq!(tag(&e), "validation");
            assert!(format!("{e:#}").contains(flag), "{e:#}");
        }
        text_view(|o| o.select = Some(vec!["id".into()]))
            .validate()
            .unwrap();
    }
}
