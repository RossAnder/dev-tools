//! The `plan run report` leaf: records one `[[report]]`, what an orchestrator
//! invocation left for a person, from one row per entry and, with `--include`,
//! the audit, handover and ignored-path entries it builds from the stores. The
//! newest report is replaced rather than appended to when it names the same
//! milestone and no `implement:<milestone>` run started at or after its `at`,
//! so a re-record of one invocation leaves one report, and the latest report
//! describes the latest invocation.

use std::ops::Range;
use std::path::{Path, PathBuf};

use anyhow::Result;
use regex::Regex;
use serde_json::{Map, Value as JsonValue, json};

use super::checkpoint::{implement_step, latest_implement_run};
use super::claims::escapes;
use super::commit_paths;
use super::emit::{gate_commands, load_milestone_store};
use super::holders;
use super::schema::{PlanStore, Report, ReportEntry, ReportKind, RunState};
use super::schema_request::Request;
use super::store;
use super::view::undone_handovers;
use crate::agents::audit;
use crate::cli::PlanRunReportArgs;
use crate::convert::one_line;
use crate::errors::{ErrorKind, tagged_err};
use crate::flow::tracking::{self, Mode};
use crate::gate::runner::{self, Token};
use crate::gates_config::{self, GatesConfig};
use crate::io::{read_ndjson_source, repo_or_cwd_root};
use crate::items::{check_row_keys, parse_ndjson_batch, row_err, row_string};
use crate::output::print_json_compact;
use crate::tasks::schema::Store;
use crate::time::instant;

type Row = Map<String, JsonValue>;

const ROW_KEYS: &[&str] = &["kind", "task", "text", "ref", "path", "needs_person"];

const INCLUDE_AUDIT: &str = "audit";
const INCLUDE_HANDOVERS: &str = "handovers";
const INCLUDE_IGNORED: &str = "ignored";
const ALLOWED: &str = "allowed";
const BREACH: &str = "breach";
const VERDICT_SEPARATOR: &str = " — ";

/// The commands a worker may run besides its milestone's accept checks, a
/// narrowed test run and its per-task check: the dispatch-table tests and the
/// compile checks. These stay allowed when a milestone gate runs the same command.
const WORKER_CHECKS: &[&str] = &[
    "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests",
    "cargo clippy",
    "bun run type-check",
];

pub(super) fn run(args: PlanRunReportArgs) -> Result<()> {
    let PlanRunReportArgs {
        target,
        milestone,
        why,
        ndjson,
        include,
        transcripts,
        integrity,
    } = args;
    let slug = target.slug.as_str();
    let tasks = load_milestone_store(slug, &milestone, integrity.verify_integrity)?;
    let rows = match ndjson {
        Some(source) => parse_rows(&read_ndjson_source(&source)?)?,
        None => Vec::new(),
    };
    let wants = |kind: &str| include.iter().any(|k| k == kind);
    if !transcripts.is_empty() && !wants(INCLUDE_AUDIT) {
        return Err(tagged_err(
            ErrorKind::Validation,
            None,
            "`--transcripts` is read only with `--include audit`",
        ));
    }
    let root = repo_or_cwd_root()?;
    let ignored = match tracking::mode(&root) {
        _ if !wants(INCLUDE_IGNORED) => Vec::new(),
        Mode::Tracked => Vec::new(),
        Mode::Local => ignored_entries(slug, &tasks, &milestone, &root)?
            .into_iter()
            .filter(|entry| !tracking::excluded(&entry.path))
            .collect(),
        Mode::Unset => ignored_entries(slug, &tasks, &milestone, &root)?,
    };
    let with_audit = wants(INCLUDE_AUDIT);
    let with_handovers = wants(INCLUDE_HANDOVERS);
    let plan_path = store::resolve(slug)?;
    let at = crate::time::now_toml_datetime()?;
    let runs_dir = root.join(holders::run_dir(slug));

    let (entries, replaced) = store::mutate(&plan_path, &integrity, |plan| {
        let (dirs, unaudited) = if transcripts.is_empty() {
            kept_transcripts(plan, &milestone, &root, &runs_dir)
        } else {
            (transcripts, Vec::new())
        };
        let mut computed = Vec::new();
        if with_audit {
            if !dirs.is_empty() {
                computed = audit_entries(&tasks, &plan.requests, &milestone, &root, &dirs)?;
            }
            let mut unaudited = unaudited;
            if dirs.is_empty() && unaudited.is_empty() {
                unaudited.push(latest_run_id(plan, &milestone));
            }
            computed.extend(unaudited.into_iter().map(|run| ReportEntry {
                kind: ReportKind::Audit,
                task: 0,
                text: format!("run {run} not audited: no transcript directory was kept"),
                r#ref: String::new(),
                path: String::new(),
                needs_person: true,
            }));
        }
        if with_handovers {
            computed.extend(handover_entries(plan));
        }
        computed.extend(ignored);
        let entries = merge(computed, rows)?;
        let report = Report {
            at,
            milestone: milestone.clone(),
            why,
            entries: entries.clone(),
        };
        let replaced = rerecords(plan, &milestone);
        if replaced {
            *plan.reports.last_mut().expect("a newest report exists") = report;
        } else {
            plan.reports.push(report);
        }
        Ok((entries, replaced))
    })?;

    let recorded: Vec<JsonValue> = entries.iter().map(entry_json).collect();
    print_json_compact(&json!({
        "ok": true,
        "milestone": milestone,
        "entries": entries.len(),
        "recorded": recorded,
        "replaced": replaced,
    }))
}

/// True when the newest report names `milestone` and no `implement:` run of
/// it started at or after that report's `at`. An unreadable time counts as a
/// later run, so a report is never overwritten on a guess.
fn rerecords(plan: &PlanStore, milestone: &str) -> bool {
    let Some(newest) = plan.reports.last() else {
        return false;
    };
    if newest.milestone != milestone {
        return false;
    }
    let step = implement_step(milestone);
    let Some(at) = instant(&newest.at) else {
        return false;
    };
    !plan
        .runs
        .iter()
        .filter(|run| run.step == step)
        .any(|run| instant(&run.started).is_none_or(|started| started >= at))
}

fn latest_run_id(plan: &PlanStore, milestone: &str) -> String {
    latest_implement_run(plan, milestone)
        .map_or_else(|| implement_step(milestone), |run| run.run_id.clone())
}

/// The kept transcript file of the run `run_id` under the flow's run
/// directory `runs_dir`, which the launch writes with the path on the
/// Workflow result's `Transcript dir:` line.
fn kept_file(runs_dir: &Path, run_id: &str) -> PathBuf {
    runs_dir.join(format!("transcripts-{run_id}.txt"))
}

/// The transcript directories the launches of every unskipped `implement:`
/// run of the milestone kept, once each in run order, so a relaunch after a
/// replan or a gate fix round is audited with the run before it; and each
/// such run that kept none, by its run id, or its step when it has none. A
/// kept directory is the first non-empty line of the run's kept file, taken
/// from `root` when relative, and counts only while it exists. The files sit
/// in the git-ignored run directory, so no machine-local path reaches the
/// plan store.
fn kept_transcripts(
    plan: &PlanStore,
    milestone: &str,
    root: &Path,
    runs_dir: &Path,
) -> (Vec<PathBuf>, Vec<String>) {
    let step = implement_step(milestone);
    let mut dirs: Vec<PathBuf> = Vec::new();
    let mut unaudited: Vec<String> = Vec::new();
    for run in plan
        .runs
        .iter()
        .filter(|run| run.step == step && run.state() != RunState::Skipped)
    {
        let kept = Some(run.run_id.as_str())
            .filter(|id| !id.is_empty() && !id.contains(['/', '\\']))
            .and_then(|id| std::fs::read_to_string(kept_file(runs_dir, id)).ok())
            .and_then(|text| {
                let line = text.lines().map(str::trim).find(|line| !line.is_empty())?;
                Some(root.join(line))
            })
            .filter(|dir| dir.is_dir());
        match kept {
            Some(dir) if !dirs.contains(&dir) => dirs.push(dir),
            Some(_) => {}
            None if run.run_id.is_empty() => unaudited.push(run.step.clone()),
            None => unaudited.push(run.run_id.clone()),
        }
    }
    (dirs, unaudited)
}

/// The computed entries with each row that overrides one put in its place,
/// after the rows that override none. A row naming a `ref` overrides the
/// computed entries carrying that ref and is refused when none does; an
/// `audit` row with no ref the computed entry whose text matches its own
/// once each drops its trailing verdict; any other row one of the same kind
/// and text.
fn merge(mut computed: Vec<ReportEntry>, rows: Vec<Parsed>) -> Result<Vec<ReportEntry>> {
    let mut own = Vec::new();
    for Parsed { line, entry: row } in rows {
        let mut used = false;
        for entry in computed.iter_mut().filter(|entry| overrides(&row, entry)) {
            *entry = replacement(&row, entry);
            used = true;
        }
        if !row.r#ref.is_empty() && !used {
            return Err(row_err(
                line,
                format!(
                    "unknown ref `{}` — no command this report audited carries it",
                    row.r#ref
                ),
            ));
        }
        if !used {
            own.push(row);
        }
    }
    own.extend(computed);
    Ok(own)
}

/// What an overriding row leaves in the entry's place: the row, keeping the
/// entry's ref. A ref row with no text keeps the entry's command and takes
/// the verdict its `needs_person` implies.
fn replacement(row: &ReportEntry, entry: &ReportEntry) -> ReportEntry {
    let mut out = row.clone();
    out.r#ref.clone_from(&entry.r#ref);
    if out.text.is_empty() {
        let verdict = if row.needs_person { BREACH } else { ALLOWED };
        out.text = format!(
            "{}{VERDICT_SEPARATOR}{verdict}",
            without_verdict(&entry.text)
        );
    }
    out
}

fn overrides(row: &ReportEntry, entry: &ReportEntry) -> bool {
    if row.kind != entry.kind {
        return false;
    }
    if !row.r#ref.is_empty() {
        return row.r#ref == entry.r#ref;
    }
    if row.kind == ReportKind::Audit {
        return one_line(without_verdict(&row.text)) == one_line(without_verdict(&entry.text));
    }
    row.text == entry.text
}

fn without_verdict(text: &str) -> &str {
    [ALLOWED, BREACH]
        .iter()
        .find_map(|verdict| {
            text.trim_end()
                .strip_suffix(verdict)
                .and_then(|rest| rest.strip_suffix(VERDICT_SEPARATOR.trim_start()))
                .map(str::trim_end)
        })
        .unwrap_or(text)
}

/// One entry per audited command in each transcript directory, in directory
/// then transcript order, judged against the milestone's accept checks and
/// the worker checks. A milestone gate command is never an allowed accept
/// check, so a worker's verbatim gate run is a breach unless it is a worker
/// check or a worker's own run, and a copy of the tree or a build target
/// outside it, as [`audit::tree_copy`] finds them, is a breach whatever else
/// the command runs. An entry's text is an excerpt of the command less its
/// file-content heredoc bodies; its ref is taken over the whole one. A worker
/// is barred no path, so no read is audited here.
fn audit_entries(
    tasks: &Store,
    requests: &[Request],
    milestone: &str,
    root: &Path,
    transcripts: &[PathBuf],
) -> Result<Vec<ReportEntry>> {
    let gates = gate_commands(tasks, requests, milestone, root)?;
    let config = gates_config::load_or_refusal(root)?;
    let allowed = allowed_checks(tasks, milestone, &gates, config).with_root(root);
    let mut out = Vec::new();
    for dir in transcripts {
        for row in audit::matching(dir, &[], &gates, None, Some(root))? {
            let breach = allowed.breach(&row.read);
            let ok = breach.is_none();
            out.push(ReportEntry {
                kind: ReportKind::Audit,
                task: 0,
                text: format!(
                    "{}: {}{VERDICT_SEPARATOR}{}",
                    row.agent,
                    breach.unwrap_or(row.shown),
                    if ok { ALLOWED } else { BREACH }
                ),
                r#ref: audit::short_ref(&row.agent, &row.command),
                path: String::new(),
                needs_person: !ok,
            });
        }
    }
    Ok(out)
}

/// What a milestone lets a worker run, with what makes a segment worth judging.
struct Allowed {
    worker: Vec<String>,
    accept: Vec<Vec<String>>,
    gates: Vec<String>,
    patterns: Vec<Regex>,
    config: GatesConfig,
    /// The repository root a tree copy is judged against; none judged
    /// without one.
    root: Option<PathBuf>,
}

/// The worker checks, and the milestone's accept checks that are no gate.
fn allowed_checks(
    tasks: &Store,
    milestone: &str,
    gates: &[String],
    config: GatesConfig,
) -> Allowed {
    let collapsed: Vec<String> = gates.iter().map(|gate| one_line(gate)).collect();
    let accept = tasks
        .items
        .iter()
        .filter(|row| row.milestone == milestone)
        .filter_map(|row| tasks.spec_for(&row.r#ref))
        .flat_map(|spec| spec.accept.iter().map(|accept| accept.check.as_str()))
        .filter(|check| !collapsed.contains(&one_line(check)));
    Allowed::new(accept, gates, config)
}

impl Allowed {
    fn new<'a>(
        accept: impl IntoIterator<Item = &'a str>,
        gates: &[String],
        config: GatesConfig,
    ) -> Self {
        Self {
            worker: WORKER_CHECKS
                .iter()
                .flat_map(|check| segments(check))
                .collect(),
            accept: accept
                .into_iter()
                .map(segments)
                .filter(|segs| !segs.is_empty())
                .collect(),
            gates: gates.iter().flat_map(|gate| segments(gate)).collect(),
            patterns: audit::DEFAULT_REGEXES.clone(),
            config,
            root: None,
        }
    }

    fn with_root(mut self, root: &Path) -> Self {
        self.root = Some(root.to_path_buf());
        self
    }

    /// An excerpt of `text`, a command already read by
    /// [`audit::without_heredoc_bodies`], around its first judged segment that is not
    /// allowed; `None` when every judged one is. A segment that matches no
    /// default pattern and holds no gate command is not judged. A command that
    /// copies the tree or builds outside it is a breach first, shown as
    /// [`audit::tree_copy`] windows it, since no check allows either; nor does
    /// any check allow what [`audit::runs_unlicensed`] finds.
    fn breach(&self, text: &str) -> Option<String> {
        if let Some(shown) = self
            .root
            .as_deref()
            .and_then(|root| audit::tree_copy(text, root))
        {
            return Some(shown);
        }
        let (range, _) = split_segments(text).into_iter().find(|(range, seg)| {
            audit::runs_unlicensed(&text[range.clone()]) || (self.judged(seg) && !self.segment(seg))
        })?;
        Some(self.excerpt(text, range))
    }

    /// `text` bounded by [`audit::window`] around what got the segment at
    /// `range` judged. A gate is found only with whitespace collapsed, so its
    /// window is cut from the collapsed text.
    fn excerpt(&self, text: &str, range: Range<usize>) -> String {
        let matched = self
            .patterns
            .iter()
            .filter_map(|re| re.find(&text[range.clone()]))
            .min_by_key(|m| m.start());
        if let Some(m) = matched {
            return audit::window(text, range.start + m.start(), range.start + m.end());
        }
        if text.chars().count() <= audit::COMMAND_CAP {
            return text.to_string();
        }
        let collapsed = one_line(text);
        let from = one_line(&text[..range.start]).len();
        let (start, end) = self
            .gates
            .iter()
            .filter_map(|gate| {
                let start = from + collapsed[from..].find(gate.as_str())?;
                Some((start, start + gate.len()))
            })
            .min()
            .unwrap_or((from, from));
        audit::window(&collapsed, start, end)
    }

    fn judged(&self, seg: &str) -> bool {
        self.patterns.iter().any(|re| re.is_match(seg))
            || self.gates.iter().any(|gate| seg.contains(gate.as_str()))
    }

    /// A gate run verbatim is allowed only as a worker check or a worker's
    /// own run, such as a cheap-tier gate, as `agents audit` reads one, so an
    /// accept check that is a prefix of a gate cannot let the gate through.
    fn segment(&self, seg: &str) -> bool {
        let worker = self.worker.iter().any(|check| extends(seg, check));
        if self.gates.iter().any(|gate| runs_verbatim(seg, gate)) {
            return worker || narrow_test(seg, &self.config);
        }
        worker || narrow_test(seg, &self.config) || self.accepts(seg)
    }

    /// The segment is one of an accept check's segments, its last free to
    /// add arguments.
    fn accepts(&self, seg: &str) -> bool {
        self.accept.iter().any(|check| {
            check
                .iter()
                .enumerate()
                .any(|(i, part)| seg == part || (i + 1 == check.len() && extends(seg, part)))
        })
    }
}

fn extends(segment: &str, check: &str) -> bool {
    segment == check
        || segment
            .strip_prefix(check)
            .is_some_and(|rest| rest.starts_with(' '))
}

/// The segment is the gate, followed by nothing but a pipe or redirection.
fn runs_verbatim(seg: &str, gate: &str) -> bool {
    seg == gate
        || seg
            .strip_prefix(gate)
            .and_then(|rest| rest.strip_prefix(' '))
            .is_some_and(|rest| rest.split_whitespace().next().is_none_or(is_plumbing))
}

fn is_plumbing(word: &str) -> bool {
    word.starts_with('|') || word.contains(['>', '<'])
}

/// A worker's own narrow test on any stack the runner module knows, or its
/// per-task check call, as `agents audit` reads one.
fn narrow_test(seg: &str, config: &GatesConfig) -> bool {
    audit::worker_run(seg, config)
}

/// The segments of a command once file-content heredoc bodies are dropped.
fn segments(command: &str) -> Vec<String> {
    split_segments(&audit::without_heredoc_bodies(command))
        .into_iter()
        .map(|(_, seg)| seg)
        .collect()
}

/// `text` split at each `&&`, `||`, `;` and line break that ends a command:
/// each segment's byte range in `text`, and the segment on one line, less
/// what [`audit::without_wrappers`] drops, with its whitespace collapsed. A
/// segment that is only a `cd <dir>` is dropped whole.
fn split_segments(text: &str) -> Vec<(Range<usize>, String)> {
    let mut ranges = Vec::new();
    let mut from = 0;
    for token in runner::lex(text) {
        let (start, end) = match token {
            Token::Break { start } => (start, start + 1),
            Token::Op { text, start, end } if matches!(text.as_str(), "&&" | "||" | ";") => {
                (start, end)
            }
            _ => continue,
        };
        ranges.push(from..start);
        from = end;
    }
    ranges.push(from..text.len());
    ranges
        .into_iter()
        .filter_map(|range| {
            let line = text[range.clone()].replace("\\\n", "");
            let command = audit::without_wrappers(&line);
            let words: Vec<&str> = command.split_whitespace().collect();
            let is_cd = words.first() == Some(&"cd") && words.len() <= 2;
            (!words.is_empty() && !is_cd).then(|| (range, words.join(" ")))
        })
        .collect()
}

fn handover_entries(plan: &PlanStore) -> Vec<ReportEntry> {
    undone_handovers(plan)
        .map(|h| ReportEntry {
            kind: ReportKind::Handover,
            task: h.source_task,
            text: format!(
                "{} from task {} ({}): {} — when: {}; done when: {}",
                h.id,
                h.source_task,
                h.reason.map_or("", |reason| reason.as_str()),
                h.action,
                h.when,
                h.done_when
            ),
            r#ref: String::new(),
            path: String::new(),
            needs_person: true,
        })
        .collect()
}

fn ignored_entries(
    slug: &str,
    tasks: &Store,
    milestone: &str,
    root: &Path,
) -> Result<Vec<ReportEntry>> {
    Ok(commit_paths::ignored(slug, tasks, milestone, root)?
        .into_iter()
        .map(|(path, rule)| ReportEntry {
            kind: ReportKind::Reconcile,
            task: 0,
            text: format!("{path} is ignored by {rule}"),
            r#ref: String::new(),
            path,
            needs_person: true,
        })
        .collect())
}

/// The entry as printed; `ref` only when the entry carries one.
fn entry_json(entry: &ReportEntry) -> JsonValue {
    let mut out = json!({
        "kind": entry.kind.as_str(),
        "task": entry.task,
        "text": entry.text,
        "path": entry.path,
        "needs_person": entry.needs_person,
    });
    if !entry.r#ref.is_empty() {
        out["ref"] = json!(entry.r#ref);
    }
    out
}

/// An input row with the NDJSON line it came from, so a refusal found
/// while merging names its line.
struct Parsed {
    line: usize,
    entry: ReportEntry,
}

/// Every row checked before anything is written, so a refused row persists
/// nothing. An empty source is a report with no entries.
fn parse_rows(text: &str) -> Result<Vec<Parsed>> {
    if text.trim().is_empty() {
        return Ok(Vec::new());
    }
    parse_ndjson_batch(text)?
        .iter()
        .map(|(line, row)| {
            Ok(Parsed {
                line: *line,
                entry: parse_row(*line, row)?,
            })
        })
        .collect()
}

/// A row names `text`, or for an `audit` row `ref`, or both; a ref row's
/// text is the entry's replacement text.
fn parse_row(line: usize, row: &Row) -> Result<ReportEntry> {
    check_row_keys(line, row, ROW_KEYS)?;
    let raw = row_string(line, "kind", row.get("kind"))?
        .ok_or_else(|| row_err(line, "a row needs `kind`"))?;
    let kind = ReportKind::parse(&raw).ok_or_else(|| {
        row_err(
            line,
            format!(
                "unknown kind `{raw}` — expected one of {}",
                ReportKind::VOCABULARY.join(", ")
            ),
        )
    })?;
    let r#ref = row_string(line, "ref", row.get("ref"))?
        .map(|r| r.trim().to_string())
        .unwrap_or_default();
    if !r#ref.is_empty() && kind != ReportKind::Audit {
        return Err(row_err(
            line,
            format!("`ref` names an audited command, so only an `audit` row takes it, not `{raw}`"),
        ));
    }
    let text = row_string(line, "text", row.get("text"))?
        .filter(|t| !t.trim().is_empty())
        .unwrap_or_default();
    if text.is_empty() && r#ref.is_empty() {
        return Err(row_err(
            line,
            "a row needs a non-empty `text`, or for an `audit` row a `ref`",
        ));
    }
    let task = match row.get("task") {
        None => 0,
        Some(value) => value
            .as_u64()
            .and_then(|n| u32::try_from(n).ok())
            .ok_or_else(|| row_err(line, "`task` must be a task id, 0 for none"))?,
    };
    let path = row_string(line, "path", row.get("path"))?.unwrap_or_default();
    if escapes(&path).is_some() {
        return Err(row_err(
            line,
            format!("`path` `{path}` must be repo-relative, with no `..`"),
        ));
    }
    let needs_person = match row.get("needs_person") {
        None => true,
        Some(value) => value
            .as_bool()
            .ok_or_else(|| row_err(line, "`needs_person` must be true or false"))?,
    };
    Ok(ReportEntry {
        kind,
        task,
        text,
        r#ref,
        path,
        needs_person,
    })
}

#[cfg(test)]
mod tests {
    use super::super::schema::Run;
    use super::*;

    #[test]
    fn a_path_must_stay_inside_the_repo() {
        let row = |path: &str| {
            let row = json!({"kind": "reconcile", "text": "t", "path": path});
            parse_rows(&row.to_string())
        };
        for good in ["", "src/a.rs", "docs\\notes\\x.md", "a/..b/c"] {
            assert!(row(good).is_ok(), "{good}");
        }
        for bad in [
            "/etc/x",
            "\\x",
            "C:/x",
            "a/../b",
            "..",
            "a\\..\\b",
            "https://x.test/y.md",
            "file:///etc/x",
        ] {
            let message = row(bad).err().expect(bad).to_string();
            assert!(message.contains("must be repo-relative"), "{message}");
        }
    }

    const DISPATCH: &str =
        "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests";

    fn allows(allowed: &Allowed, command: &str) -> bool {
        allowed
            .breach(&audit::without_heredoc_bodies(command))
            .is_none()
    }

    fn judge(accept: &[&str], gates: &[&str], ok: &[&str], bad: &[&str]) {
        let gates: Vec<String> = gates.iter().map(|gate| (*gate).to_string()).collect();
        let allowed = Allowed::new(accept.iter().copied(), &gates, GatesConfig::default());
        for command in ok {
            assert!(allows(&allowed, command), "allowed: {command}");
        }
        for command in bad {
            assert!(!allows(&allowed, command), "breach: {command}");
        }
    }

    #[test]
    fn a_command_is_allowed_only_when_every_judged_segment_is_a_check() {
        judge(
            &["cargo nextest run -E 'test(/^a::/)'", "cargo build -p a"],
            &[],
            &[
                "cargo clippy",
                "cd tomlctl && cargo clippy --all-targets",
                "CARGO_INCREMENTAL=0 cargo clippy; cargo nextest run -E 'test(/^a::/)'",
                "cargo clippy 2>&1 | tail -5",
                "cargo build -p a --release",
            ],
            &[
                "cargo build",
                "cargo clippy && cargo build",
                "cargo clippy\ncargo test",
                "cargo clippy || cargo test",
                "cargo build -p ab",
            ],
        );
    }

    #[test]
    fn a_check_licenses_no_index_change_or_kill_by_name() {
        let breaches = [
            "git add -A",
            "git restore --staged a.rs",
            "pkill -f vite",
            "taskkill //F //IM node.exe",
            "Get-Process node | Stop-Process",
            "bun -e \"await import('./scripts/x.ts')\"",
            "bash -c 'git stash'",
            "cargo clippy | xargs git add",
        ];
        judge(&breaches, &[], &[], &breaches);
        let quotes = [
            "git grep -n 'git commit' docs",
            "! rg -n pkill src",
            "cargo build -p a",
        ];
        judge(&quotes, &[], &quotes, &["cargo build -p a; git commit"]);
        judge(&[], &[], &[], &quotes);
    }

    #[test]
    fn a_timeout_wrapper_is_dropped_before_judging() {
        judge(
            &[],
            &[],
            &[
                &format!("timeout 590 {DISPATCH} 2>&1 | tail -25"),
                &format!("timeout -k 5 --preserve-status 900 {DISPATCH}"),
            ],
            &["timeout 900 cargo test --manifest-path tomlctl/Cargo.toml"],
        );
    }

    #[test]
    fn a_filtered_lib_run_is_a_narrow_test() {
        judge(
            &[],
            &[],
            &[
                "cargo test --manifest-path tomlctl/Cargo.toml --lib -- plan::target::tests review::apply::tests 2>&1 | tail -4",
                "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests::lint::command_lint 2>&1 | rg -v \"^test .* ok$\" | tail -40",
                "timeout 600 cargo test --manifest-path tomlctl/Cargo.toml --lib -- plan::request plan::holders 2>&1 | grep -E \"test result|FAILED\"",
            ],
            &[
                "cargo test --manifest-path tomlctl/Cargo.toml --lib",
                "cargo test --manifest-path tomlctl/Cargo.toml --lib -- --nocapture",
                "cargo test --manifest-path tomlctl/Cargo.toml --lib -- --test-threads 1",
                "cargo test --manifest-path tomlctl/Cargo.toml --lib -- --skip x",
                "cargo test --manifest-path tomlctl/Cargo.toml -- plan::target",
                "cargo test --manifest-path tomlctl/Cargo.toml --lib 2>&1 | grep -- plan",
            ],
        );
    }

    #[test]
    fn a_filtered_nextest_run_is_a_narrow_test() {
        judge(
            &[],
            &[],
            &[
                "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-tests=fail -E 'test(/^review_triage::converted_from_/) | test(/review::fields/)' 2>&1 | tail -15",
                "cargo nextest run --manifest-path tomlctl/Cargo.toml -E \"test(/^a::/)\"",
                "cargo nextest run --manifest-path tomlctl/Cargo.toml '--filterset=test(x)'",
                "timeout 900 cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -j 1 -- --exact 'output_options::every_case_honours_the_output_options::core' 2>&1 | tail -60",
                "cargo nextest run --manifest-path tomlctl/Cargo.toml -- plan_next",
            ],
            &[
                "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast",
                "timeout 900 cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast 2>&1 | tail",
                "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'package(tomlctl)'",
                "cargo nextest run --manifest-path tomlctl/Cargo.toml -- --no-capture",
                "cargo nextest run --manifest-path tomlctl/Cargo.toml 2>&1 | grep 'test(x)'",
            ],
        );
    }

    #[test]
    fn reading_segments_are_not_judged() {
        judge(
            &[],
            &[],
            &[
                &format!("grep -q 'x' a.md && echo ACCEPT-PASS; {DISPATCH} 2>&1 | tail -25"),
                &format!(
                    "rustfmt --edition 2024 --check a.rs && cargo clippy 2>&1 | tail -3 && {DISPATCH}"
                ),
                "sed -n 53,75p a.md | head -5; wc -l a.md; tomlctl tasks show 3 --slug s",
                "cd a b && cargo clippy",
            ],
            &["grep -q x a.md && echo ok; cargo test --manifest-path tomlctl/Cargo.toml"],
        );
    }

    #[test]
    fn a_heredoc_body_is_file_content_unless_a_shell_reads_it() {
        judge(
            &[],
            &[],
            &[
                "cat >> tomlctl/tests/x.rs <<'EOF'\nconst GATE: &str = \"cargo nextest run\";\nbuild(); cargo build\nEOF\nrustfmt --edition 2024 tomlctl/tests/x.rs",
                "cat > n.md <<E\ncommand = \"cargo nextest run\"\nE\ntomlctl tasks update 8 --slug s --status done",
                "cat <<-END > n.md\n\tcargo test\n\tEND",
            ],
            &[
                "cat > n.md <<'EOF'\ntext\nEOF\ncargo test --manifest-path tomlctl/Cargo.toml",
                "bash <<'EOF'\ncargo test --manifest-path tomlctl/Cargo.toml\nEOF",
                "cat <<EOF | sh\ncargo build\nEOF",
                "timeout 60 bash <<'EOF'\ncargo build\nEOF",
                "cat > a <<EOF\nx\nEOF\ncargo build\ncat > b <<EOF\ny\nEOF",
                "rg -n '1 << 20' tomlctl/src\ncargo build --manifest-path tomlctl/Cargo.toml",
                "echo $((1<<3))\ncargo build --manifest-path tomlctl/Cargo.toml",
            ],
        );
    }

    #[test]
    fn a_command_is_cut_only_where_a_separator_ends_one() {
        for (command, cut) in [
            (
                "a 'b;c' && d \"e||f\ng\" || h; i\nj",
                &["a 'b;c'", "d \"e||f g\"", "h", "i", "j"][..],
            ),
            ("a | b |& c & d", &["a | b |& c & d"]),
            ("cd web && a; cd 'b'", &["a"]),
            ("a \\\n  -b\nc", &["a -b", "c"]),
            ("# don't; a\nb", &["# don't", "a", "b"]),
            (
                "find . -exec a {} \\; && b",
                &["find . -exec a {} \\;", "b"],
            ),
            ("a 2>&1; b 2>c", &["a 2>&1", "b 2>c"]),
        ] {
            let segments = split_segments(command);
            let read: Vec<&str> = segments.iter().map(|(_, seg)| seg.as_str()).collect();
            assert_eq!(read, cut, "{command:?}");
        }
        let command = "a 'b;c' && d;e";
        let ranges = split_segments(command).into_iter().map(|(range, _)| range);
        let spans: Vec<&str> = ranges.map(|range| &command[range]).collect();
        assert_eq!(spans, ["a 'b;c' ", " d", "e"]);

        judge(
            &["cargo build -p a"],
            &[],
            &[
                "rg 'x; cargo' src",
                "cargo build -p a --features 'x;y'",
                "cargo clippy -- -W 'a && b'",
            ],
            &["# don't\ncargo build", "bash -c 'ls; cargo build'"],
        );
    }

    #[test]
    fn a_cheap_tier_gate_run_verbatim_is_allowed_as_agents_audit_allows_it() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join(".claude")).unwrap();
        std::fs::write(
            dir.path().join(crate::gates_config::CONFIG),
            "[[gate]]\nmatch = '^bun run check'\ntier = \"cheap\"\n",
        )
        .unwrap();
        let config = gates_config::load(dir.path()).unwrap();
        let gates = ["bun run check".to_string(), "bun run lint".to_string()];
        let allowed = Allowed::new(["bun run check"], &gates, config);
        for command in ["bun run check", "bun run check 2>&1 | tail -5"] {
            assert!(allows(&allowed, command), "allowed: {command}");
            assert!(audit::worker_run(command, &allowed.config), "{command}");
        }
        assert!(!allows(&allowed, "bun run lint"), "breach: bun run lint");
    }

    #[test]
    fn a_gate_run_verbatim_or_a_whole_suite_stays_a_breach() {
        judge(
            &["cargo nextest run --manifest-path tomlctl/Cargo.toml"],
            &[
                "bash scripts/verify-shared-blocks.sh",
                "claude plugin test claude/plugins/question-guard",
                "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast",
            ],
            &[
                "rg -n verify-shared-blocks scripts/",
                &format!("{DISPATCH} 2>&1 | tail -8"),
            ],
            &[
                "bash scripts/verify-shared-blocks.sh 2>&1 | tail -3",
                &format!(
                    "grep -q x a.md && echo ok; bash scripts/verify-shared-blocks.sh 2>&1 | tail -1; {DISPATCH}"
                ),
                "claude plugin test claude/plugins/question-guard",
                "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast",
                "cargo test --manifest-path tomlctl/Cargo.toml",
            ],
        );
    }

    #[test]
    fn a_tree_copy_or_outside_target_dir_is_a_breach_even_beside_an_accept_check() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        std::fs::create_dir_all(root.join("tomlctl").join("src")).unwrap();
        std::fs::write(root.join("tomlctl").join("Cargo.toml"), "").unwrap();
        let accept = "cargo test --lib -- plan::x";
        let allowed = Allowed::new([accept], &[], GatesConfig::default()).with_root(root);
        assert_eq!(allowed.breach(accept), None);
        assert_eq!(allowed.breach("rg -n x src"), None);
        for command in [
            "cp -r tomlctl /tmp/copy",
            "cargo clippy --target-dir /tmp/t",
            &format!("CARGO_TARGET_DIR=/tmp/t {accept}"),
        ] {
            let shown = allowed.breach(command);
            assert!(shown.is_some(), "{command}");
        }
        // No root, no tree-copy judgement: a compile check alone is allowed.
        let rootless = Allowed::new([accept], &[], GatesConfig::default());
        assert_eq!(rootless.breach("cargo clippy --target-dir /tmp/t"), None);

        let transcripts = tempfile::tempdir().unwrap();
        let line = |id: &str, command: &str| {
            json!({"message": {"content": [
                {"type": "tool_use", "id": id, "name": "Bash", "input": {"command": command}}
            ]}})
            .to_string()
        };
        std::fs::write(
            transcripts.path().join("agent-w1.jsonl"),
            [line("a", "cp -r tomlctl /tmp/copy"), line("b", "ls")].join("\n"),
        )
        .unwrap();
        let rows = audit::matching(transcripts.path(), &[], &[], None, Some(root)).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].shown, "cp -r tomlctl /tmp/copy");
        assert!(allowed.breach(&rows[0].read).is_some());
        assert!(
            audit::matching(transcripts.path(), &[], &[], None, None)
                .unwrap()
                .is_empty()
        );
    }

    fn audited(agent: &str, command: &str, verdict: &str) -> ReportEntry {
        ReportEntry {
            kind: ReportKind::Audit,
            task: 0,
            text: format!("{agent}: {command}{VERDICT_SEPARATOR}{verdict}"),
            r#ref: audit::short_ref(agent, command),
            path: String::new(),
            needs_person: verdict == BREACH,
        }
    }

    fn rows(lines: &[JsonValue]) -> Vec<Parsed> {
        let text: String = lines.iter().map(|row| format!("{row}\n")).collect();
        parse_rows(&text).expect("rows parse")
    }

    #[test]
    fn audit_ref_override_replaces_that_row_and_keeps_its_ref() {
        let build = audited("agent-a1", "cargo build", BREACH);
        let test = audited("agent-a1", "cargo test", BREACH);
        let id = build.r#ref.clone();
        let merged = merge(
            vec![build, test.clone()],
            rows(&[json!({"kind": "audit", "ref": id, "needs_person": false})]),
        )
        .expect("a known ref merges");
        assert_eq!(merged.len(), 2);
        assert_eq!(merged[0].text, "agent-a1: cargo build — allowed");
        assert_eq!(merged[0].r#ref, id);
        assert!(!merged[0].needs_person);
        assert_eq!(merged[1], test);

        let merged = merge(
            vec![audited("agent-a1", "cargo build", BREACH)],
            rows(&[
                json!({"kind": "audit", "ref": id, "text": "a compile check",
                          "needs_person": false}),
            ]),
        )
        .expect("a known ref merges");
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].text, "a compile check");
    }

    #[test]
    fn audit_ref_that_no_audited_command_carries_is_refused() {
        let err = merge(
            vec![audited("agent-a1", "cargo build", BREACH)],
            rows(&[json!({"kind": "audit", "ref": "agent-a1:00000000"})]),
        )
        .expect_err("an unknown ref is refused");
        assert!(err.to_string().contains("agent-a1:00000000"), "{err}");
        assert!(
            merge(
                Vec::new(),
                rows(&[json!({"kind": "audit", "ref": "agent-a1:0"})])
            )
            .is_err()
        );
    }

    #[test]
    fn audit_ref_is_taken_only_on_an_audit_row_and_text_override_still_works() {
        let gate = json!({"kind": "gate", "ref": "agent-a1:01234567", "text": "x"});
        assert!(parse_rows(&gate.to_string()).is_err());
        assert!(parse_rows(&json!({"kind": "audit"}).to_string()).is_err());

        let merged = merge(
            vec![audited("agent-a1", "cargo  build", BREACH)],
            rows(&[
                json!({"kind": "audit", "text": "agent-a1: cargo build — allowed",
                          "needs_person": false}),
            ]),
        )
        .expect("a text override merges");
        assert_eq!(merged.len(), 1);
        assert_eq!(merged[0].text, "agent-a1: cargo build — allowed");
        assert_eq!(
            merged[0].r#ref,
            audit::short_ref("agent-a1", "cargo build"),
            "a text override keeps the entry's ref"
        );
    }

    fn implement_run(step: &str, skipped: bool, run_id: &str) -> Run {
        Run {
            step: step.to_string(),
            workflow: String::new(),
            args_hash: String::new(),
            run_id: run_id.to_string(),
            session: String::new(),
            started: "2026-12-01T10:00:00Z".parse().expect("a datetime"),
            finished: None,
            skip_reason: if skipped {
                "skip".to_string()
            } else {
                String::new()
            },
            outcome: None,
            reason: String::new(),
            tasks: Vec::new(),
            store_digest: Default::default(),
            digest_at: None,
        }
    }

    #[test]
    fn transcript_dirs_come_from_the_kept_files_of_every_unskipped_implement_run() {
        let root = tempfile::tempdir().unwrap();
        let root = root.path();
        let runs = root.join(".implement-runs").join("s");
        std::fs::create_dir_all(&runs).unwrap();
        for dir in ["t/old", "t/b", "t/skipped"] {
            std::fs::create_dir_all(root.join(dir)).unwrap();
        }
        let keep = |run_id: &str, text: &str| {
            std::fs::write(kept_file(&runs, run_id), text).unwrap();
        };
        keep("wf_1", "t/old\n");
        keep("wf_2", "\n  t/old  \n");
        keep("wf_4", "t/b\n");
        keep("wf_5", "t/skipped\n");
        keep("wf_6", "t/gone\n");
        let mut plan = PlanStore::default();
        assert_eq!(kept_transcripts(&plan, "A", root, &runs), (vec![], vec![]));
        plan.runs = vec![
            implement_run("implement:A", false, "wf_1"),
            implement_run("implement:A", false, "wf_2"),
            implement_run("implement:A", false, "wf_3"),
            implement_run("implement:B", false, "wf_4"),
            implement_run("implement:A", true, "wf_5"),
            implement_run("implement:A", false, "wf_6"),
            implement_run("implement:A", false, ""),
        ];
        assert_eq!(
            kept_transcripts(&plan, "A", root, &runs),
            (
                vec![root.join("t/old")],
                vec![
                    "wf_3".to_string(),
                    "wf_6".to_string(),
                    "implement:A".to_string()
                ]
            )
        );
        assert_eq!(
            kept_transcripts(&plan, "B", root, &runs),
            (vec![root.join("t/b")], vec![])
        );
    }

    #[test]
    fn a_verdict_is_dropped_before_an_override_matches() {
        assert_eq!(without_verdict("a: cargo test — breach"), "a: cargo test");
        assert_eq!(without_verdict("a: cargo test — allowed"), "a: cargo test");
        assert_eq!(without_verdict("a: cargo test"), "a: cargo test");
    }
}
