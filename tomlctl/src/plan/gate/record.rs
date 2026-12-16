//! The `plan run gate` leaf: records one run of a milestone's gate as a
//! `[[gate_round]]`, keyed on `(milestone, round, seq)`, from one row per
//! command the caller ran, given as NDJSON or parsed from the verification
//! agent's returned text. A call without `--rerun` records a new run of the
//! round; with it, the call merges into the round's latest run, replacing the
//! commands it names. With `--narrow`, the run is a fix round's narrow run,
//! held to exactly the narrow list; it passes the gate only when the closing-run rule lets it stand ([`verdict::Closing::closes`]). The tail of each non-pass command's log is kept under
//! `.claude/flows/<slug>/gates/`; a log that cannot be read stores `""` and
//! never fails the record. A failing run also records the digests of every
//! file the milestone's rows name. With `--base`, the rows are instead the
//! milestone base's rerun of the latest run's failing commands, matched to
//! them by order, and only the commands' `base_*` fields are written. With
//! `--accept`, a JSON payload records the user's settling of the round's
//! latest run as a `[[gate_accept]]`, checked against that run's commands.
//! A `--blocks` file beside a list runner's `list.toml` and `.log.passed`
//! files also gives each command its tier and `base` mark, and has a full run
//! evaluate the gate list's proofs, each recorded as a row of its own. There
//! an owed command with no block is recorded `not_run` when `list.toml` does
//! not hold it or `result.json` left it for an earlier tier's failure. One an
//! earlier tier's failure left keeps the run from passing until a `--rerun`
//! replaces it; one `list.toml` does not hold was held out of the run by
//! judgement, is marked `held`, and is owed by the gate's standing, not by
//! the run's outcome.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result};
use serde_json::{Map, Value as JsonValue, json};
use sha2::{Digest, Sha256};

use super::blocks as gate_blocks;
use super::list;
use super::verdict;
use crate::cli::PlanRunGateArgs;
use crate::errors::{ErrorKind, tagged_err};
use crate::gate::run_dir::{self, IdFile, ListEntry, NotRunReason, Outcome, RunListResult};
use crate::gate::runner::{self, LogFacts, Pattern, parse_log, without_passes};
use crate::gates_config::GatesConfig;
use crate::integrity::hex_lower;
use crate::io::{read_json_value_from_arg, read_ndjson_source, read_text_arg, repo_or_cwd_root};
use crate::items::{parse_ndjson_batch, row_err, row_string, row_strings};
use crate::output::{Rows, print_json_compact, print_rows_compact};
use crate::plan::emit::load_milestone_store;
use crate::plan::emit::spec_of;
use crate::plan::schema::{
    AcceptedCommand, CommandOutcome, GateAccept, GateAcceptKind, GateCommand, GateOutcome,
    GateRound, GateScope, HELD_JUDGEMENT, PlanStore, TreeEntry,
};
use crate::plan::store;
use crate::tasks::schema::{Store, normal_path};

type Row = Map<String, JsonValue>;

const ROW_KEYS: &[&str] = &[
    "command",
    "outcome",
    "exit",
    "duration_s",
    "summary",
    "failed_ids",
    "log",
];

const SKIP_KEY: &str = "skip";
/// Both digests of a tree entry whose path could not be read as a file.
pub(super) const DELETED: &str = "deleted";

const GATES_DIR: &str = "gates";
/// The repo-root directory implement gives each gate run's `run_dir` under.
const TAIL_LINES: usize = 200;
const TAIL_BYTES: usize = 64 * 1024;

/// One parsed row; `source` is the log path as the caller gave it.
struct Staged {
    command: GateCommand,
    source: String,
}

pub(in crate::plan) fn run(args: PlanRunGateArgs) -> Result<()> {
    let PlanRunGateArgs {
        target,
        milestone,
        round,
        ndjson,
        blocks,
        rerun,
        narrow,
        base,
        accept,
        json,
        integrity,
    } = args;
    let scope = if narrow {
        GateScope::Narrow
    } else {
        GateScope::Full
    };
    let slug = target.slug.as_str();
    if accept {
        let json = json.ok_or_else(|| refusal("`plan run gate --accept` needs `--json <src>`"))?;
        return record_accept(slug, &milestone, round, &json, &integrity);
    }
    let tasks = load_milestone_store(slug, &milestone, integrity.verify_integrity)?;
    check_file_safe(&milestone)?;
    if narrow && round == 0 {
        return Err(refusal(
            "`--narrow` records a fix round's run, and round 0 is the milestone's first full \
             gate run: record it without `--narrow`",
        ));
    }
    let root = repo_or_cwd_root()?;
    let run_dir = match blocks.as_deref() {
        Some(src) if src != "-" && !base => RunDir::load(Path::new(src), &root),
        _ => None,
    };
    let rows = match (ndjson, blocks) {
        (_, Some(blocks)) => gate_blocks::parse(
            &read_blocks_source(&blocks)?,
            |source| read_gate_log(source, &root),
            base,
        )?,
        (Some(ndjson), None) => parse_ndjson_batch(&read_ndjson_source(&ndjson)?)?,
        (None, None) => {
            return Err(refusal(
                "`plan run gate` needs `--ndjson <src>` or `--blocks <src>`",
            ));
        }
    };
    let plan_path = store::resolve(slug)?;
    if base {
        return record_base(BaseCall {
            slug,
            plan_path: &plan_path,
            integrity: &integrity,
            tasks: &tasks,
            milestone: &milestone,
            round,
            rows: &rows,
        });
    }
    let mut staged = parse_rows(&rows)?;
    let proofs = match &run_dir {
        Some(run_dir) => {
            let requests = if plan_path.is_file() {
                let read = crate::cli::ReadIntegrityArgs {
                    verify_integrity: integrity.verify_integrity,
                    strict_read: false,
                };
                store::load(&plan_path, &read)?.requests
            } else {
                Vec::new()
            };
            let gates = list::milestone_config(&tasks, &requests, &milestone, &root)?;
            for row in &mut staged {
                run_dir.mark(row, &gates.config, &root);
            }
            if scope == GateScope::Full {
                evaluate_proofs(&ProofCall {
                    tasks: &tasks,
                    milestone: &milestone,
                    root: &root,
                    gates: &gates,
                    run_dir,
                    staged: &staged,
                    rerun,
                })?
            } else {
                Vec::new()
            }
        }
        None => Vec::new(),
    };
    let files = milestone_files(&tasks, &milestone);
    let gates = store::flow_dir(&plan_path).join(GATES_DIR);
    let relative_gates = format!(".claude/flows/{slug}/{GATES_DIR}");
    let at = crate::time::now_toml_datetime()?;
    // The config only picks which pass lines leave a kept tail, so a
    // malformed one reads as empty rather than refusing the record.
    let gates_config = crate::gates_config::load(&root).unwrap_or_default();

    let (outcome, commands, unread, standing) = store::mutate(&plan_path, &integrity, |plan| {
        let owed = if rerun {
            None
        } else if narrow {
            let owed: Vec<String> = list::narrow_list(plan, &tasks, &milestone, round - 1, &root)?
                .iter()
                .filter_map(|entry| entry["command"].as_str().map(str::to_string))
                .collect();
            Some((owed, Some(round - 1)))
        } else {
            let owed = verdict::owed(plan, &tasks, &milestone, round, &root)?.commands;
            Some((owed, None))
        };
        if let Some((owed, after)) = owed {
            if let Some(run_dir) = &run_dir {
                let unrun: Vec<Staged> = owed
                    .iter()
                    .filter(|command| !staged.iter().any(|s| s.command.command == **command))
                    .filter_map(|command| run_dir.unrun(command, &root))
                    .collect();
                staged.extend(unrun);
            }
            let named: Vec<&str> = staged.iter().map(|s| s.command.command.as_str()).collect();
            match after {
                Some(after) => check_exact(&owed, &named, after)?,
                None => check_complete(&owed, &named)?,
            }
        }
        let index = target_round(plan, &milestone, round, scope, rerun, at)?;
        let gate = &mut plan.gate_rounds[index];
        let seq = gate.seq;
        let mut unread = Vec::new();
        for Staged {
            mut command,
            source,
        } in staged
        {
            let position = place(&mut gate.commands, &mut command);
            if command.outcome != CommandOutcome::Pass && !source.is_empty() {
                let name = format!("{milestone}-r{round}-s{seq}-c{}.log", position + 1);
                let runner = runner::recognise(&command.command, &gates_config)
                    .and_then(|recognised| recognised.runner);
                if keep_tail(Path::new(&source), &root, &gates, &name, runner.as_deref())? {
                    command.log = format!("{relative_gates}/{name}");
                } else {
                    unread.push(command.command.clone());
                }
            }
            gate.commands[position] = command;
        }
        for proof in proofs {
            match gate
                .commands
                .iter()
                .position(|c| c.command == proof.command && c.source == proof.source)
            {
                Some(position) => gate.commands[position] = proof,
                None => gate.commands.push(proof),
            }
        }
        gate.at = at;
        gate.outcome = verdict::round_outcome(&gate.commands);
        gate.pre_gate = verdict::pre_gate(&gate.commands);
        gate.tree = if gate.outcome == GateOutcome::Fail && gate.scope == GateScope::Full {
            tree(&root, &files)
        } else {
            Vec::new()
        };
        let commands: Vec<JsonValue> = gate.commands.iter().map(printed_command).collect();
        let outcome = gate.outcome;
        let pre_gate = gate.pre_gate;
        Ok((
            (outcome, pre_gate),
            commands,
            unread,
            verdict::standing(plan, &tasks, &milestone, &root)?,
        ))
    })?;
    let (outcome, trivial_only) = outcome;
    let gate_passed = standing.stands();

    let mut printed = json!({
        "ok": true,
        "milestone": milestone,
        "round": round,
        "scope": scope.as_str(),
        "outcome": outcome.as_str(),
        "gate_passed": gate_passed,
        "commands": commands,
        "unread": unread,
    });
    if trivial_only {
        printed["pre_gate"] = json!(true);
    }
    if let verdict::Standing::Owes { held, unjudged } = &standing {
        printed["owes"] = held
            .iter()
            .map(|held| json!({ "command": held.command, "held": held.by.as_str() }))
            .chain(unjudged.iter().map(|proof| {
                json!({ "command": proof.command, "source": proof.source, "unjudged": true })
            }))
            .collect();
    }
    print_rows_compact(&printed, Rows::Field("commands"))
}

/// The position in `commands` a staged row replaces, pushed when it names a
/// new command. A row for an unjudged proof's check replaces that proof's
/// row and keeps its `source`, so the run no longer owes it.
fn place(commands: &mut Vec<GateCommand>, command: &mut GateCommand) -> usize {
    let found = commands
        .iter()
        .position(|c| c.unjudged && c.command == command.command)
        .or_else(|| commands.iter().position(|c| c.command == command.command));
    match found {
        Some(position) => {
            let replaced = &commands[position];
            if replaced.unjudged && command.source.is_empty() {
                command.source = replaced.source.clone();
            }
            position
        }
        None => {
            commands.push(command.clone());
            commands.len() - 1
        }
    }
}

/// A recorded command as the leaf prints it; `source` and `base` only when
/// set, and `summary` for a proof or a command left `not_run`.
fn printed_command(c: &GateCommand) -> JsonValue {
    let mut printed = json!({"command": c.command, "outcome": c.outcome.as_str(), "log": c.log});
    if !c.source.is_empty() {
        printed["source"] = json!(c.source);
    }
    if !c.source.is_empty() || c.outcome == CommandOutcome::NotRun {
        printed["summary"] = json!(c.summary);
    }
    if !c.base.is_empty() {
        printed["base"] = json!(c.base);
    }
    if c.unjudged {
        printed["unjudged"] = json!(true);
    }
    printed
}

const BASE_SKIP: &str = "skip";

/// The run directory a `--blocks` file sits in, when it holds a `list.toml`
/// and at least one `.log.passed` file, which only the list runner writes.
struct RunDir {
    dir: PathBuf,
    entries: Vec<ListEntry>,
}

impl RunDir {
    /// None for a directory a list runner did not leave, or a `list.toml`
    /// the runner would refuse: such a run records as one with no list.
    fn load(blocks: &Path, root: &Path) -> Option<RunDir> {
        let dir = match blocks.parent() {
            Some(parent) if !parent.as_os_str().is_empty() => parent.to_path_buf(),
            _ => PathBuf::from("."),
        };
        let entries = run_dir::read_list(&dir).ok()?.entries;
        let run_dir = RunDir { dir, entries };
        run_dir
            .entries
            .iter()
            .any(|entry| run_dir.read_ids(&entry.id, IdFile::Passed, root).is_some())
            .then_some(run_dir)
    }

    fn entry(&self, command: &str) -> Option<&ListEntry> {
        self.entries.iter().find(|entry| entry.command == command)
    }

    fn log(&self, id: &str) -> PathBuf {
        run_dir::log_path(&self.dir, id)
    }

    /// The `kind` id file of command `id`, read as `read_gate_log` reads a
    /// log.
    fn read_ids(&self, id: &str, kind: IdFile, root: &Path) -> Option<Vec<String>> {
        let bytes = read_gate_log(&run_dir::id_path(&self.log(id), kind), root)?;
        Some(run_dir::parse_ids(&bytes))
    }

    /// The `not_run` row of an owed command the blocks file gives no row:
    /// one `list.toml` does not hold was held out of this directory, and is
    /// marked held by judgement, and one whose `result.json` row is `not_run`
    /// with reason `tier` waited on an earlier tier's failure. None for any
    /// other, which stays owed.
    fn unrun(&self, command: &str, root: &Path) -> Option<Staged> {
        let (tier, summary, held) = match self.entry(command) {
            None => (
                String::new(),
                "not run: held out of this run".to_string(),
                HELD_JUDGEMENT.to_string(),
            ),
            Some(entry) => {
                let result =
                    RunListResult::parse(&read_gate_log(&self.dir.join(run_dir::RESULT), root)?)?;
                let ran = result.commands.iter().find(|ran| ran.id == entry.id)?;
                if ran.outcome != Outcome::NotRun || ran.reason != Some(NotRunReason::Tier) {
                    return None;
                }
                let summary = match &result.stopped_after_tier {
                    Some(stopped) => format!("not run: tier {stopped} failed first"),
                    None => "not run: an earlier tier failed".to_string(),
                };
                (entry.tier().to_string(), summary, String::new())
            }
        };
        Some(Staged {
            command: GateCommand {
                command: command.to_string(),
                outcome: CommandOutcome::NotRun,
                exit: None,
                duration_s: 0,
                summary,
                failed_ids: Vec::new(),
                log: String::new(),
                base_checked: false,
                base_failed_ids: Vec::new(),
                base_whole_failed: false,
                source: String::new(),
                tier,
                base: String::new(),
                held,
                unjudged: false,
            },
            source: String::new(),
        })
    }

    /// Gives a recorded command its list tier and, for a failure whose
    /// target paths are all new in the working tree, or whose log names only
    /// repo paths new there, `base = "skip"`.
    fn mark(&self, staged: &mut Staged, config: &GatesConfig, root: &Path) {
        let entry = self.entry(&staged.command.command);
        if let Some(entry) = entry {
            staged.command.tier = entry.tier().to_string();
        }
        if staged.command.outcome != CommandOutcome::Fail {
            return;
        }
        let targets = target_paths(&staged.command.command, config);
        if !targets.is_empty()
            && has_head(root)
            && targets
                .iter()
                .all(|rel| rel.as_deref().is_some_and(|rel| new_at(root, rel)))
        {
            staged.command.base = BASE_SKIP.to_string();
            return;
        }
        if staged.source.is_empty() {
            return;
        }
        let Some(bytes) = read_gate_log(Path::new(&staged.source), root) else {
            return;
        };
        let runner = entry.and_then(|entry| entry.runner.clone()).or_else(|| {
            runner::recognise(&staged.command.command, config).and_then(|rec| rec.runner)
        });
        let paths = parse_log(&bytes, runner.as_deref()).paths;
        let scope = runner::path_scope(&staged.command.command, config, root).dir;
        let new = |path: &String| {
            runner::join_rel(&scope, path)
                .is_some_and(|rel| root.join(&rel).is_file() && !at_head(root, &rel))
        };
        if !paths.is_empty() && paths.iter().all(new) {
            staged.command.base = BASE_SKIP.to_string();
        }
    }

    /// The passed and failed ids the list runner left for `gate`, with the
    /// facts of its log for the binaries a pattern may name; none when the
    /// gate has no entry or no `.log.passed` file.
    fn ids(&self, gate: &str, root: &Path) -> Option<GateIds> {
        let entry = self.entry(gate)?;
        let passed = self.read_ids(&entry.id, IdFile::Passed, root)?;
        let failed = self
            .read_ids(&entry.id, IdFile::Failed, root)
            .unwrap_or_default();
        let log = read_gate_log(&self.log(&entry.id), root).unwrap_or_default();
        let facts = parse_log(&log, entry.runner.as_deref());
        if !entry
            .runner
            .as_deref()
            .is_some_and(runner::proves_by_qualified_name)
        {
            return Some(GateIds {
                passed,
                failed,
                facts,
                qualified: None,
            });
        }
        let qualified = qualified_ids(&self.log(&entry.id), &failed, root);
        Some(GateIds {
            passed,
            failed,
            facts,
            qualified: Some(qualified),
        })
    }
}

/// The fully qualified names the list runner left beside `log`, the log of a
/// gate or of one inner runner of a wrapper, whose `failed` ids are given;
/// none when it left no passed names.
fn qualified_ids(log: &Path, failed: &[String], root: &Path) -> Option<QualifiedIds> {
    let read = |path: PathBuf| -> Option<Vec<String>> {
        read_gate_log(&path, root).map(|bytes| run_dir::parse_ids(&bytes))
    };
    let failed_names = read(runner::qualified_path(&run_dir::id_path(
        log,
        IdFile::Failed,
    )));
    read(runner::qualified_path(&run_dir::id_path(
        log,
        IdFile::Passed,
    )))
    .map(|passed_names| QualifiedIds {
        unnamed_failure: failed_names.is_none() && !failed.is_empty(),
        passed: passed_names,
        failed: failed_names.unwrap_or_default(),
        assemblies: read(runner::assemblies_path(log)).unwrap_or_default(),
    })
}

impl RunDir {
    /// The passed and failed ids the list runner left for the inner `runner`
    /// of the wrapper `gate`, with the facts of the log read by that runner;
    /// none when the gate has no entry, declares no such runner, or that
    /// runner's report was not written. A runner proved by fully qualified
    /// name is judged on the names its reports left beside its id files.
    fn runner_ids(&self, gate: &str, runner: &str, root: &Path) -> Option<GateIds> {
        let entry = self.entry(gate)?;
        if !entry.runners.iter().any(|inner| inner.runner == runner) {
            return None;
        }
        let runner_log = run_dir::runner_log_path(&self.dir, &entry.id, runner);
        let ids = |kind| {
            let path = run_dir::id_path(&runner_log, kind);
            read_gate_log(&path, root).map(|bytes| run_dir::parse_ids(&bytes))
        };
        let passed = ids(IdFile::Passed)?;
        let failed = ids(IdFile::Failed).unwrap_or_default();
        let log = read_gate_log(&self.log(&entry.id), root).unwrap_or_default();
        let qualified = runner::proves_by_qualified_name(runner)
            .then(|| qualified_ids(&runner_log, &failed, root));
        Some(GateIds {
            passed,
            failed,
            facts: parse_log(&log, Some(runner)),
            qualified,
        })
    }
}

struct GateIds {
    passed: Vec<String>,
    failed: Vec<String>,
    facts: LogFacts,
    /// For a gate proved by fully qualified name, the names its run left;
    /// `Some(None)` when it left none, which proves nothing.
    qualified: Option<Option<QualifiedIds>>,
}

/// The fully qualified names of a .NET gate's passed and failed tests, and
/// the assemblies its reports ran.
struct QualifiedIds {
    passed: Vec<String>,
    failed: Vec<String>,
    /// A failed test has no fully qualified name, as one only the log named.
    unnamed_failure: bool,
    assemblies: Vec<String>,
}

/// The repo-relative paths a recognised `command` targets: its `cd`
/// directory, then its manifest path and scope paths resolved against the
/// directory it runs from. None stands for a path outside the repository.
fn target_paths(command: &str, config: &GatesConfig) -> Vec<Option<String>> {
    let Some(recognised) = runner::recognise(command, config) else {
        return Vec::new();
    };
    let scope = &recognised.scope;
    let base = scope
        .cd
        .as_deref()
        .or(scope.cwd.as_deref())
        .and_then(|dir| runner::join_rel("", dir))
        .unwrap_or_default();
    scope
        .cd
        .iter()
        .map(|cd| runner::join_rel("", cd))
        .chain(
            scope
                .manifest_path
                .iter()
                .chain(&scope.paths)
                .map(|path| runner::join_rel(&base, path)),
        )
        .collect()
}

/// Whether `rel` exists in the working tree at `root` but not at `HEAD`; the
/// repository root never counts as new.
fn new_at(root: &Path, rel: &str) -> bool {
    !rel.is_empty() && root.join(rel).exists() && !at_head(root, rel)
}

/// Whether git resolves `HEAD` at `root`, so a path `at_head` denies is one
/// `HEAD` lacks rather than one git could not look up.
fn has_head(root: &Path) -> bool {
    at_head_spec(root, "HEAD^{commit}")
}

/// Whether `HEAD` holds `rel`; false when git cannot say, as in a repository
/// with no commit.
fn at_head(root: &Path, rel: &str) -> bool {
    at_head_spec(root, &format!("HEAD:{rel}"))
}

/// Whether `git cat-file -e` finds the object `spec` names.
fn at_head_spec(root: &Path, spec: &str) -> bool {
    Command::new("git")
        .arg("-C")
        .arg(root)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .args(["cat-file", "-e", "--end-of-options", spec])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|status| status.success())
}

struct ProofCall<'a> {
    tasks: &'a Store,
    milestone: &'a str,
    root: &'a Path,
    gates: &'a list::MilestoneConfig,
    run_dir: &'a RunDir,
    staged: &'a [Staged],
    rerun: bool,
}

/// One row per proof of the milestone's gate list: `pass` when a passed id
/// of its covering gate matches the pattern and no failed id does, `fail`
/// otherwise, and `not_run` when that gate did not run to an end in this
/// call. A `not_run` proof whose gate passed or was flaky is marked
/// `unjudged`: the gate could not judge it, so the standing owes it a run of
/// its own. Under `--rerun` a proof whose gate this call does not name is
/// left as the run holds it.
fn evaluate_proofs(call: &ProofCall<'_>) -> Result<Vec<GateCommand>> {
    let sets = list::gate_sets_with(call.tasks, call.milestone, call.root, call.gates)?;
    let mut rows = Vec::new();
    for proof in &sets.proofs {
        let (Some(task), Some(index), Some(gate), Some(pattern_text)) = (
            proof["task"].as_u64().and_then(|n| u32::try_from(n).ok()),
            proof["accept"]
                .as_u64()
                .and_then(|n| usize::try_from(n).ok()),
            proof["gate"].as_str(),
            proof["pattern"].as_str(),
        ) else {
            continue;
        };
        let Some(check) = call
            .tasks
            .items
            .iter()
            .find(|row| row.id == task)
            .and_then(|row| spec_of(call.tasks, row))
            .and_then(|spec| spec.accept.get(index))
            .map(|accept| accept.check.clone())
        else {
            continue;
        };
        let ran = call.staged.iter().find(|s| s.command.command == gate);
        if ran.is_none() && call.rerun {
            continue;
        }
        let finished = ran.filter(|s| {
            matches!(
                s.command.outcome,
                CommandOutcome::Pass | CommandOutcome::Flaky | CommandOutcome::Fail
            )
        });
        // A gate that passed but leaves its proof unproved owes the proof a
        // run of its own; one that failed already keeps the round from passing.
        let passed = ran.is_some_and(|s| {
            matches!(
                s.command.outcome,
                CommandOutcome::Pass | CommandOutcome::Flaky
            )
        });
        let through = runner::narrows_through_at(&check, gate, &call.gates.config, Some(call.root));
        let inner = match &through {
            Some((_, inner)) => inner.clone(),
            None => proof["runner"].as_str().map(str::to_string),
        };
        let pattern = through
            .map(|(pattern, _)| pattern)
            .or_else(|| Pattern::parse(pattern_text));
        let ids = finished.and_then(|_| match &inner {
            Some(inner) => call.run_dir.runner_ids(gate, inner, call.root),
            None => call.run_dir.ids(gate, call.root),
        });
        let project = runner::project_assemblies(&check, gate, &call.gates.config, Some(call.root));
        let (outcome, summary, failed_ids) = match (ids, pattern) {
            (Some(ids), Some(pattern)) => {
                judge(&ids, &pattern, pattern_text, gate, project.as_deref())
            }
            (None, Some(_)) if finished.is_some() && inner.is_some() => (
                CommandOutcome::NotRun,
                format!(
                    "its covering gate `{gate}` left no fresh report of its `{}` runner",
                    inner.as_deref().unwrap_or_default()
                ),
                Vec::new(),
            ),
            (None, Some(_)) if passed => (
                CommandOutcome::NotRun,
                format!("its covering gate `{gate}` left no report of its tests"),
                Vec::new(),
            ),
            (_, None) if passed => (
                CommandOutcome::NotRun,
                format!("its pattern `{pattern_text}` could not be read"),
                Vec::new(),
            ),
            _ => (
                CommandOutcome::NotRun,
                format!("its covering gate `{gate}` did not run"),
                Vec::new(),
            ),
        };
        let unjudged = passed && outcome == CommandOutcome::NotRun;
        rows.push(GateCommand {
            command: check,
            outcome,
            exit: None,
            duration_s: 0,
            summary,
            failed_ids,
            log: String::new(),
            base_checked: false,
            base_failed_ids: Vec::new(),
            base_whole_failed: false,
            source: format!("accept:{task}:{index}"),
            tier: String::new(),
            base: String::new(),
            held: String::new(),
            unjudged,
        });
    }
    Ok(rows)
}

/// A proof's outcome, summary and the failed ids its pattern matches. A gate
/// proved by fully qualified name is judged on those names alone, and leaves
/// the proof `not_run` when its run left none, named no failed test, or, for
/// a check of one `project` under the gate's solution, ran none of the
/// project's assemblies.
fn judge(
    ids: &GateIds,
    pattern: &Pattern,
    text: &str,
    gate: &str,
    project: Option<&[String]>,
) -> (CommandOutcome, String, Vec<String>) {
    let unproved = |why: &str| {
        (
            CommandOutcome::NotRun,
            format!("its covering gate `{gate}` {why}"),
            Vec::new(),
        )
    };
    let (passed, failed) = match &ids.qualified {
        None => {
            let matching = |list: &[String]| -> Vec<String> {
                list.iter()
                    .filter(|id| pattern.matches_in(id, &ids.facts) == Some(true))
                    .cloned()
                    .collect()
            };
            (matching(&ids.passed), matching(&ids.failed))
        }
        Some(None) => return unproved("left no fully qualified test names"),
        Some(Some(names)) => {
            if names.unnamed_failure {
                return unproved("failed a test its reports give no fully qualified name");
            }
            if let Some(project) = project
                && !project
                    .iter()
                    .any(|assembly| names.assemblies.contains(assembly))
            {
                return unproved("ran no assembly of the check's project");
            }
            let matching = |list: &[String]| -> Vec<String> {
                list.iter()
                    .filter(|name| pattern.matches_qualified(name) == Some(true))
                    .cloned()
                    .collect()
            };
            (matching(&names.passed), matching(&names.failed))
        }
    };
    if !failed.is_empty() {
        let summary = format!("{} failed tests match {text}", failed.len());
        (CommandOutcome::Fail, summary, failed)
    } else if passed.is_empty() {
        (
            CommandOutcome::Fail,
            format!("no passed test matches {text}"),
            Vec::new(),
        )
    } else {
        let summary = format!("{} passed tests match {text}", passed.len());
        (CommandOutcome::Pass, summary, Vec::new())
    }
}

/// A normal round must carry a row for every command the gate list owes it,
/// a `not_run` row from the run directory included.
fn check_complete(owed: &[String], named: &[&str]) -> Result<()> {
    let missing: Vec<&str> = owed
        .iter()
        .map(String::as_str)
        .filter(|command| !named.contains(command))
        .collect();
    if missing.is_empty() {
        return Ok(());
    }
    Err(refusal(format!(
        "the round has no row for {}: record a row for every command of `plan emit gate-list`, \
         or pass `--rerun` to merge a narrowed rerun into the latest run",
        missing
            .iter()
            .map(|command| format!("`{command}`"))
            .collect::<Vec<_>>()
            .join(", ")
    )))
}

/// A narrow round must carry a row for exactly the commands of its narrow list.
fn check_exact(owed: &[String], named: &[&str], after: u32) -> Result<()> {
    let missing: Vec<String> = owed
        .iter()
        .filter(|command| !named.contains(&command.as_str()))
        .map(|command| format!("`{command}`"))
        .collect();
    let extra: Vec<String> = named
        .iter()
        .filter(|command| !owed.iter().any(|o| o == *command))
        .map(|command| format!("`{command}`"))
        .collect();
    if missing.is_empty() && extra.is_empty() {
        return Ok(());
    }
    let mut problems = Vec::new();
    if !missing.is_empty() {
        problems.push(format!("has no row for {}", missing.join(", ")));
    }
    if !extra.is_empty() {
        problems.push(format!(
            "names {}, which the list does not",
            extra.join(", ")
        ));
    }
    Err(refusal(format!(
        "the narrow round {}: record a row for exactly each command of \
         `plan emit gate-list --narrow {after}`",
        problems.join(" and ")
    )))
}

fn refusal(message: impl Into<String>) -> anyhow::Error {
    tagged_err(ErrorKind::Validation, None, message)
}

/// The milestone id names the kept log files, so it must not reach outside
/// the gates directory or carry a character a file name cannot.
fn check_file_safe(milestone: &str) -> Result<()> {
    let safe = !milestone.is_empty()
        && !milestone.starts_with('.')
        && milestone
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
    if safe {
        Ok(())
    } else {
        Err(refusal(format!(
            "`--milestone {milestone}` cannot name a gate log file: use letters, digits, `-`, `_` and `.`"
        )))
    }
}

/// The index of the gate run this call writes: a new one with the next `seq`,
/// or under `rerun` the round's latest, refused when the round has none or
/// when its scope is not the call's.
fn target_round(
    plan: &mut PlanStore,
    milestone: &str,
    round: u32,
    scope: GateScope,
    rerun: bool,
    at: toml::value::Datetime,
) -> Result<usize> {
    let latest = latest_run(plan, milestone, round);
    if rerun {
        let index = latest.map(|(index, _)| index).ok_or_else(|| {
            refusal(format!(
                "`--rerun` needs a recorded gate run of milestone {milestone} round {round}, \
                 and there is none: record the round without `--rerun` first"
            ))
        })?;
        let held = plan.gate_rounds[index].scope;
        if held != scope {
            return Err(refusal(format!(
                "`--rerun` merges into the round's latest run, which is {}: pass `--narrow` \
                 exactly when that run is narrow",
                held.as_str()
            )));
        }
        return Ok(index);
    }
    let seq = latest.map_or(0, |(_, seq)| seq).saturating_add(1);
    plan.gate_rounds.push(GateRound {
        milestone: milestone.to_string(),
        round,
        seq,
        at,
        scope,
        outcome: GateOutcome::Pass,
        commands: Vec::new(),
        tree: Vec::new(),
        pre_gate: false,
    });
    Ok(plan.gate_rounds.len() - 1)
}

/// The index and `seq` of the round's latest recorded run.
fn latest_run(plan: &PlanStore, milestone: &str, round: u32) -> Option<(usize, u32)> {
    plan.gate_rounds
        .iter()
        .enumerate()
        .filter(|(_, g)| g.milestone == milestone && g.round == round)
        .max_by_key(|(_, g)| g.seq)
        .map(|(index, g)| (index, g.seq))
}

struct BaseCall<'a> {
    slug: &'a str,
    plan_path: &'a Path,
    integrity: &'a crate::cli::WriteIntegrityArgs,
    tasks: &'a Store,
    milestone: &'a str,
    round: u32,
    rows: &'a [(usize, Row)],
}

/// One row of a base call: a command rerun at base, or the place of one that
/// was not.
enum BaseRow {
    Ran(Box<GateCommand>),
    Skip(String),
}

/// Writes the `base_*` fields of every `fail` command of the round's latest
/// run, the i-th row of the call answering the i-th such command.
fn record_base(call: BaseCall<'_>) -> Result<()> {
    let BaseCall {
        slug,
        plan_path,
        integrity,
        tasks,
        milestone,
        round,
        rows,
    } = call;
    let base_rows = rows
        .iter()
        .map(|(line, row)| Ok((*line, parse_base_row(*line, row)?)))
        .collect::<Result<Vec<_>>>()?;
    let gates: BTreeSet<&str> = tasks
        .milestones
        .iter()
        .filter(|m| m.id == milestone)
        .flat_map(|m| m.gates.iter().map(String::as_str))
        .collect();
    let root = repo_or_cwd_root()?;

    let commands = store::mutate(plan_path, integrity, |plan| {
        let (index, seq) = latest_run(plan, milestone, round).ok_or_else(|| {
            refusal(format!(
                "`--base` needs a recorded gate run of milestone {milestone} round {round}, \
                 and there is none: record it first with `tomlctl plan run gate --slug {slug} \
                 --milestone {milestone} --round {round} --blocks <src>`"
            ))
        })?;
        let stands_for = list::stands_for(plan, tasks, &plan.gate_rounds[index], &root)?;
        let gate = &mut plan.gate_rounds[index];
        let failing: Vec<usize> = gate
            .commands
            .iter()
            .enumerate()
            .filter(|(_, c)| c.outcome == CommandOutcome::Fail)
            .map(|(position, _)| position)
            .collect();
        if failing.len() != base_rows.len() {
            return Err(refusal(format!(
                "`--base` gave {} rows, and run {seq} of milestone {milestone} round {round} \
                 has {} failing commands: give one per failing command, in the order the run \
                 lists them, with `skip: <command>` in the place of one not rerun at base",
                base_rows.len(),
                failing.len()
            )));
        }
        for (&position, (line, base_row)) in failing.iter().zip(&base_rows) {
            let held = gate.commands[position].command.as_str();
            let fulls = list::full_commands(&stands_for, held);
            if let BaseRow::Skip(named) = base_row
                && named != held
                && !fulls.contains(&named.as_str())
            {
                let either = if fulls == [held] {
                    String::new()
                } else {
                    let named: Vec<String> = fulls.iter().map(|f| format!("`{f}`")).collect();
                    format!(", which stands for {}", named.join(", "))
                };
                return Err(row_err(
                    *line,
                    format!(
                        "`skip: {named}` stands in the place of `{held}`{either}, the run's \
                         failing command at that position"
                    ),
                ));
            }
        }
        let mut kept = Vec::with_capacity(failing.len());
        for (&position, (_, base_row)) in failing.iter().zip(&base_rows) {
            let command = &mut gate.commands[position];
            let is_gate = list::full_commands(&stands_for, command.command.as_str())
                .iter()
                .any(|full| gates.contains(full));
            kept.push(apply_base(command, base_row, is_gate));
        }
        Ok(failing
            .iter()
            .zip(kept)
            .map(|(&position, kept)| {
                let c = &gate.commands[position];
                let mut row = json!({
                    "command": c.command,
                    "base_checked": c.base_checked,
                    "base_failed_ids": c.base_failed_ids,
                    "base_whole_failed": c.base_whole_failed,
                    "base_failure": verdict::is_base_failure(c),
                });
                if let Some(summary) = kept {
                    row["base_summary"] = JsonValue::String(summary);
                }
                row
            })
            .collect::<Vec<JsonValue>>())
    })?;

    print_rows_compact(
        &json!({
            "ok": true,
            "milestone": milestone,
            "round": round,
            "base": true,
            "commands": commands,
        }),
        Rows::Field("commands"),
    )
}

fn parse_base_row(line: usize, row: &Row) -> Result<BaseRow> {
    match row.get(SKIP_KEY) {
        None | Some(JsonValue::Bool(false)) => {
            let mut row = row.clone();
            row.remove(SKIP_KEY);
            Ok(BaseRow::Ran(Box::new(parse_row(line, &row)?.command)))
        }
        Some(JsonValue::Bool(true)) => {
            if let Some(key) = row
                .keys()
                .find(|key| !matches!(key.as_str(), "command" | SKIP_KEY))
            {
                return Err(row_err(
                    line,
                    format!("a `skip` row holds only `command` and `skip`, not `{key}`"),
                ));
            }
            row_string(line, "command", row.get("command"))?
                .filter(|c| !c.trim().is_empty())
                .map(BaseRow::Skip)
                .ok_or_else(|| row_err(line, "a `skip` row needs a non-empty `command`"))
        }
        Some(_) => Err(row_err(line, "`skip` must be a boolean")),
    }
}

/// A base result that timed out, like a skip, leaves the command unchecked.
/// A base failure listing no ids where the milestone run listed some, as one
/// whose project is absent at base, leaves it unchecked too and returns the
/// base summary; with no ids on either side the whole command failed at base.
fn apply_base(command: &mut GateCommand, base_row: &BaseRow, is_gate: bool) -> Option<String> {
    command.base_checked = false;
    command.base_failed_ids.clear();
    command.base_whole_failed = false;
    let BaseRow::Ran(result) = base_row else {
        return None;
    };
    match result.outcome {
        CommandOutcome::Timeout | CommandOutcome::NotRun => {}
        CommandOutcome::Pass | CommandOutcome::Flaky => command.base_checked = true,
        CommandOutcome::Fail if result.failed_ids.is_empty() => {
            if !command.failed_ids.is_empty() {
                return Some(result.summary.clone());
            }
            command.base_checked = true;
            command.base_whole_failed = is_gate;
        }
        CommandOutcome::Fail => {
            command.base_checked = true;
            command.base_failed_ids = command
                .failed_ids
                .iter()
                .filter(|id| result.failed_ids.contains(id))
                .cloned()
                .collect();
        }
    }
    None
}

/// A gate acceptance payload, checked for shape before the stores are read.
struct AcceptPayload {
    kind: GateAcceptKind,
    why: String,
    backlog: String,
    commands: Vec<AcceptedCommand>,
}

/// Upserts a `[[gate_accept]]` after checking every entry against the round's
/// latest run. An `accept` and an `extra-round` share the `(milestone, round)`
/// key; a `base` record is keyed beside them on `kind` too, and stores each
/// command as the full command it stands for, so a later run of either scope
/// matches it.
fn record_accept(
    slug: &str,
    milestone: &str,
    round: u32,
    json: &str,
    integrity: &crate::cli::WriteIntegrityArgs,
) -> Result<()> {
    let payload = parse_accept(&read_json_value_from_arg(json).context("parsing --json")?)?;
    let tasks = load_milestone_store(slug, milestone, integrity.verify_integrity)?;
    let root = repo_or_cwd_root()?;
    let at = crate::time::now_toml_datetime()?;
    let kind = payload.kind;
    let is_base = kind == GateAcceptKind::Base;

    store::mutate(&store::resolve(slug)?, integrity, |plan| {
        let (index, seq) = latest_run(plan, milestone, round).ok_or_else(|| {
            refusal(format!(
                "`--accept` needs a recorded gate run of milestone {milestone} round {round}, \
                 and there is none"
            ))
        })?;
        let run = &plan.gate_rounds[index];
        let stands_for = list::stands_for(plan, &tasks, run, &root)?;
        let covers = kind == GateAcceptKind::Accept
            && run.scope == GateScope::Narrow
            && verdict::closing_run(plan, &tasks, run, &root)?.accepts();
        let held: Vec<String> = verdict::owed(plan, &tasks, milestone, round, &root)?
            .held
            .into_iter()
            .map(|held| held.command)
            .collect();
        let fulls = check_accept(run, seq, &payload, &stands_for, &held, covers)?;
        let commands = if is_base {
            payload
                .commands
                .iter()
                .zip(fulls)
                .flat_map(|(command, fulls)| {
                    fulls.into_iter().map(|full| AcceptedCommand {
                        command: full,
                        failed_ids: command.failed_ids.clone(),
                    })
                })
                .collect()
        } else {
            payload.commands.clone()
        };
        let record = GateAccept {
            milestone: milestone.to_string(),
            round,
            at,
            kind,
            why: payload.why.clone(),
            backlog: payload.backlog.clone(),
            commands,
        };
        match plan.gate_accepts.iter_mut().find(|a| {
            a.milestone == milestone
                && a.round == round
                && (a.kind == GateAcceptKind::Base) == is_base
        }) {
            Some(earlier) => *earlier = record,
            None => plan.gate_accepts.push(record),
        }
        Ok(())
    })?;

    print_json_compact(&json!({
        "ok": true,
        "milestone": milestone,
        "round": round,
        "kind": kind.as_str(),
    }))
}

const ACCEPT_KEYS: &[&str] = &["kind", "why", "backlog", "commands"];
const ACCEPT_COMMAND_KEYS: &[&str] = &["command", "failed_ids"];

fn parse_accept(value: &JsonValue) -> Result<AcceptPayload> {
    let object = value.as_object().ok_or_else(|| {
        refusal(format!(
            "`--json` must be a JSON object with {}",
            ACCEPT_KEYS.join(", ")
        ))
    })?;
    check_keys(object, ACCEPT_KEYS, "the payload")?;
    let raw_kind = object
        .get("kind")
        .and_then(JsonValue::as_str)
        .ok_or_else(|| {
            refusal(format!(
                "the payload: `kind` must be one of {}",
                GateAcceptKind::VOCABULARY.join(", ")
            ))
        })?;
    let kind = GateAcceptKind::parse(raw_kind).ok_or_else(|| {
        refusal(format!(
            "the payload: unknown `kind` `{raw_kind}` — expected one of {}",
            GateAcceptKind::VOCABULARY.join(", ")
        ))
    })?;
    let why = match object.get("why").and_then(JsonValue::as_str).map(str::trim) {
        Some(why) if !why.is_empty() => why.to_string(),
        _ => return Err(refusal("the payload: `why` must be a non-empty string")),
    };
    let backlog = match object.get("backlog") {
        None | Some(JsonValue::Null) => String::new(),
        Some(value) => value
            .as_str()
            .map(|b| b.trim().to_string())
            .ok_or_else(|| refusal("the payload: `backlog` must be a string"))?,
    };
    match (kind, backlog.is_empty()) {
        (GateAcceptKind::ExtraRound, false) => {
            return Err(refusal(
                "the payload: `backlog` must be empty for an `extra-round`",
            ));
        }
        (GateAcceptKind::Accept | GateAcceptKind::Base, true) => {
            return Err(refusal(format!(
                "the payload: `backlog` must name the follow-up backlog item for `{}`",
                kind.as_str()
            )));
        }
        _ => {}
    }

    let raw_commands = object
        .get("commands")
        .and_then(JsonValue::as_array)
        .ok_or_else(|| refusal("the payload: `commands` must be an array of objects"))?;
    let mut commands: Vec<AcceptedCommand> = Vec::with_capacity(raw_commands.len());
    for (index, entry) in raw_commands.iter().enumerate() {
        let at = format!("commands[{index}]");
        let entry = entry
            .as_object()
            .ok_or_else(|| refusal(format!("{at} must be an object")))?;
        check_keys(entry, ACCEPT_COMMAND_KEYS, &at)?;
        let command = entry
            .get("command")
            .and_then(JsonValue::as_str)
            .filter(|c| !c.trim().is_empty())
            .ok_or_else(|| refusal(format!("{at}: `command` must be a non-empty string")))?
            .to_string();
        if commands.iter().any(|c| c.command == command) {
            return Err(refusal(format!(
                "{at}: command `{command}` is named twice; name each command once"
            )));
        }
        let failed_ids = match entry.get("failed_ids") {
            None | Some(JsonValue::Null) => Vec::new(),
            Some(JsonValue::Array(ids)) => ids
                .iter()
                .map(|id| id.as_str().map(str::to_string))
                .collect::<Option<Vec<_>>>()
                .ok_or_else(|| refusal(format!("{at}: `failed_ids` must hold only strings")))?,
            Some(_) => {
                return Err(refusal(format!(
                    "{at}: `failed_ids` must be an array of strings"
                )));
            }
        };
        commands.push(AcceptedCommand {
            command,
            failed_ids,
        });
    }
    if commands.is_empty() {
        return Err(refusal(
            "the payload: `commands` must name at least one failing or held command",
        ));
    }
    Ok(AcceptPayload {
        kind,
        why,
        backlog,
        commands,
    })
}

/// Each entry against the round's latest run: a `fail` command with ids that
/// run recorded, a base failure for `base`, and for `accept` every failing
/// command and every row left unrun named, an unrun row with no failed ids.
/// An `accept` may also name a command of `held`, the
/// milestone's held commands, whether the run holds its `held` row or no row
/// for it. A run holding a `timeout` is refused whatever the kind. An
/// entry names a command as the run holds it or as a full command it stands
/// for; the full commands of each entry are returned, in payload order: the
/// one it names, or every one the run's text stands for. An `accept` of a
/// narrow run is taken only when `covers`, the closing-run rule's coverage of
/// the full run before it, holds, and the run failed or the accept names only
/// held commands. A held-only accept of a narrow run still leaves the closing
/// full run owed when the closing-run rule does not let the run stand, which
/// [`verdict::run_standing`] reads.
fn check_accept(
    run: &GateRound,
    seq: u32,
    payload: &AcceptPayload,
    stands_for: &BTreeMap<String, Vec<String>>,
    held: &[String],
    covers: bool,
) -> Result<Vec<Vec<String>>> {
    let names = |entry: &str, recorded: &GateCommand| {
        entry == recorded.command
            || list::full_commands(stands_for, &recorded.command).contains(&entry)
    };
    let accepts_held = payload.kind == GateAcceptKind::Accept;
    let is_held = |entry: &str| {
        accepts_held
            && held.iter().any(|command| command == entry)
            && run
                .commands
                .iter()
                .filter(|recorded| names(entry, recorded))
                .all(|recorded| recorded.outcome == CommandOutcome::NotRun)
    };
    let mut fulls: Vec<Vec<String>> = Vec::with_capacity(payload.commands.len());
    let milestone = &run.milestone;
    let round = run.round;
    let name = format!("run {seq} of milestone {milestone} round {round}");
    let failing = run
        .commands
        .iter()
        .any(|c| c.outcome == CommandOutcome::Fail);
    let held_only = payload.commands.iter().all(|entry| is_held(&entry.command));
    if payload.kind == GateAcceptKind::Accept
        && run.scope == GateScope::Narrow
        && !(covers && (failing || held_only))
    {
        return Err(refusal(format!(
            "{name} is a narrow run, and its failures can be accepted only when it narrows every \
             failure of the full run before it, with no command or row added since: run the \
             full list from `plan emit gate-list --after-round {}`, record it in round {round}, \
             then accept that run",
            round.saturating_sub(1)
        )));
    }
    if let Some(timed_out) = run
        .commands
        .iter()
        .find(|c| c.outcome == CommandOutcome::Timeout)
    {
        return Err(refusal(format!(
            "{name} holds `{}` as `timeout`: rerun it with a larger budget and record that \
             before an acceptance",
            timed_out.command
        )));
    }
    for (index, entry) in payload.commands.iter().enumerate() {
        let at = format!("commands[{index}]");
        if is_held(&entry.command) {
            if fulls.iter().flatten().any(|f| *f == entry.command) {
                return Err(refusal(format!(
                    "{at}: `{}` is named again; name each command once",
                    entry.command
                )));
            }
            if let Some(stray) = entry.failed_ids.first() {
                return Err(refusal(format!(
                    "{at}: failed id `{stray}` names a test of `{}`, a held command that did \
                     not run in {name}",
                    entry.command
                )));
            }
            fulls.push(vec![entry.command.clone()]);
            continue;
        }
        let recorded = run
            .commands
            .iter()
            .find(|c| names(&entry.command, c))
            .ok_or_else(|| {
                refusal(format!(
                    "{at}: `{}` is not a command of {name}",
                    entry.command
                ))
            })?;
        let all = list::full_commands(stands_for, &recorded.command);
        let named: Vec<String> = if all.contains(&entry.command.as_str()) {
            vec![entry.command.clone()]
        } else {
            all.iter().map(|full| full.to_string()).collect()
        };
        if let Some(again) = named
            .iter()
            .find(|full| fulls.iter().flatten().any(|f| f == *full))
        {
            return Err(refusal(format!(
                "{at}: `{}` names `{again}` again; name each command once",
                entry.command
            )));
        }
        fulls.push(named);
        if payload.kind == GateAcceptKind::Accept && verdict::unrun(recorded) {
            if let Some(stray) = entry.failed_ids.first() {
                return Err(refusal(format!(
                    "{at}: failed id `{stray}` names a test of `{}`, which did not run in \
                     {name}",
                    entry.command
                )));
            }
            continue;
        }
        if recorded.outcome != CommandOutcome::Fail {
            return Err(refusal(format!(
                "{at}: `{}` is `{}` in {name}, not `fail`",
                entry.command,
                recorded.outcome.as_str()
            )));
        }
        let (allowed, what) = if payload.kind == GateAcceptKind::Base {
            if !recorded.base_checked
                || (!recorded.base_whole_failed && recorded.base_failed_ids.is_empty())
            {
                return Err(refusal(format!(
                    "{at}: `{}` is not a base or partial base failure of {name}",
                    entry.command
                )));
            }
            if entry.failed_ids.is_empty() && !recorded.base_whole_failed {
                return Err(refusal(format!(
                    "{at}: `failed_ids` must name the base failures `{}` waives; a command \
                     alone is named only when it failed whole at base",
                    entry.command
                )));
            }
            (&recorded.base_failed_ids, "base_failed_ids")
        } else {
            (&recorded.failed_ids, "failed_ids")
        };
        if let Some(stray) = entry.failed_ids.iter().find(|id| !allowed.contains(id)) {
            return Err(refusal(format!(
                "{at}: failed id `{stray}` is not one of `{}`'s {what} in {name}",
                entry.command
            )));
        }
    }
    if payload.kind == GateAcceptKind::Accept
        && let Some(missing) = run.commands.iter().find(|c| {
            (c.outcome == CommandOutcome::Fail || verdict::unrun(c))
                && !payload.commands.iter().any(|e| names(&e.command, c))
        })
    {
        if missing.outcome == CommandOutcome::Fail {
            return Err(refusal(format!(
                "commands: an `accept` names every failing command of {name}, and `{}` is \
                 missing",
                missing.command
            )));
        }
        let tier = if missing.tier.is_empty() {
            String::new()
        } else {
            format!(" of tier `{}`", missing.tier)
        };
        return Err(refusal(format!(
            "commands: an `accept` names every command {name} left unrun, and `{}`{tier} is \
             missing: name it to commit it unrun, or run it and record that with `--rerun`",
            missing.command
        )));
    }
    Ok(fulls)
}

fn check_keys(object: &Row, allowed: &[&str], at: &str) -> Result<()> {
    match object.keys().find(|key| !allowed.contains(&key.as_str())) {
        Some(key) => Err(refusal(format!(
            "{at}: unknown key `{key}` — expected one of {}",
            allowed.join(", ")
        ))),
        None => Ok(()),
    }
}

/// Every path a row of the milestone names in its `files`, normalised.
fn milestone_files(tasks: &Store, milestone: &str) -> BTreeSet<String> {
    tasks
        .items
        .iter()
        .filter(|row| row.milestone == milestone)
        .flat_map(|row| row.files.iter().map(|file| normal_path(file)))
        .filter(|file| !file.is_empty())
        .collect()
}

fn tree(root: &Path, files: &BTreeSet<String>) -> Vec<TreeEntry> {
    files
        .iter()
        .map(|path| {
            let (raw, stripped) = whitespace_digest(&root.join(path));
            TreeEntry {
                path: path.clone(),
                raw,
                stripped,
            }
        })
        .collect()
}

/// The SHA-256 of a file's bytes, then of those bytes with every ASCII
/// whitespace byte removed; both are `DELETED` when the path cannot be read
/// as a file. Reads the disk only, never git.
pub(super) fn whitespace_digest(path: &Path) -> (String, String) {
    match fs::read(path) {
        Ok(bytes) => {
            let stripped: Vec<u8> = bytes
                .iter()
                .copied()
                .filter(|byte| !byte.is_ascii_whitespace())
                .collect();
            (
                hex_lower(&Sha256::digest(&bytes)),
                hex_lower(&Sha256::digest(&stripped)),
            )
        }
        Err(_) => (DELETED.to_string(), DELETED.to_string()),
    }
}

/// The verification agent's text from a file, or from stdin for `-`.
fn read_blocks_source(src: &str) -> Result<String> {
    if src == "-" {
        read_text_arg("-")
    } else {
        fs::read_to_string(src).with_context(|| format!("reading `--blocks` file `{src}`"))
    }
}

/// Every row checked before anything is written, so a refused row persists nothing.
fn parse_rows(rows: &[(usize, Row)]) -> Result<Vec<Staged>> {
    let mut staged: Vec<Staged> = Vec::with_capacity(rows.len());
    for (line, row) in rows {
        let parsed = parse_row(*line, row)?;
        if staged
            .iter()
            .any(|s| s.command.command == parsed.command.command)
        {
            return Err(row_err(
                *line,
                format!(
                    "command `{}` is named twice in the batch",
                    parsed.command.command
                ),
            ));
        }
        staged.push(parsed);
    }
    Ok(staged)
}

fn parse_row(line: usize, row: &Row) -> Result<Staged> {
    if row.contains_key(SKIP_KEY) {
        return Err(row_err(line, "a `skip` row is accepted only with `--base`"));
    }
    if let Some(key) = row.keys().find(|key| !ROW_KEYS.contains(&key.as_str())) {
        return Err(row_err(
            line,
            format!(
                "unknown key `{key}` — expected one of {}",
                ROW_KEYS.join(", ")
            ),
        ));
    }
    let command = row_string(line, "command", row.get("command"))?
        .filter(|c| !c.trim().is_empty())
        .ok_or_else(|| row_err(line, "a row needs a non-empty `command`"))?;
    let raw = row_string(line, "outcome", row.get("outcome"))?
        .ok_or_else(|| row_err(line, "a row needs `outcome`"))?;
    let outcome = CommandOutcome::parse(&raw)
        .filter(|outcome| *outcome != CommandOutcome::NotRun)
        .ok_or_else(|| {
            row_err(
                line,
                format!(
                    "unknown outcome `{raw}` — expected one of pass, flaky, fail, timeout; \
                     `not_run` is written only for a proof"
                ),
            )
        })?;
    let exit = match row.get("exit") {
        None | Some(JsonValue::Null) => None,
        Some(value) => Some(
            value
                .as_i64()
                .ok_or_else(|| row_err(line, "`exit` must be an integer"))?,
        ),
    };
    let duration_s = match row.get("duration_s") {
        None => 0,
        Some(value) => duration(value)
            .ok_or_else(|| row_err(line, "`duration_s` must be a non-negative number"))?,
    };
    let source = row_string(line, "log", row.get("log"))?.unwrap_or_default();
    Ok(Staged {
        command: GateCommand {
            command,
            outcome,
            exit,
            duration_s,
            summary: row_string(line, "summary", row.get("summary"))?.unwrap_or_default(),
            failed_ids: row_strings(line, "failed_ids", row.get("failed_ids"))?.unwrap_or_default(),
            log: String::new(),
            base_checked: false,
            base_failed_ids: Vec::new(),
            base_whole_failed: false,
            source: String::new(),
            tier: String::new(),
            base: String::new(),
            held: String::new(),
            unjudged: false,
        },
        source,
    })
}

/// Whole seconds; a fractional count rounds to the nearest.
fn duration(value: &JsonValue) -> Option<u64> {
    if let Some(n) = value.as_u64() {
        return Some(n);
    }
    let f = value.as_f64()?;
    if !f.is_finite() || f < 0.0 {
        return None;
    }
    // A finite, non-negative f64 rounded; the cast saturates past u64::MAX.
    #[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
    Some(f.round() as u64)
}

/// Writes the tail of `source` to `gates/name` and reports whether it did.
/// A source outside the two gate log roots `read_gate_log` accepts, or one that
/// cannot be read, is skipped: the kept tail is committed with the flow's
/// stores, so the verb copies only what a gate run could have written.
/// Only a failure to write the kept file is an error.
fn keep_tail(
    source: &Path,
    root: &Path,
    gates: &Path,
    name: &str,
    runner: Option<&str>,
) -> Result<bool> {
    let Some(bytes) = read_gate_log(source, root) else {
        return Ok(false);
    };
    fs::create_dir_all(gates).with_context(|| format!("creating {}", gates.display()))?;
    let kept: PathBuf = gates.join(name);
    let failures = without_passes(&bytes, runner);
    fs::write(&kept, tail(&failures)).with_context(|| format!("writing {}", kept.display()))?;
    Ok(true)
}

/// The bytes of `source` when it resolves to a file under the OS temp
/// directory or under `root`'s `.implement-runs/`, the two places a gate
/// run writes its logs; any other path, a tracked file included, is refused.
fn read_gate_log(source: &Path, root: &Path) -> Option<Vec<u8>> {
    let resolved = source.canonicalize().ok()?;
    let under = |dir: PathBuf| {
        dir.canonicalize()
            .is_ok_and(|dir| resolved.starts_with(dir))
    };
    let allowed = under(std::env::temp_dir()) || under(root.join(crate::flow::tracking::RUNS_DIR));
    if !allowed || !resolved.is_file() {
        return None;
    }
    fs::read(&resolved).ok()
}

/// The last `TAIL_LINES` lines, then the last `TAIL_BYTES` of those, starting
/// on a UTF-8 character boundary.
fn tail(bytes: &[u8]) -> &[u8] {
    let body = bytes.strip_suffix(b"\n").unwrap_or(bytes);
    let mut start = 0;
    let mut seen = 0;
    for (index, byte) in body.iter().enumerate().rev() {
        if *byte == b'\n' {
            seen += 1;
            if seen == TAIL_LINES {
                start = index + 1;
                break;
            }
        }
    }
    if bytes.len() - start > TAIL_BYTES {
        start = bytes.len() - TAIL_BYTES;
        while start < bytes.len() && (bytes[start] & 0b1100_0000) == 0b1000_0000 {
            start += 1;
        }
    }
    &bytes[start..]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::gate::runner::{Field, Matcher};

    fn owned(list: &[&str]) -> Vec<String> {
        list.iter().map(|id| (*id).to_string()).collect()
    }

    /// A .NET gate's ids: display names that would match the pattern, and
    /// the qualified names its run left.
    fn dotnet_ids(qualified: Option<QualifiedIds>) -> GateIds {
        GateIds {
            passed: owned(&["Ns.Calc.Adds(a: 2)"]),
            failed: owned(&["Ns.Parser.Rejects"]),
            facts: LogFacts::default(),
            qualified: Some(qualified),
        }
    }

    fn names(passed: &[&str], failed: &[&str]) -> QualifiedIds {
        QualifiedIds {
            passed: owned(passed),
            failed: owned(failed),
            unnamed_failure: false,
            assemblies: owned(&["app.tests"]),
        }
    }

    fn fqn(regex: &str) -> Pattern {
        Pattern::Leaf(Field::Qualified, Matcher::regex(regex).unwrap())
    }

    #[test]
    fn dotnet_fqn_proof_is_judged_on_qualified_names_alone() {
        let calc = fqn("(?i)^Ns\\.Calc\\.");
        let judged = |ids: &GateIds, project: Option<&[String]>| {
            let (outcome, summary, failed) = judge(ids, &calc, "calc", "dotnet test", project);
            (outcome, summary, failed)
        };
        let passing = dotnet_ids(Some(names(
            &["Ns.Calc.Adds", "Ns.Calc.Subtracts"],
            &["Ns.Parser.Rejects"],
        )));
        assert_eq!(judged(&passing, None).0, CommandOutcome::Pass);
        let failing = dotnet_ids(Some(names(&["Ns.Calc.Adds"], &["Ns.Calc.Subtracts"])));
        let (outcome, _, failed) = judged(&failing, None);
        assert_eq!(outcome, CommandOutcome::Fail);
        assert_eq!(
            failed,
            ["Ns.Calc.Subtracts"],
            "a failed name is matched first"
        );

        let unnamed = dotnet_ids(Some(QualifiedIds {
            unnamed_failure: true,
            ..names(&["Ns.Calc.Adds"], &[])
        }));
        let (outcome, summary, _) = judged(&unnamed, None);
        assert_eq!(
            outcome,
            CommandOutcome::NotRun,
            "never a pass and never a blame"
        );
        assert!(summary.contains("no fully qualified name"), "{summary}");
        let (outcome, _, _) = judged(&dotnet_ids(None), None);
        assert_eq!(outcome, CommandOutcome::NotRun, "no names were left");

        let display = GateIds {
            qualified: None,
            ..dotnet_ids(None)
        };
        assert_eq!(
            judged(&display, None).0,
            CommandOutcome::Fail,
            "a display name never matches a qualified-name pattern"
        );
    }

    #[test]
    fn dotnet_fqn_proof_of_a_project_under_a_solution_needs_its_assembly_reported() {
        let calc = fqn("(?i)^Ns\\.Calc\\.");
        let ids = dotnet_ids(Some(names(&["Ns.Calc.Adds"], &[])));
        let ran = owned(&["other", "app.tests"]);
        assert_eq!(
            judge(&ids, &calc, "calc", "dotnet test App.sln", Some(&ran)).0,
            CommandOutcome::Pass
        );
        let missing = owned(&["other.tests"]);
        let (outcome, summary, _) =
            judge(&ids, &calc, "calc", "dotnet test App.sln", Some(&missing));
        assert_eq!(outcome, CommandOutcome::NotRun);
        assert!(summary.contains("no assembly"), "{summary}");
    }

    fn command(outcome: CommandOutcome) -> GateCommand {
        GateCommand {
            command: "c".to_string(),
            outcome,
            exit: None,
            duration_s: 0,
            summary: String::new(),
            failed_ids: Vec::new(),
            log: String::new(),
            base_checked: false,
            base_failed_ids: Vec::new(),
            base_whole_failed: false,
            source: String::new(),
            tier: String::new(),
            base: String::new(),
            held: String::new(),
            unjudged: false,
        }
    }

    fn narrow_run(outcome: CommandOutcome) -> GateRound {
        GateRound {
            milestone: "A".to_string(),
            round: 1,
            seq: 1,
            at: "2026-11-06T13:00:00Z".parse().unwrap(),
            scope: GateScope::Narrow,
            outcome: if outcome == CommandOutcome::Pass {
                GateOutcome::Pass
            } else {
                GateOutcome::Fail
            },
            commands: vec![command(outcome)],
            tree: Vec::new(),
            pre_gate: false,
        }
    }

    fn accept_of(kind: GateAcceptKind) -> AcceptPayload {
        AcceptPayload {
            kind,
            why: "it flakes".to_string(),
            backlog: "B-1".to_string(),
            commands: vec![AcceptedCommand {
                command: "c".to_string(),
                failed_ids: Vec::new(),
            }],
        }
    }

    #[test]
    fn accept_narrow_run_that_covers_its_full_run_is_taken() {
        let run = narrow_run(CommandOutcome::Fail);
        let fulls = check_accept(
            &run,
            1,
            &accept_of(GateAcceptKind::Accept),
            &BTreeMap::new(),
            &[],
            true,
        )
        .expect("a covering narrow run's failures are accepted");
        assert_eq!(fulls, [owned(&["c"])]);
    }

    #[test]
    fn accept_names_a_held_row_or_a_held_command_with_no_row() {
        let mut run = narrow_run(CommandOutcome::Pass);
        run.scope = GateScope::Full;
        run.round = 0;
        let mut smoke = command(CommandOutcome::NotRun);
        smoke.command = "smoke".to_string();
        smoke.held = HELD_JUDGEMENT.to_string();
        run.commands.push(smoke);
        let held = owned(&["smoke", "install"]);
        let mut payload = accept_of(GateAcceptKind::Accept);
        payload.commands = ["smoke", "install"]
            .iter()
            .map(|command| AcceptedCommand {
                command: command.to_string(),
                failed_ids: Vec::new(),
            })
            .collect();
        let fulls = check_accept(&run, 1, &payload, &BTreeMap::new(), &held, false)
            .expect("held commands are accepted");
        assert_eq!(fulls, [owned(&["smoke"]), owned(&["install"])]);

        let err = check_accept(&run, 1, &payload, &BTreeMap::new(), &[], false).unwrap_err();
        assert!(format!("{err:#}").contains("not `fail`"), "{err:#}");

        payload.kind = GateAcceptKind::Base;
        let err = check_accept(&run, 1, &payload, &BTreeMap::new(), &held, false).unwrap_err();
        assert!(format!("{err:#}").contains("not `fail`"), "{err:#}");
    }

    #[test]
    fn accept_narrow_run_that_does_not_cover_is_refused() {
        let run = narrow_run(CommandOutcome::Fail);
        let err = check_accept(
            &run,
            1,
            &accept_of(GateAcceptKind::Accept),
            &BTreeMap::new(),
            &[],
            false,
        )
        .unwrap_err();
        assert!(format!("{err:#}").contains("--after-round 0"), "{err:#}");
    }

    #[test]
    fn accept_narrow_run_that_passed_is_refused_whatever_it_covers() {
        let run = narrow_run(CommandOutcome::Pass);
        let err = check_accept(
            &run,
            1,
            &accept_of(GateAcceptKind::Accept),
            &BTreeMap::new(),
            &[],
            true,
        )
        .unwrap_err();
        assert!(format!("{err:#}").contains("narrow run"), "{err:#}");
    }

    fn accept_naming(commands: &[(&str, &[&str])]) -> AcceptPayload {
        AcceptPayload {
            commands: commands
                .iter()
                .map(|(command, ids)| AcceptedCommand {
                    command: command.to_string(),
                    failed_ids: owned(ids),
                })
                .collect(),
            ..accept_of(GateAcceptKind::Accept)
        }
    }

    #[test]
    fn accept_of_held_commands_on_a_passing_narrow_run() {
        let mut run = narrow_run(CommandOutcome::Pass);
        let mut smoke = command(CommandOutcome::NotRun);
        smoke.command = "smoke".to_string();
        smoke.held = HELD_JUDGEMENT.to_string();
        run.commands.push(smoke);
        let held = owned(&["smoke"]);
        let only_held = accept_naming(&[("smoke", &[])]);
        let fulls = check_accept(&run, 1, &only_held, &BTreeMap::new(), &held, true)
            .expect("a covering narrow run's held commands are accepted");
        assert_eq!(fulls, [owned(&["smoke"])]);

        let err = check_accept(&run, 1, &only_held, &BTreeMap::new(), &held, false).unwrap_err();
        assert!(format!("{err:#}").contains("narrow run"), "{err:#}");

        let twice = accept_naming(&[("smoke", &[]), ("smoke", &[])]);
        let err = check_accept(&run, 1, &twice, &BTreeMap::new(), &held, true).unwrap_err();
        assert!(format!("{err:#}").contains("is named again"), "{err:#}");

        let with_ids = accept_naming(&[("smoke", &["x"])]);
        let err = check_accept(&run, 1, &with_ids, &BTreeMap::new(), &held, true).unwrap_err();
        assert!(
            format!("{err:#}").contains("a held command that did not run"),
            "{err:#}"
        );
    }

    #[test]
    fn accept_names_each_row_a_failed_tier_left_unrun() {
        let mut run = narrow_run(CommandOutcome::Fail);
        run.scope = GateScope::Full;
        run.round = 0;
        run.commands[0].tier = "cheap".to_string();
        let mut suite = command(CommandOutcome::NotRun);
        suite.command = "suite".to_string();
        suite.tier = "suite".to_string();
        run.commands.push(suite);

        let failing_only = accept_naming(&[("c", &[])]);
        let err = check_accept(&run, 1, &failing_only, &BTreeMap::new(), &[], false).unwrap_err();
        let err = format!("{err:#}");
        assert!(
            err.contains("left unrun") && err.contains("`suite` of tier `suite`"),
            "{err}"
        );

        let both = accept_naming(&[("c", &[]), ("suite", &[])]);
        let fulls = check_accept(&run, 1, &both, &BTreeMap::new(), &[], false)
            .expect("an accept naming the unrun row is taken");
        assert_eq!(fulls, [owned(&["c"]), owned(&["suite"])]);

        let with_ids = accept_naming(&[("c", &[]), ("suite", &["x"])]);
        let err = check_accept(&run, 1, &with_ids, &BTreeMap::new(), &[], false).unwrap_err();
        assert!(format!("{err:#}").contains("did not run"), "{err:#}");
    }

    fn owed() -> Vec<String> {
        vec!["cargo a".to_string(), "cargo b".to_string()]
    }

    #[test]
    fn incomplete_round_missing_a_command_is_refused_naming_it() {
        let err = check_complete(&owed(), &["cargo a"])
            .unwrap_err()
            .to_string();
        assert!(err.contains("`cargo b`"), "{err}");
        assert!(!err.contains("`cargo a`"), "{err}");
    }

    #[test]
    fn incomplete_round_complete_records() {
        assert!(check_complete(&owed(), &["cargo b", "cargo a", "extra"]).is_ok());
    }

    #[test]
    fn incomplete_round_rerun_is_not_checked() {
        assert!(check_complete(&[], &["cargo a"]).is_ok());
    }

    #[test]
    fn the_tail_keeps_the_last_lines_then_the_last_bytes() {
        let text: String = (1..=300).map(|n| format!("line {n}\n")).collect();
        let kept = String::from_utf8(tail(text.as_bytes()).to_vec()).unwrap();
        assert!(kept.starts_with("line 101\n") && kept.ends_with("line 300\n"));

        let long = format!("{}\nend\n", "é".repeat(TAIL_BYTES));
        let kept = tail(long.as_bytes());
        assert!(kept.len() <= TAIL_BYTES);
        assert!(std::str::from_utf8(kept).unwrap().ends_with("\nend\n"));
    }

    #[test]
    fn the_kept_log_drops_pass_lines_so_an_early_failure_survives() {
        let mut log = String::from("    Starting 3002 tests across 1 binary\n");
        log.push_str("        FAIL [   0.120s] it plan_check::a_failing_case\r\n");
        log.push_str("--- STDERR:              it plan_check::a_failing_case ---\n");
        log.push_str("thread 'a_failing_case' panicked at tests/plan_check.rs:9:5\n");
        log.push_str("test plan_check::libtest_case ... FAILED\n");
        for n in 0..3000 {
            log.push_str(&format!("        PASS [   0.010s] it case_{n}\n"));
            log.push_str(&format!("test case_{n} ... ok\r\n"));
        }
        log.push_str("     Summary [  12.000s] 3002 tests run: 3000 passed, 2 failed\n");

        let kept = String::from_utf8(tail(&without_passes(log.as_bytes(), None)).to_vec()).unwrap();
        assert!(!kept.contains("PASS ["), "{kept}");
        assert!(!kept.contains(" ... ok"), "{kept}");
        for line in [
            "FAIL [   0.120s] it plan_check::a_failing_case\r\n",
            "--- STDERR:",
            "panicked at tests/plan_check.rs:9:5",
            "test plan_check::libtest_case ... FAILED",
            "3000 passed, 2 failed\n",
        ] {
            assert!(kept.contains(line), "{line}: {kept}");
        }
    }

    #[test]
    fn wrapper_runners_prove_each_check_from_its_own_runners_ids() {
        let project = tempfile::tempdir().unwrap();
        fs::create_dir_all(project.path().join(".claude")).unwrap();
        fs::write(
            project.path().join(crate::gates_config::CONFIG),
            "[[gate]]\nmatch = '^bun run gates$'\nrunners = [\n  \
             { runner = \"vitest\", report = \"r/vitest.json\", match = '.' },\n  \
             { runner = \"pytest\", report = \"r/py.xml\", match = '^pytest ', format = \"junit\" },\n]\n",
        )
        .unwrap();
        let config = crate::gates_config::load(project.path()).unwrap();
        let gate = "bun run gates";

        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join(run_dir::LIST),
            "[[command]]\nid = \"c1\"\ncommand = \"bun run gates\"\nrunners = [\n  \
             { runner = \"vitest\", report = \"r/vitest.json\", format = \"vitest-json\" },\n  \
             { runner = \"pytest\", report = \"r/py.xml\", format = \"junit\" },\n]\n",
        )
        .unwrap();
        // The union names a pytest id the vitest runner's files do not.
        fs::write(dir.path().join("c1.log"), "").unwrap();
        fs::write(
            dir.path().join("c1.log.passed"),
            "src/cart.test.ts\ntests/test_a.py::test_ok\n",
        )
        .unwrap();
        fs::write(dir.path().join("c1.log.ids"), "").unwrap();
        fs::write(
            dir.path().join("c1.vitest.log.passed"),
            "src/cart.test.ts\n",
        )
        .unwrap();
        fs::write(dir.path().join("c1.vitest.log.ids"), "").unwrap();
        let run = RunDir {
            dir: dir.path().to_path_buf(),
            entries: run_dir::read_list(dir.path()).unwrap().entries,
        };
        let root = project.path();

        let (pattern, inner) = runner::narrows_through("npx vitest run src/cart", gate, &config)
            .expect("a vitest check narrows through the wrapper");
        assert_eq!(inner.as_deref(), Some("vitest"));
        let ids = run.runner_ids(gate, "vitest", root).expect("vitest ids");
        assert_eq!(
            judge(&ids, &pattern, "src/cart", gate, None).0,
            CommandOutcome::Pass
        );

        let (_, inner) = runner::narrows_through("pytest tests/test_a.py", gate, &config)
            .expect("a pytest check narrows through the wrapper");
        assert_eq!(inner.as_deref(), Some("pytest"));
        assert!(
            run.runner_ids(gate, "pytest", root).is_none(),
            "a runner whose report was not written proves nothing, union or not"
        );
        assert!(run.runner_ids(gate, "jest", root).is_none());
    }

    #[test]
    fn a_dotnet_runner_inside_a_wrapper_proves_its_checks() {
        let fixtures =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/gate_runner/dotnet");
        let fixture = |name: &str| fixtures.join(name).to_string_lossy().replace('\\', "/");
        let project = tempfile::tempdir().unwrap();
        let root = project.path();
        fs::create_dir_all(root.join(".claude")).unwrap();
        fs::write(
            root.join(crate::gates_config::CONFIG),
            "[[gate]]\nmatch = '^bun run gates$'\nrunners = [\n  \
             { runner = \"mtp\", report = \"out/*.trx\", match = 'dotnet test' },\n]\n",
        )
        .unwrap();
        // The solution the wrapper's whole .NET run starts beside.
        fs::write(root.join("App.sln"), "").unwrap();
        let config = crate::gates_config::load(root).unwrap();
        let gate = "bun run gates";

        // The wrapper runs the MTP project among its other runners, writing
        // its TRX report and module lines into the wrapper's one log.
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join(run_dir::LIST),
            "[[command]]\nid = \"c1\"\ncommand = \"bun run gates\"\nrunners = [\n  \
             { runner = \"mtp\", report = \"out/*.trx\", format = \"trx\" },\n]\n",
        )
        .unwrap();
        fs::write(
            dir.path().join("c1.sh"),
            format!(
                "echo 'vitest: 3 passed'\nmkdir -p out\ncat '{}' > out/app.trx\ncat '{}'\n",
                fixture("mtp.trx"),
                fixture("mtp.log"),
            ),
        )
        .unwrap();
        let opts = crate::gate::RunListOpts {
            cwd: Some(root.to_path_buf()),
            ..crate::gate::RunListOpts::default()
        };
        crate::gate::run_list(dir.path(), &opts).unwrap();

        let runner_log = run_dir::runner_log_path(dir.path(), "c1", "mtp");
        let names = |kind| {
            fs::read_to_string(runner::qualified_path(&run_dir::id_path(&runner_log, kind)))
                .unwrap_or_default()
        };
        assert_eq!(
            names(IdFile::Passed),
            "Ns.Calc.Adds\nNs.Calc.Subtracts\nNs.Parser.Accepts\n"
        );
        assert_eq!(names(IdFile::Failed), "Ns.Calc.Adds\nNs.Net.Fetches\n");
        assert_eq!(
            fs::read_to_string(runner::assemblies_path(&runner_log)).unwrap(),
            "app.tests\n"
        );

        let run = RunDir {
            dir: dir.path().to_path_buf(),
            entries: run_dir::read_list(dir.path()).unwrap().entries,
        };
        let ids = run.runner_ids(gate, "mtp", root).expect("mtp ids");
        let in_project = |project: &str, method: &str| {
            format!(
                "cd {} && DOTNET_TEST_RUNNER=Microsoft.Testing.Platform \
                 dotnet test tests/{project} --filter-method {method}",
                root.to_string_lossy().replace('\\', "/")
            )
        };
        let judged_in = |project_dir: &str, method: &str| {
            let check = in_project(project_dir, method);
            let (pattern, inner) = runner::narrows_through(&check, gate, &config)
                .expect("a project check narrows through the wrapper");
            assert_eq!(inner.as_deref(), Some("mtp"));
            // The wrapper's whole .NET run covers the solution, so the check
            // is judged only against its own project's assemblies.
            let project = runner::project_assemblies(&check, gate, &config, Some(root));
            assert_eq!(project, Some(vec![project_dir.to_lowercase()]));
            judge(&ids, &pattern, method, gate, project.as_deref())
        };
        let judged = |method: &str| judged_in("App.Tests", method);
        assert_eq!(judged("Ns.Calc.Subtracts").0, CommandOutcome::Pass);
        let (outcome, _, failed) = judged("Ns.Calc.Adds");
        assert_eq!(outcome, CommandOutcome::Fail);
        assert_eq!(failed, ["Ns.Calc.Adds"]);
        // A method of another project the wrapper's run never ran is not
        // proved by the app project's results.
        let (outcome, summary, _) = judged_in("Other.Tests", "Ns.Calc.Subtracts");
        assert_eq!(outcome, CommandOutcome::NotRun, "{summary}");
        assert!(summary.contains("ran no assembly of the check's project"));
    }

    fn failed_with(ids: &[&str], summary: &str) -> GateCommand {
        GateCommand {
            failed_ids: owned(ids),
            summary: summary.to_string(),
            ..command(CommandOutcome::Fail)
        }
    }

    #[test]
    fn base_no_ids_where_the_run_had_ids_leaves_the_command_unchecked() {
        let mut ran = failed_with(&["a::b"], "");
        let base = BaseRow::Ran(Box::new(failed_with(&[], "error: project not found")));

        let kept = apply_base(&mut ran, &base, true);

        assert_eq!(kept.as_deref(), Some("error: project not found"));
        assert!(!ran.base_checked);
        assert!(ran.base_failed_ids.is_empty());
        assert!(!ran.base_whole_failed);
        assert!(!verdict::is_base_failure(&ran));
    }

    #[test]
    fn base_no_ids_where_the_run_had_none_is_a_whole_failure() {
        let mut ran = failed_with(&[], "");
        let base = BaseRow::Ran(Box::new(failed_with(&[], "error: could not compile")));

        assert_eq!(apply_base(&mut ran, &base, true), None);
        assert!(ran.base_checked);
        assert!(ran.base_whole_failed);
        assert!(verdict::is_base_failure(&ran));
    }

    /// The base mark `mark` gives the failing command `text` with no log.
    fn marked(root: &Path, text: &str) -> String {
        let run = RunDir {
            dir: root.to_path_buf(),
            entries: Vec::new(),
        };
        let mut staged = Staged {
            command: GateCommand {
                command: text.to_string(),
                ..command(CommandOutcome::Fail)
            },
            source: String::new(),
        };
        run.mark(&mut staged, &GatesConfig::default(), root);
        staged.command.base
    }

    #[test]
    fn base_new_target_paths_decide_the_base_skip() {
        use crate::test_support::{git, git_available};
        if !git_available() {
            return;
        }
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        git(root, &["init", "-q"]);
        fs::create_dir_all(root.join("old")).unwrap();
        fs::write(root.join("old/Cargo.toml"), "[package]\n").unwrap();
        git(root, &["add", "-A"]);
        git(
            root,
            &[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.invalid",
                "-c",
                "commit.gpgsign=false",
                "commit",
                "-q",
                "-m",
                "fixture",
            ],
        );
        fs::create_dir_all(root.join("new")).unwrap();
        fs::write(root.join("new/Cargo.toml"), "[package]\n").unwrap();

        assert_eq!(
            marked(root, "cargo nextest run --manifest-path new/Cargo.toml"),
            BASE_SKIP
        );
        assert_eq!(
            marked(
                root,
                "cd new && cargo nextest run --manifest-path ../old/Cargo.toml"
            ),
            "",
            "one target is at HEAD"
        );
        assert_eq!(marked(root, "cargo nextest run"), "", "no target path");
        assert_eq!(
            marked(root, "cargo nextest run --manifest-path gone/Cargo.toml"),
            "",
            "a target absent from the tree is not new"
        );
    }

    const PROOF_SUITE: &str = "cargo nextest run --manifest-path x/Cargo.toml";
    const PROOF_CHECK: &str = "cargo nextest run --manifest-path x/Cargo.toml -E 'test(/^one::/)'";

    /// Milestone A gated by `gate`, whose row 1 owns the gate check `check`.
    fn proof_tasks(gate: &str, check: &str) -> Store {
        let text = format!(
            r#"
schema_version = 8

[[milestones]]
id = "A"
rationale = "first"
gates = [{gate:?}]

[[items]]
id = 1
ref = "one"
title = "One"
effort = "S"
status = "done"
milestone = "A"
files = ["src/one.rs"]

[[specs]]
ref = "one"
outcome = "it holds"
executor = "lite"

[[specs.accept]]
behaviour = "it holds"
check = {check:?}
kind = "forward"
writes_build = true
"#
        );
        let doc: toml::Value = toml::from_str(&text).expect("fixture parses");
        crate::tasks::schema::from_toml(&doc).expect("fixture is a task store")
    }

    /// A run directory holding `gate` as entry c1, read by `runner`, and the
    /// id files `files` names, each with its text.
    fn proof_dir(gate: &str, runner: &str, files: &[(&str, &str)]) -> (tempfile::TempDir, RunDir) {
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join(run_dir::LIST),
            format!(
                "[[command]]\nid = \"c1\"\ncommand = {gate:?}\nsource = \"gate\"\n\
                 runner = \"{runner}\"\ntier = \"suite\"\n"
            ),
        )
        .unwrap();
        fs::write(dir.path().join("c1.log"), "").unwrap();
        for (name, text) in files {
            fs::write(dir.path().join(name), text).unwrap();
        }
        let run = RunDir {
            dir: dir.path().to_path_buf(),
            entries: run_dir::read_list(dir.path()).unwrap().entries,
        };
        (dir, run)
    }

    /// The proof rows of milestone A's gate list when its gate `gate` ended
    /// as `outcome` with the run directory `run`.
    fn proofs_after(
        tasks: &Store,
        root: &Path,
        run: &RunDir,
        gate: &str,
        outcome: CommandOutcome,
    ) -> Vec<GateCommand> {
        let gates = list::milestone_config(tasks, &[], "A", root).unwrap();
        let staged = [Staged {
            command: GateCommand {
                command: gate.to_string(),
                ..command(outcome)
            },
            source: String::new(),
        }];
        evaluate_proofs(&ProofCall {
            tasks,
            milestone: "A",
            root,
            gates: &gates,
            run_dir: run,
            staged: &staged,
            rerun: false,
        })
        .unwrap()
    }

    /// Milestone A's full round 0 holding `gate` as `outcome` and `proofs`.
    fn full_run(gate: &str, outcome: CommandOutcome, proofs: Vec<GateCommand>) -> PlanStore {
        let mut commands = vec![GateCommand {
            command: gate.to_string(),
            ..command(outcome)
        }];
        commands.extend(proofs);
        PlanStore {
            gate_rounds: vec![GateRound {
                milestone: "A".to_string(),
                round: 0,
                seq: 1,
                at: "2026-11-06T12:00:00Z".parse().unwrap(),
                scope: GateScope::Full,
                outcome: verdict::round_outcome(&commands),
                commands,
                tree: Vec::new(),
                pre_gate: false,
            }],
            ..PlanStore::default()
        }
    }

    #[test]
    fn an_unjudged_proof_under_a_passing_gate_is_owed() {
        let project = tempfile::tempdir().unwrap();
        let root = project.path();
        let tasks = proof_tasks(PROOF_SUITE, PROOF_CHECK);
        // The suite passed but left no report of its tests.
        let (_dir, run) = proof_dir(PROOF_SUITE, "nextest", &[]);
        for outcome in [CommandOutcome::Pass, CommandOutcome::Flaky] {
            let proofs = proofs_after(&tasks, root, &run, PROOF_SUITE, outcome);
            assert_eq!(proofs.len(), 1, "{proofs:?}");
            let proof = &proofs[0];
            assert_eq!(proof.command, PROOF_CHECK);
            assert_eq!(proof.outcome, CommandOutcome::NotRun, "{proof:?}");
            assert!(proof.unjudged, "{proof:?}");
            assert!(proof.summary.contains("left no report"), "{proof:?}");

            let plan = full_run(PROOF_SUITE, outcome, proofs);
            assert_eq!(plan.gate_rounds[0].outcome, GateOutcome::Pass);
            let standing = verdict::standing(&plan, &tasks, "A", root).unwrap();
            assert_eq!(
                standing,
                verdict::Standing::Owes {
                    held: Vec::new(),
                    unjudged: vec![verdict::OwedProof {
                        command: PROOF_CHECK.to_string(),
                        source: "accept:1:0".to_string(),
                    }],
                }
            );
            assert!(!standing.stands() && standing.owes_a_run());
        }

        // A .NET gate that left no fully qualified names cannot judge it
        // either, so under a passing gate the proof is unjudged the same way.
        let unproved = GateIds {
            passed: owned(&["one::a"]),
            failed: Vec::new(),
            facts: LogFacts::default(),
            qualified: Some(None),
        };
        let (outcome, summary, _) = judge(&unproved, &fqn("one"), "one", "dotnet test", None);
        assert_eq!(outcome, CommandOutcome::NotRun);
        assert!(summary.contains("no fully qualified"), "{summary}");
    }

    #[test]
    fn an_owed_proof_reruns_through_the_held_directory() {
        let project = tempfile::tempdir().unwrap();
        let root = project.path();
        let tasks = proof_tasks(PROOF_SUITE, PROOF_CHECK);
        let (_dir, run) = proof_dir(PROOF_SUITE, "nextest", &[]);
        let proofs = proofs_after(&tasks, root, &run, PROOF_SUITE, CommandOutcome::Pass);
        let mut plan = full_run(PROOF_SUITE, CommandOutcome::Pass, proofs);

        let config = list::milestone_config(&tasks, &[], "A", root)
            .unwrap()
            .config;
        let held = list::owed_proof_entries(&plan, &tasks, "A", root, &config).unwrap();
        assert_eq!(held.len(), 1, "{held:?}");
        assert_eq!(held[0]["command"].as_str(), Some(PROOF_CHECK), "run whole");
        assert_eq!(held[0]["source"].as_str(), Some("accept:1:0"));
        assert_eq!(held[0]["unjudged"], json!(true));
        assert_eq!(
            super::super::run_dir::RunEntry::from_list(&held[0]).command,
            PROOF_CHECK,
            "the held directory runs the check as it stands"
        );

        // The held run's row, merged with `--rerun`, replaces the proof's row.
        let gate = &mut plan.gate_rounds[0];
        let mut rerun = GateCommand {
            command: PROOF_CHECK.to_string(),
            tier: "suite".to_string(),
            ..command(CommandOutcome::Pass)
        };
        let position = place(&mut gate.commands, &mut rerun);
        gate.commands[position] = rerun;
        gate.outcome = verdict::round_outcome(&gate.commands);
        assert_eq!(gate.commands.len(), 2, "{:?}", gate.commands);
        assert_eq!(gate.commands[position].source, "accept:1:0");
        assert!(!gate.commands[position].unjudged);
        assert_eq!(
            verdict::standing(&plan, &tasks, "A", root).unwrap(),
            verdict::Standing::Passed
        );
        assert!(
            list::owed_proof_entries(&plan, &tasks, "A", root, &config)
                .unwrap()
                .is_empty()
        );

        // A failing rerun fails the merged run, which goes to the fix rounds.
        let mut failing = full_run(
            PROOF_SUITE,
            CommandOutcome::Pass,
            proofs_after(&tasks, root, &run, PROOF_SUITE, CommandOutcome::Pass),
        );
        let gate = &mut failing.gate_rounds[0];
        let mut rerun = GateCommand {
            command: PROOF_CHECK.to_string(),
            failed_ids: owned(&["one::a"]),
            ..command(CommandOutcome::Fail)
        };
        let position = place(&mut gate.commands, &mut rerun);
        gate.commands[position] = rerun;
        gate.outcome = verdict::round_outcome(&gate.commands);
        assert_eq!(gate.outcome, GateOutcome::Fail);
        assert!(matches!(
            verdict::standing(&failing, &tasks, "A", root).unwrap(),
            verdict::Standing::Failed {
                routed_base_only: false,
                ..
            }
        ));
    }

    #[test]
    fn a_proof_under_an_unfinished_gate_stays_not_run() {
        let project = tempfile::tempdir().unwrap();
        let root = project.path();
        let tasks = proof_tasks(PROOF_SUITE, PROOF_CHECK);
        let (_dir, run) = proof_dir(PROOF_SUITE, "nextest", &[]);
        for outcome in [CommandOutcome::Timeout, CommandOutcome::NotRun] {
            let proofs = proofs_after(&tasks, root, &run, PROOF_SUITE, outcome);
            assert_eq!(proofs.len(), 1, "{proofs:?}");
            let proof = &proofs[0];
            assert_eq!(proof.outcome, CommandOutcome::NotRun, "{proof:?}");
            assert!(!proof.unjudged, "{proof:?}");
            assert!(proof.summary.contains("did not run"), "{proof:?}");
            assert_eq!(
                verdict::round_outcome(&[command(CommandOutcome::Pass), proof.clone()]),
                GateOutcome::Pass,
                "the proof alone fails nothing"
            );
        }
        let proofs = proofs_after(&tasks, root, &run, PROOF_SUITE, CommandOutcome::Fail);
        assert!(!proofs[0].unjudged, "a failed gate already fails the round");
        let timed_out = full_run(
            PROOF_SUITE,
            CommandOutcome::Timeout,
            proofs_after(&tasks, root, &run, PROOF_SUITE, CommandOutcome::Timeout),
        );
        assert_eq!(timed_out.gate_rounds[0].outcome, GateOutcome::Timeout);
    }
}
