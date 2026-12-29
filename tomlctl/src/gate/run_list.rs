//! `gate run-list`: runs every command of a run directory's `list.toml`, in
//! order, through the launcher `gate run` uses. It executes only the
//! `<id>.sh` and `<id>.fix.sh` scripts the directory holds and the
//! `<id>.rerun.sh` it writes itself from an entry's rerun template, and it
//! reads no flow store. Per command it leaves the launcher's files, the log
//! and its `.ids` and `.passed` files, with those of each inner runner of a
//! wrapper command; for the run, `blocks.txt` in the form
//! `plan run gate --blocks` reads, `result.json` and `progress.json`. All
//! three are written before the first command and replaced as each ends, so
//! a runner killed with no handler run still leaves what passed.
//!
//! On POSIX a stopped runner ends the command it is running before it exits,
//! so a `SIGTERM`, `SIGINT` or `SIGHUP` leaves nothing behind; a `SIGKILL`
//! leaves the command's session to `gate reap`. On Windows closing the
//! runner's job handles ends the command.

use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant, SystemTime};

use anyhow::{Context, Result};
use globset::GlobBuilder;
use regex::Regex;
use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

use super::base::{main_root, resolve_at};
use super::reap::clear_lock;
use super::run::{Ended, Launched, launch};
use super::run_dir::{
    CLEANUP_TIER, CommandResult, IdFile, ListEntry, NotRunReason, Outcome, RESULT, Report,
    RerunResult, Retry, RunListResult, RunState, TAIL_LINES, id_path, log_path, read_list,
    runner_log_path, tail, write_ids,
};
use super::runner::{
    LogFacts, Qualified, ReportFormat, ReportIds, assemblies_path, assembly_name, fill_rerun,
    parse_log, qualified_path, read_qualified, read_report_facts, read_report_ids,
    reports_cover_log,
};
use crate::cli::GateRunListArgs;
use crate::errors::refusal;
use crate::gates_config::SETUP_TIER;
use crate::git_stdin::{check_ignore, git_at, git_quiet, output_with_input, tree_entries};
use crate::integrity::hex_lower;
use crate::invocation::ExitWith;
use crate::io::slashed_display;
use crate::output::print_json_compact;

const BLOCKS: &str = "blocks.txt";
/// The file under the runs root that every `build_lock` command of the
/// repository takes as its one lock.
const BUILD_LOCK: &str = "build.lock";
/// A narrow rerun runs only for a failure naming this many ids or fewer.
const MAX_RERUN_IDS: usize = 10;
/// `rerun.skipped` for a rerun whose failed cases took longer than its
/// `rerun_max_s`.
const RERUN_SKIPPED_LONG: &str = "long";
/// How many failed ids a block's `failed_ids:` line lists.
const BLOCK_IDS: usize = 20;
const LOCK_POLL: Duration = Duration::from_millis(100);
/// How many symbolic links one path is followed through, so a loop of them ends.
const MAX_LINKS: usize = 40;

/// Each `None` leaves that bound off.
#[derive(Clone, Debug, Default)]
pub(crate) struct RunListOpts {
    /// The shell each script runs under; found on `PATH` when absent.
    pub(crate) shell: Option<PathBuf>,
    /// The working directory every script runs in; the caller's when absent.
    pub(crate) cwd: Option<PathBuf>,
    /// Seconds a command may wait for the build lock before it is not run.
    pub(crate) lock_wait_s: Option<u64>,
    /// Seconds from the call's start past which no command runs.
    pub(crate) budget_s: Option<u64>,
}

pub(super) fn run_list_verb(args: GateRunListArgs) -> Result<()> {
    let opts = RunListOpts {
        shell: args.shell,
        cwd: args.cwd,
        lock_wait_s: args.lock_wait_s,
        budget_s: args.budget_s,
    };
    let result = run_list_resumed(&args.run_dir, &opts, args.resume.as_deref())?;
    print_json_compact(&result.compact())?;
    if result.passed() {
        Ok(())
    } else {
        Err(ExitWith(1).into())
    }
}

/// Runs the list in `dir`, a relative path being taken from the repo root,
/// and writes its result files there.
pub(crate) fn run_list(dir: &Path, opts: &RunListOpts) -> Result<RunListResult> {
    run_list_resumed(dir, opts, None)
}

/// [`run_list`], crediting from the run in `resume` each pass reached on
/// the tree the scripts now run on.
fn run_list_resumed(
    dir: &Path,
    opts: &RunListOpts,
    resume: Option<&Path>,
) -> Result<RunListResult> {
    let root = main_root()?;
    let dir = resolve_at(&root, dir);
    let list = read_list(&dir)?;
    let prior = resume
        .map(|prior| resume_dir(&root, &dir, prior))
        .transpose()?;
    let transient = list.transient_regexes()?;
    let shell = match &opts.shell {
        Some(shell) => shell.clone(),
        None => find_shell()?,
    };
    let cwd = opts.cwd.as_ref().map(|cwd| resolve_at(&root, cwd));
    if let Some(cwd) = &cwd
        && !cwd.is_dir()
    {
        return Err(refusal(format!(
            "`--cwd {}` is no directory",
            cwd.display()
        )));
    }
    // Both run directories are left out of every digest this run takes, so a
    // prior directory inside the work tree does not void its own credit.
    let mut unhashed = vec![dir.clone()];
    unhashed.extend(prior.as_ref().map(|prior| prior.dir.clone()));
    let mut credits = match &prior {
        Some(prior) => {
            let tree = tree_digest(cwd.as_deref().unwrap_or(&root), &unhashed);
            prior.credits(&dir, &list.entries, tree.as_deref())?
        }
        None => BTreeMap::new(),
    };
    stop::install();
    let runner = Runner {
        reruns: RefCell::new(BTreeMap::new()),
        dir: &dir,
        root: &root,
        shell: &shell,
        cwd: cwd.as_deref(),
        transient: &transient,
        opts,
        started: Instant::now(),
        progress: RefCell::new(Progress::new(&dir, &list.entries, opts.budget_s)),
        unhashed: &unhashed,
    };

    // Every row reads `not_run` `stopped` until its command ends, so a runner
    // killed at any point leaves files that record only what finished.
    let mut result = RunListResult {
        commands: list
            .entries
            .iter()
            .map(|e| {
                let reason = if e.skip {
                    NotRunReason::Skip
                } else {
                    NotRunReason::Stopped
                };
                CommandResult::not_run(e, reason)
            })
            .collect(),
        stopped_after_tier: None,
        state: RunState::Running,
    };
    runner.record(&result)?;

    let mut failed_tier: Option<String> = None;
    // The entries whose outcome a later identical entry takes rather than
    // running again; a fix that may have changed the tree voids them all.
    let mut reusable: Vec<usize> = Vec::new();
    let (cleanup, main): (Vec<_>, Vec<_>) = list
        .entries
        .iter()
        .enumerate()
        .partition(|(_, e)| e.tier() == CLEANUP_TIER);
    for (index, entry) in main {
        let ended = if entry.skip {
            CommandResult::not_run(entry, NotRunReason::Skip)
        } else if let Some(credited) = credits.remove(&index) {
            credited
        } else if stop::requested() {
            CommandResult::not_run(entry, NotRunReason::Stopped)
        } else if let Some(tier) = failed_tier
            .as_ref()
            .filter(|t| *t != entry.tier() || *t == SETUP_TIER)
        {
            result.stopped_after_tier = Some(tier.clone());
            CommandResult::not_run(entry, NotRunReason::Tier)
        } else if let Some(earlier) = reusable
            .iter()
            .copied()
            .find(|&earlier| same_run(&list.entries[earlier], entry))
        {
            reused(
                &dir,
                &list.entries[earlier],
                &result.commands[earlier],
                entry,
            )?
        } else {
            runner.run_entry(index, entry)?
        };
        // A fix script ran whenever its entry ended fixed, or ended in no
        // pass here having one: whether it then passed or not, it may have
        // changed the tree.
        let fix_ran = ended.outcome == Outcome::Fixed
            || (entry.fix.is_some()
                && !matches!(ended.outcome, Outcome::Pass | Outcome::Flaky)
                && ended.credited_from.is_none());
        if fix_ran {
            reusable.clear();
        } else if ended.reason.is_none() {
            reusable.push(index);
        }
        // A setup entry builds what every later entry runs, so one that did
        // not pass leaves them all unrun. A `continue_on_fail` entry's failure
        // is recorded but stops no later tier.
        let failed = if entry.tier() == SETUP_TIER {
            !ended.outcome.passed() && ended.reason != Some(NotRunReason::Skip)
        } else {
            matches!(ended.outcome, Outcome::Fail | Outcome::Timeout) && !entry.continue_on_fail
        };
        if failed && failed_tier.is_none() {
            failed_tier = Some(entry.tier().to_string());
        }
        runner.progress.borrow_mut().end(index, &ended);
        result.commands[index] = ended;
        runner.record(&result)?;
    }
    for (index, entry) in cleanup {
        let ended = if entry.skip {
            CommandResult::not_run(entry, NotRunReason::Skip)
        } else if stop::requested() {
            CommandResult::not_run(entry, NotRunReason::Stopped)
        } else {
            runner.run_entry(index, entry)?
        };
        runner.progress.borrow_mut().end(index, &ended);
        result.commands[index] = ended;
        runner.record(&result)?;
    }
    result.state = if stop::requested() {
        RunState::Stopped
    } else {
        RunState::Done
    };
    runner.record(&result)?;
    Ok(result)
}

/// A prior run directory a run is resumed from, read.
struct Prior {
    dir: PathBuf,
    entries: Vec<ListEntry>,
    result: RunListResult,
}

/// `resume` resolved and read: it must hold a `list.toml` and a readable
/// `result.json`, and must not be the run's own directory.
fn resume_dir(root: &Path, dir: &Path, resume: &Path) -> Result<Prior> {
    let prior = resolve_at(root, resume);
    let same = match (prior.canonicalize(), dir.canonicalize()) {
        (Ok(a), Ok(b)) => a == b,
        _ => prior == dir,
    };
    if same {
        return Err(refusal(format!(
            "`--resume {}` is the run directory itself: name the stopped run's directory",
            slashed_display(&prior)
        )));
    }
    let entries = read_list(&prior)
        .with_context(|| format!("`--resume {}`", slashed_display(&prior)))?
        .entries;
    let path = prior.join(RESULT);
    let bytes = fs::read(&path).map_err(|e| {
        refusal(format!(
            "`--resume {}` holds no readable {RESULT}: {e}",
            slashed_display(&prior)
        ))
    })?;
    let result = RunListResult::parse(&bytes).ok_or_else(|| {
        refusal(format!(
            "`--resume {}`: {RESULT} is not a run-list result",
            slashed_display(&prior)
        ))
    })?;
    Ok(Prior {
        dir: prior,
        entries,
        result,
    })
}

impl Prior {
    /// The credited row of each command of `entries` that passed here, as
    /// `pass`, `fixed` or `flaky`, with the same command, runners and fix and
    /// a `tree` equal to `tree`, keyed by its index. Its log and id files are
    /// copied under the command's id in `dir`. A cleanup or skip entry is
    /// never credited, and no tree credits nothing.
    fn credits(
        &self,
        dir: &Path,
        entries: &[ListEntry],
        tree: Option<&str>,
    ) -> Result<BTreeMap<usize, CommandResult>> {
        let mut credits = BTreeMap::new();
        let Some(tree) = tree else {
            return Ok(credits);
        };
        let mut used: BTreeSet<&str> = BTreeSet::new();
        for (index, entry) in entries.iter().enumerate() {
            if entry.skip || entry.tier() == CLEANUP_TIER {
                continue;
            }
            let found = self.result.commands.iter().find(|row| {
                !used.contains(row.id.as_str())
                    && row.outcome.passed()
                    && row.command == entry.command
                    && row.tree.as_deref() == Some(tree)
                    && self.entries.iter().any(|prior| {
                        prior.id == row.id
                            && prior.runner == entry.runner
                            && prior.runners == entry.runners
                            && prior.fix == entry.fix
                    })
            });
            let Some(row) = found else {
                continue;
            };
            used.insert(row.id.as_str());
            let log = log_path(dir, &entry.id);
            let copied = copy_run_files(&self.dir, &row.id, dir, entry)?;
            credits.insert(
                index,
                CommandResult {
                    id: entry.id.clone(),
                    source: entry.source.clone(),
                    command: entry.command.clone(),
                    tier: entry.tier().to_string(),
                    reason: None,
                    log: copied.then(|| slashed_display(&log)),
                    credited_from: Some(slashed_display(&self.dir)),
                    ..row.clone()
                },
            );
        }
        Ok(credits)
    }
}

/// Copies the log, id files, qualified names and assemblies the command
/// `from_id` left in `from_dir`, its inner runners' among them, to the paths
/// of `entry` in `dir`; whether its log existed.
fn copy_run_files(from_dir: &Path, from_id: &str, dir: &Path, entry: &ListEntry) -> Result<bool> {
    let log = log_path(dir, &entry.id);
    let prior_log = log_path(from_dir, from_id);
    let copied = copy_if_present(&prior_log, &log)?;
    for kind in [IdFile::Failed, IdFile::Passed] {
        let (from, to) = (id_path(&prior_log, kind), id_path(&log, kind));
        copy_if_present(&from, &to)?;
        copy_if_present(&qualified_path(&from), &qualified_path(&to))?;
    }
    copy_if_present(&assemblies_path(&prior_log), &assemblies_path(&log))?;
    for inner in &entry.runners {
        let from = runner_log_path(from_dir, from_id, &inner.runner);
        let to = runner_log_path(dir, &entry.id, &inner.runner);
        for kind in [IdFile::Failed, IdFile::Passed] {
            let (from, to) = (id_path(&from, kind), id_path(&to, kind));
            copy_if_present(&from, &to)?;
            copy_if_present(&qualified_path(&from), &qualified_path(&to))?;
        }
        copy_if_present(&assemblies_path(&from), &assemblies_path(&to))?;
    }
    Ok(copied)
}

/// Whether `entry` would run exactly what `earlier` ran: the same command,
/// runners, report format, rerun and fix, with no fix of its own, so a base
/// list that answers two failing commands with one narrow command runs it
/// once. Each entry's report path is its own, so it is set aside: the
/// report is compared by format and the rerun by its [`rerun_key`].
fn same_run(earlier: &ListEntry, entry: &ListEntry) -> bool {
    let format = |e: &ListEntry| e.report.as_ref().map(|report| report.format);
    let rerun = |e: &ListEntry| e.rerun.as_deref().map(|rerun| rerun_key(e, rerun));
    !earlier.skip
        && earlier.fix.is_none()
        && entry.fix.is_none()
        && earlier.command == entry.command
        && earlier.runner == entry.runner
        && earlier.runners == entry.runners
        && format(earlier) == format(entry)
        && rerun(earlier) == rerun(entry)
}

/// The row of `entry` taking the outcome `earlier` reached as the row
/// `ended`, its files copied under `entry`'s id in `dir`.
fn reused(
    dir: &Path,
    earlier: &ListEntry,
    ended: &CommandResult,
    entry: &ListEntry,
) -> Result<CommandResult> {
    let copied = copy_run_files(dir, &earlier.id, dir, entry)?;
    let rerun_log = dir.join(format!("{}.rerun.log", earlier.id));
    if rerun_log.is_file() {
        copy_if_present(&rerun_log, &dir.join(format!("{}.rerun.log", entry.id)))?;
    }
    if let (Some(from), Some(to)) = (&earlier.report, &entry.report)
        && from.path != to.path
    {
        copy_report(&from.path, &to.path)?;
        copy_report(&aside_path(&from.path), &aside_path(&to.path))?;
    }
    Ok(CommandResult {
        id: entry.id.clone(),
        source: entry.source.clone(),
        command: entry.command.clone(),
        tier: entry.tier().to_string(),
        log: copied.then(|| slashed_display(&log_path(dir, &entry.id))),
        ..ended.clone()
    })
}

/// Copies `from` to `to` when `from` exists; whether it did.
fn copy_if_present(from: &Path, to: &Path) -> Result<bool> {
    match fs::copy(from, to) {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e).with_context(|| format!("copying {} to {}", from.display(), to.display())),
    }
}

/// The digest of the tree a command's outcome was reached on: `HEAD` and the
/// content of every file that differs from it, staged or not, or is
/// untracked at `at`, leaving out each of
/// `run_dirs` and every flow-store root, so writing a store or a run's own
/// files between two runs leaves it unchanged. None when git cannot say.
pub(crate) fn tree_digest(at: &Path, run_dirs: &[PathBuf]) -> Option<String> {
    let (top, files) = dirty_listing(at)?;
    let head = git_quiet(at, &["rev-parse", "--verify", "-q", "HEAD"]).unwrap_or_default();
    let run_rels: Vec<String> = run_dirs
        .iter()
        .filter_map(|dir| relative_to(&top, dir))
        .collect();
    let mut hasher = Sha256::new();
    hasher.update(b"HEAD ");
    hasher.update(String::from_utf8_lossy(&head).trim().as_bytes());
    hasher.update(b"\n");
    for (path, digest) in files.iter().filter(|(path, _)| !excluded(path, &run_rels)) {
        hasher.update(path.as_bytes());
        hasher.update(b"\0");
        match digest {
            Some(digest) => hasher.update(hex_lower(digest).as_bytes()),
            None => hasher.update(b"-"),
        }
        hasher.update(b"\n");
    }
    Some(hex_lower(&hasher.finalize()))
}

/// The digest of what the tree at `at` holds, whatever is committed: the path
/// and blob id of every tracked file and every untracked, unignored one as the
/// working tree has it, leaving out every flow-store root. A file that cannot be
/// read counts by its path alone. Committing or staging a file as it stands
/// leaves it unchanged. None when git cannot say.
pub(crate) fn content_digest(at: &Path) -> Option<String> {
    let (top, files) = dirty_listing(at)?;
    let mut ids = head_blobs(&top)?;
    for path in files.keys() {
        ids.remove(path);
    }
    let kept = |path: &str| !excluded(path, &[]);
    ids.retain(|path, _| kept(path));
    ids.extend(working_blobs(
        &top,
        files.into_keys().filter(|path| kept(path)),
    )?);
    let mut hasher = Sha256::new();
    for (path, id) in &ids {
        hasher.update(path.as_bytes());
        hasher.update(b"\0");
        hasher.update(id.as_bytes());
        hasher.update(b"\n");
    }
    Some(hex_lower(&hasher.finalize()))
}

/// Which of `paths`, relative to `root`, can change with [`content_digest`]
/// staying the same: those under a flow-store root, the ignored ones, those that
/// a symbolic link leads to either, and those that are, or lie beyond, a link
/// that leads out of the repository.
pub(crate) fn outside_content_digest(root: &Path, paths: &[String]) -> BTreeSet<String> {
    if paths.is_empty() {
        return BTreeSet::new();
    }
    let leads_out = |link: &str| {
        let link = root.join(link);
        link.exists() && relative_to(root, &link).is_none()
    };
    let asked: Vec<(&String, Vec<String>)> = paths
        .iter()
        .map(|path| (path, names_through_links(root, path)))
        .collect();
    let names: Vec<&str> = asked
        .iter()
        .flat_map(|(_, names)| names.iter().map(String::as_str))
        .collect();
    let ignored = ignored_paths(root, &names);
    asked
        .iter()
        .filter(|(path, names)| {
            excluded(path, &[])
                || names
                    .iter()
                    .any(|name| excluded(name, &[]) || ignored.contains(name))
                || names.first().is_some_and(|first| leads_out(first))
        })
        .map(|(path, _)| (*path).clone())
        .collect()
}

/// The paths under `root` that reading `path` goes by: each symbolic link met,
/// the shallowest first, then where the last one leads, whether or not anything
/// is there. A path with no link is the only one. None lies beyond a link, so
/// git can judge each.
fn names_through_links(root: &Path, path: &str) -> Vec<String> {
    let top = root
        .canonicalize()
        .map_or_else(|_| root.to_path_buf(), crate::strip_verbatim_drive);
    let name = |at: &Path| {
        let rel = at.strip_prefix(&top).ok()?;
        (!rel.as_os_str().is_empty()).then(|| slashed_display(rel))
    };
    let mut names = Vec::new();
    let mut links = 0;
    let mut at = top.clone();
    let mut rest = PathBuf::from(path);
    loop {
        let mut parts = rest.components();
        let Some(part) = parts.next() else { break };
        let mut after = parts.as_path().to_path_buf();
        match part {
            Component::CurDir => {}
            Component::ParentDir => {
                at.pop();
            }
            // An absolute target's root replaces the whole of `at`.
            _ => {
                at.push(part);
                if let Ok(target) = fs::read_link(&at) {
                    links += 1;
                    if links > MAX_LINKS {
                        break;
                    }
                    names.extend(name(&at));
                    at.pop();
                    after = crate::strip_verbatim_drive(target).join(after);
                }
            }
        }
        rest = after;
    }
    names.extend(name(&at));
    names
}

/// Which of `paths`, relative to `root`, git ignores. Git refuses the whole
/// list over one path it cannot judge, such as one inside a submodule, so each
/// is then asked alone and a refused one counts as not ignored.
fn ignored_paths(root: &Path, paths: &[&str]) -> BTreeSet<String> {
    let ask = |paths: &[&str]| -> Option<Vec<String>> {
        let printed = check_ignore(root, paths.iter().copied(), false).ok()?;
        let printed = String::from_utf8_lossy(&printed);
        Some(printed.split('\0').map(str::to_string).collect())
    };
    let ignored = ask(paths).unwrap_or_else(|| {
        let alone = paths.iter().filter_map(|path| ask(&[path]));
        alone.flatten().collect()
    });
    ignored.into_iter().collect()
}

/// The id of each file of the repository's `HEAD`, keyed by its repo-relative
/// path; empty before the first commit and none when git cannot say.
fn head_blobs(top: &Path) -> Option<BTreeMap<String, String>> {
    if git_quiet(top, &["rev-parse", "--verify", "-q", "HEAD"]).is_none() {
        return Some(BTreeMap::new());
    }
    let listed = git_quiet(top, &["ls-tree", "-r", "-z", "--full-tree", "HEAD"])?;
    tree_entries(&String::from_utf8_lossy(&listed))
        .map(|entry| entry.map(|e| (e.path.to_string(), e.id.to_string())))
        .collect()
}

/// The id git would store each of `paths` under as it is on disk. A deleted
/// one has none; a repository nested in the tree takes its own content's
/// digest, since git gives no id for its uncommitted files.
fn working_blobs(
    top: &Path,
    paths: impl Iterator<Item = String>,
) -> Option<BTreeMap<String, String>> {
    let mut ids = BTreeMap::new();
    let mut files = Vec::new();
    for path in paths {
        let full = top.join(&path);
        let Ok(meta) = fs::symlink_metadata(&full) else {
            continue;
        };
        if meta.is_symlink() {
            // `--stdin-paths` would read the file the link points at.
            let target = slashed_display(&fs::read_link(&full).ok()?);
            let id = hash_object(top, "--stdin", &target)?.pop()?;
            ids.insert(path, id);
        } else if meta.is_file() {
            // `git hash-object` gives no id at all when it cannot read one file.
            if fs::File::open(&full).is_ok() {
                files.push(path);
            } else {
                ids.insert(path, "unreadable".to_string());
            }
        } else if full.join(".git").exists() {
            ids.insert(path, content_digest(&full)?);
        }
    }
    if files.is_empty() {
        return Some(ids);
    }
    let quoted: String = files
        .iter()
        .map(|path| format!("{}\n", c_quoted(path)))
        .collect();
    let hashed = hash_object(top, "--stdin-paths", &quoted)?;
    if hashed.len() != files.len() {
        return None;
    }
    ids.extend(files.into_iter().zip(hashed));
    Some(ids)
}

/// `path` in the quoted form `--stdin-paths` reads, so that a name holding a
/// line break or opening with a quote stays one path.
fn c_quoted(path: &str) -> String {
    let escaped = path
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r");
    format!("\"{escaped}\"")
}

/// The ids `git hash-object <mode>` prints for `input`, one per line; none
/// when it fails on any.
fn hash_object(top: &Path, mode: &str, input: &str) -> Option<Vec<String>> {
    let mut cmd = git_at(top);
    cmd.args(["hash-object", mode]).stderr(Stdio::null());
    let (out, written) = output_with_input(&mut cmd, input.as_bytes()).ok()?;
    written.ok()?;
    out.status.success().then(|| {
        String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(str::to_string)
            .collect()
    })
}

/// Whether a repo-relative path lies under a run directory or a root the
/// flow-store exclude block names.
fn excluded(path: &str, run_rels: &[String]) -> bool {
    let under = |root: &str| path == root || path.starts_with(&format!("{root}/"));
    run_rels.iter().any(|rel| rel.is_empty() || under(rel)) || crate::flow::tracking::excluded(path)
}

/// `path` relative to `top`, with `/`; none when it lies outside it.
fn relative_to(top: &Path, path: &Path) -> Option<String> {
    let canonical = |p: &Path| p.canonicalize().ok().map(crate::strip_verbatim_drive);
    let rel = canonical(path)?
        .strip_prefix(canonical(top)?)
        .ok()?
        .to_path_buf();
    Some(slashed_display(&rel))
}

/// Each dirty file's repo-relative path and its content digest, none when
/// the file is deleted.
type DirtyFiles = BTreeMap<String, Option<Vec<u8>>>;

/// The work tree's top and the digest of each file that differs from `HEAD`,
/// staged or not, or is untracked there, keyed by its repo-relative path;
/// none when git cannot say. A deleted file's digest is none. Before the
/// first commit every indexed file counts as differing.
fn dirty_listing(at: &Path) -> Option<(PathBuf, DirtyFiles)> {
    let top = git_quiet(at, &["rev-parse", "--show-toplevel"])?;
    let top = PathBuf::from(String::from_utf8_lossy(&top).trim());
    let changed = match git_quiet(at, &["rev-parse", "--verify", "-q", "HEAD"]) {
        Some(_) => git_quiet(
            at,
            &[
                "diff",
                "HEAD",
                "--name-only",
                "--no-renames",
                "--no-ext-diff",
                "-z",
            ],
        )?,
        None => git_quiet(at, &["ls-files", "-z", "--full-name", "--cached"])?,
    };
    let untracked = git_quiet(
        at,
        &[
            "ls-files",
            "-z",
            "--full-name",
            "--others",
            "--exclude-standard",
        ],
    )?;
    let files = changed
        .split(|b| *b == 0)
        .chain(untracked.split(|b| *b == 0))
        .filter(|p| !p.is_empty())
        .map(|p| {
            let rel = String::from_utf8_lossy(p).into_owned();
            let digest = fs::read(top.join(&rel))
                .ok()
                .map(|bytes| Sha256::digest(&bytes).to_vec());
            (rel, digest)
        })
        .collect();
    Some((top, files))
}

/// `bash` from `PATH`. On Windows a `bash.exe` under `System32` or
/// `WindowsApps` is the WSL launcher, which cannot read the run directory,
/// so it is passed over, and Git for Windows' default install is the
/// fallback.
fn find_shell() -> Result<PathBuf> {
    let name = if cfg!(windows) { "bash.exe" } else { "bash" };
    if let Some(path) = std::env::var_os("PATH") {
        for dir in std::env::split_paths(&path) {
            if cfg!(windows) {
                let lower = dir.to_string_lossy().to_ascii_lowercase();
                if lower.trim_end_matches(['\\', '/']).ends_with("system32")
                    || lower.contains("windowsapps")
                {
                    continue;
                }
            }
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Ok(candidate);
            }
        }
    }
    let fallback = PathBuf::from(r"C:\Program Files\Git\bin\bash.exe");
    if cfg!(windows) && fallback.is_file() {
        return Ok(fallback);
    }
    Err(refusal(
        "no bash found on PATH: name the shell with `--shell <path>`",
    ))
}

/// How one launch of a script ended.
enum Run {
    Done(Launched),
    /// The budget ended it, or left it no time to start.
    Budget,
    Stopped,
    /// It never started; the reason is in its log.
    NotStarted,
}

/// A full run of an entry's script, read.
struct Attempt {
    run: Run,
    facts: LogFacts,
    /// The fully qualified names its TRX reports give.
    qualified: Option<Qualified>,
    /// For a wrapper command, what each inner runner that wrote its report
    /// during the attempt gives.
    inner: BTreeMap<String, InnerFound>,
    /// The summed duration of the failed cases its report gives, from the
    /// read that gave its ids.
    failed_duration_s: Option<f64>,
}

/// What the reports an inner runner of a wrapper wrote during an attempt
/// give: its ids, and for a .NET runner the fully qualified names of its
/// tests and the assemblies they ran.
#[derive(Clone, Debug, Default)]
struct InnerFound {
    ids: ReportIds,
    qualified: Option<Qualified>,
}

impl Attempt {
    fn outcome(&self) -> Outcome {
        match &self.run {
            Run::Done(launched)
                if launched.ended == Some(Ended::Timeout) || launched.code == 124 =>
            {
                Outcome::Timeout
            }
            Run::Done(launched) if launched.code == 0 && self.facts.flaky_markers > 0 => {
                Outcome::Flaky
            }
            Run::Done(launched) if launched.code == 0 => Outcome::Pass,
            Run::Done(_) | Run::NotStarted => Outcome::Fail,
            Run::Budget | Run::Stopped => Outcome::NotRun,
        }
    }

    fn exit(&self) -> Option<i64> {
        match &self.run {
            Run::Done(launched) => Some(launched.code),
            Run::NotStarted => Some(127),
            _ => None,
        }
    }

    fn duration_s(&self) -> u64 {
        match &self.run {
            Run::Done(launched) => launched.duration_s,
            _ => 0,
        }
    }

    /// The reason a run that was cut short is recorded `not_run`.
    fn cut(&self) -> Option<NotRunReason> {
        match self.run {
            Run::Budget => Some(NotRunReason::Budget),
            Run::Stopped => Some(NotRunReason::Stopped),
            _ => None,
        }
    }
}

/// A filled rerun one entry ran, which a later entry of the run filling the
/// same text, by [`rerun_key`], reuses rather than running again.
#[derive(Clone)]
struct RanRerun {
    log: PathBuf,
    /// The report the rerun wrote, at the path of the entry that ran it.
    report: Option<PathBuf>,
    /// None for a rerun that never started.
    exit: Option<i64>,
    duration_s: u64,
    timed_out: bool,
    facts: LogFacts,
    qualified: Option<Qualified>,
}

struct Runner<'a> {
    /// Each filled rerun this run launched, by its [`rerun_key`].
    reruns: RefCell<BTreeMap<String, RanRerun>>,
    dir: &'a Path,
    root: &'a Path,
    shell: &'a Path,
    cwd: Option<&'a Path>,
    transient: &'a [Regex],
    opts: &'a RunListOpts,
    started: Instant,
    progress: RefCell<Progress>,
    /// The run directories every tree digest leaves out.
    unhashed: &'a [PathBuf],
}

impl Runner<'_> {
    fn budget_left(&self) -> Option<Duration> {
        self.opts
            .budget_s
            .map(|budget| Duration::from_secs(budget).saturating_sub(self.started.elapsed()))
    }

    fn run_entry(&self, index: usize, entry: &ListEntry) -> Result<CommandResult> {
        if self.budget_left() == Some(Duration::ZERO) {
            return Ok(CommandResult::not_run(entry, NotRunReason::Budget));
        }
        let id = entry.id.as_str();
        let script = self.dir.join(format!("{id}.sh"));
        let log = log_path(self.dir, id);
        let first = if entry.build_lock {
            Phase::Lock
        } else {
            Phase::Run
        };
        self.progress.borrow_mut().begin(index, entry, first, &log);
        let _lock = if entry.build_lock {
            match self.build_lock()? {
                Ok(lock) => {
                    self.set_phase(Phase::Run, &log);
                    Some(lock)
                }
                Err(reason) => return Ok(CommandResult::not_run(entry, reason)),
            }
        } else {
            None
        };

        let mut attempt = self.attempt(entry, &script, &log)?;
        let mut total_s = attempt.duration_s();
        let mut retried = None;
        // A transient pattern judges only a failure that named no failed
        // test, so a test whose own output matches one is never rerun whole.
        // The `retry` key retries any failure once, and its pass is `flaky`.
        let transient = attempt.outcome() == Outcome::Fail
            && attempt.facts.failed.is_empty()
            && self.is_transient(entry, &log)?;
        let by_key = attempt.outcome() == Outcome::Fail && entry.retry > 0 && !transient;
        // A later phase the budget or a stop cuts leaves the failure an
        // earlier run reached standing, with the cut as the row's reason;
        // only a first run that was itself cut is `not_run`.
        let mut cut = None;
        if transient || by_key {
            self.set_phase(Phase::Retry, &log);
            let first_log = self.dir.join(format!("{id}.first.log"));
            keep_log(&log, &first_log)?;
            let again = self.attempt(entry, &script, &log)?;
            retried = Some(if transient {
                Retry::Transient
            } else {
                Retry::Key
            });
            if let Some(reason) = again.cut() {
                keep_log(&first_log, &log)?;
                cut = Some(reason);
            } else {
                total_s += again.duration_s();
                attempt = again;
            }
        }
        if let Some(reason) = attempt.cut() {
            return Ok(CommandResult::not_run(entry, reason));
        }
        let mut outcome = attempt.outcome();
        if by_key && outcome == Outcome::Pass {
            outcome = Outcome::Flaky;
        }
        let mut failed = attempt.facts.failed.clone();
        let mut passed = attempt.facts.passed.clone();
        let mut qualified = attempt.qualified.clone();
        let mut inner = attempt.inner.clone();
        let mut rerun = None;
        let mut fix_paths = None;
        if outcome == Outcome::Timeout {
            self.clear_locks(entry)?;
        }

        // A rerun whose failed cases already took longer than `rerun_max_s`
        // would most likely fail the same way, so it is skipped; any other
        // rerun is cut off at that budget. A filled text an earlier entry of
        // this run already reran is not run again: its log, report and facts
        // stand, copied to this entry's own paths.
        if outcome == Outcome::Fail
            && cut.is_none()
            && let Some(template) = &entry.rerun
            && (1..=MAX_RERUN_IDS).contains(&failed.len())
            && let Some(filled) = fill_rerun(template, &failed)
        {
            let estimate = attempt.failed_duration_s;
            let estimate_s = estimate.map(|secs| secs.ceil() as u64);
            let rerun_max_s = entry.rerun_max_s();
            if estimate.is_some_and(|secs| secs > rerun_max_s as f64) {
                rerun = Some(RerunResult {
                    command: filled,
                    skipped: Some(RERUN_SKIPPED_LONG.into()),
                    estimate_s,
                    ..RerunResult::default()
                });
            } else {
                let rerun_log = self.dir.join(format!("{id}.rerun.log"));
                let key = rerun_key(entry, &filled);
                let earlier = self.reruns.borrow().get(&key).cloned();
                let ran = match earlier {
                    Some(ran) => {
                        if ran.log.is_file() {
                            fs::copy(&ran.log, &rerun_log).with_context(|| {
                                format!("copying {} to {}", ran.log.display(), rerun_log.display())
                            })?;
                        }
                        if let (Some(own), Some(from)) = (&entry.report, &ran.report)
                            && own.path != *from
                        {
                            set_report_aside(&own.path)?;
                            copy_report(from, &own.path)?;
                        }
                        Some(ran)
                    }
                    None => {
                        let budget_s = entry.timeout_s.min(rerun_max_s);
                        match self.rerun(entry, &filled, &rerun_log, budget_s)? {
                            Ok(ran) => {
                                if ran.timed_out {
                                    self.clear_locks(entry)?;
                                }
                                self.reruns.borrow_mut().insert(key, ran.clone());
                                total_s += ran.duration_s;
                                Some(ran)
                            }
                            Err(reason) => {
                                cut = Some(reason);
                                rerun = Some(RerunResult {
                                    command: filled.clone(),
                                    skipped: Some(reason.as_str().into()),
                                    estimate_s,
                                    ..RerunResult::default()
                                });
                                None
                            }
                        }
                    }
                };
                if let Some(ran) = ran {
                    let facts = &ran.facts;
                    if let (Some(names), Some(rerun_names)) =
                        (&mut qualified, ran.qualified.clone())
                    {
                        for (id, found) in rerun_names.by_id {
                            names.by_id.entry(id).or_default().extend(found);
                        }
                    }
                    match ran.exit {
                        Some(code) => {
                            if rerun_is_flaky(code, &failed, facts) {
                                outcome = Outcome::Flaky;
                                passed.append(&mut failed);
                            }
                            rerun = Some(RerunResult {
                                command: filled,
                                exit: Some(code),
                                summary: facts.summary.clone(),
                                duration_s: ran.duration_s,
                                skipped: None,
                                estimate_s,
                            });
                        }
                        None => {
                            rerun = Some(RerunResult {
                                command: filled,
                                exit: Some(127),
                                estimate_s,
                                ..RerunResult::default()
                            });
                        }
                    }
                    let recovered: BTreeSet<&String> = facts
                        .passed
                        .iter()
                        .filter(|p| !facts.failed.contains(p))
                        .collect();
                    failed.retain(|f| !recovered.contains(f));
                    passed.extend(recovered.into_iter().cloned());
                }
            }
        }

        if outcome == Outcome::Fail && cut.is_none() && entry.fix.is_some() {
            let fix_script = self.dir.join(format!("{id}.fix.sh"));
            let fix_log = self.dir.join(format!("{id}.fix.log"));
            self.set_phase(Phase::Fix, &fix_log);
            let before = self.dirty_files();
            let run =
                self.launch_script(&format!("{id}-fix"), &fix_script, &fix_log, entry.timeout_s)?;
            match run {
                Run::Budget => cut = Some(NotRunReason::Budget),
                Run::Stopped => cut = Some(NotRunReason::Stopped),
                Run::Done(launched) => total_s += launched.duration_s,
                Run::NotStarted => {}
            }
            if cut.is_none() {
                let after = self.dirty_files();
                let unfixed_log = self.dir.join(format!("{id}.unfixed.log"));
                keep_log(&log, &unfixed_log)?;
                self.set_phase(Phase::Fix, &log);
                let fixed = self.attempt(entry, &script, &log)?;
                if let Some(reason) = fixed.cut() {
                    keep_log(&unfixed_log, &log)?;
                    cut = Some(reason);
                } else {
                    attempt = fixed;
                    total_s += attempt.duration_s();
                    outcome = match attempt.outcome() {
                        Outcome::Pass | Outcome::Flaky => Outcome::Fixed,
                        other => other,
                    };
                    if outcome == Outcome::Timeout {
                        self.clear_locks(entry)?;
                    }
                    failed = attempt.facts.failed.clone();
                    passed = attempt.facts.passed.clone();
                    qualified = attempt.qualified.clone();
                    inner = attempt.inner.clone();
                    fix_paths = Some(changed(&before, &after));
                }
            }
        }

        let failed = sorted(failed);
        let passed = sorted(passed);
        write_ids(&log, IdFile::Failed, &failed)?;
        write_ids(&log, IdFile::Passed, &passed)?;
        write_qualified(&log, qualified.as_ref(), &failed, &passed)?;
        write_inner_ids(self.dir, id, &inner, &failed)?;
        let tail = if matches!(outcome, Outcome::Fail | Outcome::Timeout) {
            String::from_utf8_lossy(tail(&read_or_empty(&log), TAIL_LINES)).into_owned()
        } else {
            String::new()
        };
        let paths = match fix_paths {
            Some(paths) if outcome == Outcome::Fixed => paths,
            _ => attempt.facts.paths.clone(),
        };
        Ok(CommandResult {
            id: entry.id.clone(),
            source: entry.source.clone(),
            command: entry.command.clone(),
            tier: entry.tier().to_string(),
            outcome,
            reason: cut,
            exit: attempt.exit(),
            duration_s: attempt.duration_s(),
            total_s,
            summary: attempt.facts.summary.clone(),
            failed_ids: failed,
            paths,
            tail,
            retried,
            rerun,
            log: Some(slashed_display(&log)),
            tree: tree_digest(self.at(), self.unhashed),
            credited_from: None,
        })
    }

    /// One full run of the entry's script into `log`, read with its runner
    /// and, for an entry with a report, the ids that report gives.
    fn attempt(&self, entry: &ListEntry, script: &Path, log: &Path) -> Result<Attempt> {
        if let Some(report) = &entry.report {
            remove_report(&report.path)?;
        }
        let since = SystemTime::now();
        let run = self.launch_script(&entry.id, script, log, entry.timeout_s)?;
        let (facts, inner, failed_duration_s) = self.read_facts(entry, log, since);
        Ok(Attempt {
            run,
            facts,
            qualified: qualified_names(entry),
            inner,
            failed_duration_s,
        })
    }

    /// Runs the filled rerun `filled` of `entry` into `log`, cut off after
    /// `budget_s`; the reason it is `not_run` when the budget or a stop cut it.
    fn rerun(
        &self,
        entry: &ListEntry,
        filled: &str,
        log: &Path,
        budget_s: u64,
    ) -> Result<std::result::Result<RanRerun, NotRunReason>> {
        let id = entry.id.as_str();
        let script = self.dir.join(format!("{id}.rerun.sh"));
        write_file(&script, format!("{filled}\n").as_bytes())?;
        // The first run's report is kept aside, so a report at the entry's
        // path afterwards is the rerun's own.
        if let Some(report) = &entry.report {
            set_report_aside(&report.path)?;
        }
        self.set_phase(Phase::Rerun, log);
        let since = SystemTime::now();
        let run = self.launch_script(&format!("{id}-rerun"), &script, log, budget_s)?;
        let (facts, _, _) = self.read_facts(entry, log, since);
        let (exit, duration_s, timed_out) = match &run {
            Run::Budget => return Ok(Err(NotRunReason::Budget)),
            Run::Stopped => return Ok(Err(NotRunReason::Stopped)),
            Run::Done(launched) => (
                Some(launched.code),
                launched.duration_s,
                launched.ended == Some(Ended::Timeout) || launched.code == 124,
            ),
            Run::NotStarted => (None, 0, false),
        };
        Ok(Ok(RanRerun {
            log: log.to_path_buf(),
            report: entry.report.as_ref().map(|report| report.path.clone()),
            exit,
            duration_s,
            timed_out,
            facts,
            qualified: qualified_names(entry),
        }))
    }

    /// The facts of `log`, with the ids of the entry's report when it wrote
    /// one. A report the command never wrote leaves the log's ids standing,
    /// and a TRX report's ids are added to the log's, since a project whose
    /// test host died writes no report while its log still names failures.
    /// A wrapper's facts also give the ids of each inner runner whose report
    /// was written at or after `since`. Last comes the summed duration of
    /// the failed cases the entry's report gives, from the same read.
    fn read_facts(
        &self,
        entry: &ListEntry,
        log: &Path,
        since: SystemTime,
    ) -> (LogFacts, BTreeMap<String, InnerFound>, Option<f64>) {
        let bytes = read_or_empty(log);
        let mut facts = parse_log(&bytes, entry.runner.as_deref());
        if !entry.runners.is_empty() {
            let base = self.cwd.unwrap_or(self.root);
            let inner = inner_ids(entry, base, since);
            if !inner.is_empty() {
                let mut failed = BTreeSet::new();
                let mut passed = BTreeSet::new();
                for runner in &entry.runners {
                    let (runner_failed, runner_passed) = match inner.get(&runner.runner) {
                        Some(found) => (found.ids.failed.clone(), found.ids.passed.clone()),
                        None => {
                            let own = parse_log(&bytes, Some(&runner.runner));
                            (own.failed, own.passed)
                        }
                    };
                    failed.extend(runner_failed);
                    passed.extend(runner_passed);
                }
                facts.passed = passed.difference(&failed).cloned().collect();
                facts.failed = failed.into_iter().collect();
            }
            return (facts, inner, None);
        }
        let mut failed_duration_s = None;
        if let (Some(runner), Some(Report { path, format })) = (&entry.runner, &entry.report) {
            let root = slashed_display(self.cwd.unwrap_or(self.root));
            let read = read_report_facts(runner, path, *format, Some(&root)).unwrap_or_default();
            failed_duration_s = read.failed_duration_s;
            if let Some(ids) = read.ids {
                if *format == ReportFormat::Trx {
                    let failed = sorted([ids.failed, std::mem::take(&mut facts.failed)].concat());
                    let passed = [ids.passed, std::mem::take(&mut facts.passed)].concat();
                    facts.passed = sorted(passed)
                        .into_iter()
                        .filter(|id| !failed.contains(id))
                        .collect();
                    facts.failed = failed;
                } else {
                    facts.failed = ids.failed;
                    facts.passed = ids.passed;
                }
            }
        }
        (facts, BTreeMap::new(), failed_duration_s)
    }

    /// Runs `script` under the shell as launch `launch_id`, its output to
    /// `log`, bounded by `timeout_s` and the budget left.
    fn launch_script(
        &self,
        launch_id: &str,
        script: &Path,
        log: &Path,
        timeout_s: u64,
    ) -> Result<Run> {
        let timeout = Duration::from_secs(timeout_s);
        let left = self.budget_left();
        if left == Some(Duration::ZERO) {
            return Ok(Run::Budget);
        }
        let (limit, by_budget) = match left {
            Some(left) if left < timeout => (left, true),
            _ => (timeout, false),
        };
        let out = File::create(log).with_context(|| format!("creating {}", log.display()))?;
        let err = out
            .try_clone()
            .with_context(|| format!("opening {}", log.display()))?;
        if !script.is_file() {
            append(
                log,
                &format!(
                    "gate run-list: {} does not exist\n",
                    slashed_display(script)
                ),
            )?;
            return Ok(Run::NotStarted);
        }
        let mut cmd = Command::new(self.shell);
        cmd.arg(slashed_display(script))
            .stdin(Stdio::null())
            .stdout(out)
            .stderr(err);
        if let Some(cwd) = self.cwd {
            cmd.current_dir(cwd);
        }
        let poll = || {
            self.heartbeat();
            stop::requested()
        };
        match launch(self.dir, launch_id, &mut cmd, limit, &poll) {
            Err(e) => {
                append(log, &format!("gate run-list: {e:#}\n"))?;
                Ok(Run::NotStarted)
            }
            Ok(launched) => Ok(match launched.ended {
                Some(Ended::Stopped) => Run::Stopped,
                Some(Ended::Timeout) if by_budget => Run::Budget,
                _ => Run::Done(launched),
            }),
        }
    }

    /// Whether `log` matches one of the list's transient patterns or one of
    /// `entry`'s own.
    fn is_transient(&self, entry: &ListEntry, log: &Path) -> Result<bool> {
        let own = entry.transient_regexes()?;
        if self.transient.is_empty() && own.is_empty() {
            return Ok(false);
        }
        let text = String::from_utf8_lossy(&read_or_empty(log)).into_owned();
        Ok(self
            .transient
            .iter()
            .chain(own.iter())
            .any(|re| re.is_match(&text)))
    }

    /// Removes each of the entry's locks whose holder is dead, as `gate
    /// reap --lock` does.
    fn clear_locks(&self, entry: &ListEntry) -> Result<()> {
        for lock in &entry.locks {
            let given = Path::new(lock);
            clear_lock(&resolve_at(self.root, given), given)?;
        }
        Ok(())
    }

    /// Holds the repository's build lock, or the reason the command is not
    /// run: the lock wait or the budget passed, or a stop was asked for.
    fn build_lock(&self) -> Result<std::result::Result<File, NotRunReason>> {
        let path = crate::flow::tracking::runs_root(self.root)?.join(BUILD_LOCK);
        let file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(&path)
            .with_context(|| format!("opening {}", path.display()))?;
        let waiting = Instant::now();
        loop {
            match file.try_lock() {
                Ok(()) => return Ok(Ok(file)),
                Err(fs::TryLockError::WouldBlock) => {}
                Err(fs::TryLockError::Error(e)) => {
                    return Err(e).with_context(|| format!("locking {}", path.display()));
                }
            }
            if stop::requested() {
                return Ok(Err(NotRunReason::Stopped));
            }
            if self
                .opts
                .lock_wait_s
                .is_some_and(|wait| waiting.elapsed() >= Duration::from_secs(wait))
            {
                return Ok(Err(NotRunReason::Lock));
            }
            if self.budget_left() == Some(Duration::ZERO) {
                return Ok(Err(NotRunReason::Budget));
            }
            self.heartbeat();
            std::thread::sleep(LOCK_POLL);
        }
    }

    /// The digest of each file that differs from `HEAD` or is untracked,
    /// keyed by its repo-relative path; empty when git cannot say.
    fn dirty_files(&self) -> DirtyFiles {
        dirty_listing(self.at())
            .map(|(_, files)| files)
            .unwrap_or_default()
    }

    /// Where the scripts run, and so the tree their outcome describes.
    fn at(&self) -> &Path {
        self.cwd.unwrap_or(self.root)
    }

    /// Writes `blocks.txt`, `result.json` and `progress.json` for `result`
    /// as it stands. The progress feed is best effort: a reader holding it
    /// open never fails the run.
    fn record(&self, result: &RunListResult) -> Result<()> {
        write_file(&self.dir.join(BLOCKS), blocks(result).as_bytes())?;
        result.write(self.dir)?;
        let mut progress = self.progress.borrow_mut();
        progress.state = result.state;
        progress.write();
        Ok(())
    }

    fn set_phase(&self, phase: Phase, log: &Path) {
        self.progress.borrow_mut().phase(phase, log);
    }

    /// Rewrites `progress.json` when the last write is a heartbeat old.
    fn heartbeat(&self) {
        self.progress.borrow_mut().heartbeat();
    }
}

/// How often a running command's progress is rewritten while nothing else
/// changes.
const HEARTBEAT: Duration = Duration::from_secs(5);
const PROGRESS: &str = "progress.json";

/// What the running command is doing.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Phase {
    /// Waiting for the build lock.
    Lock,
    Run,
    /// The transient retry.
    Retry,
    Rerun,
    /// The fix form, and the run after it.
    Fix,
}

impl Phase {
    fn as_str(self) -> &'static str {
        match self {
            Phase::Lock => "lock",
            Phase::Run => "run",
            Phase::Retry => "retry",
            Phase::Rerun => "rerun",
            Phase::Fix => "fix",
        }
    }
}

struct ProgressRow {
    id: String,
    tier: String,
    /// None until the command ends.
    ended: Option<Outcome>,
    running: bool,
    duration_s: Option<u64>,
    expected_s: Option<u64>,
    credited_from: Option<String>,
}

struct Current {
    index: usize,
    command: String,
    tier: String,
    phase: Phase,
    started_at: String,
    started: Instant,
    timeout_s: u64,
    expected_s: Option<u64>,
    log: String,
}

/// `progress.json`, the feed a display polls while the run goes.
struct Progress {
    path: PathBuf,
    run_dir: String,
    pid: u32,
    started_at: String,
    started: Instant,
    budget_s: Option<u64>,
    state: RunState,
    rows: Vec<ProgressRow>,
    current: Option<Current>,
    last_write: Instant,
}

impl Progress {
    fn new(dir: &Path, entries: &[ListEntry], budget_s: Option<u64>) -> Self {
        Progress {
            path: dir.join(PROGRESS),
            run_dir: slashed_display(dir),
            pid: std::process::id(),
            started_at: crate::time::now_rfc3339(),
            started: Instant::now(),
            budget_s,
            state: RunState::Running,
            rows: entries
                .iter()
                .map(|e| ProgressRow {
                    id: e.id.clone(),
                    tier: e.tier().to_string(),
                    ended: None,
                    running: false,
                    duration_s: None,
                    expected_s: e.expected_s,
                    credited_from: None,
                })
                .collect(),
            current: None,
            last_write: Instant::now(),
        }
    }

    fn begin(&mut self, index: usize, entry: &ListEntry, phase: Phase, log: &Path) {
        self.rows[index].running = true;
        self.current = Some(Current {
            index,
            command: entry.command.clone(),
            tier: entry.tier().to_string(),
            phase,
            started_at: crate::time::now_rfc3339(),
            started: Instant::now(),
            timeout_s: entry.timeout_s,
            expected_s: entry.expected_s,
            log: slashed_display(log),
        });
        self.write();
    }

    fn phase(&mut self, phase: Phase, log: &Path) {
        if let Some(current) = &mut self.current {
            current.phase = phase;
            current.log = slashed_display(log);
        }
        self.write();
    }

    /// Marks a command ended; the caller's record writes the file.
    fn end(&mut self, index: usize, result: &CommandResult) {
        let row = &mut self.rows[index];
        row.running = false;
        row.ended = Some(result.outcome);
        row.duration_s = Some(result.duration_s);
        row.credited_from.clone_from(&result.credited_from);
        if self.current.as_ref().is_some_and(|c| c.index == index) {
            self.current = None;
        }
    }

    fn heartbeat(&mut self) {
        if self.last_write.elapsed() >= HEARTBEAT {
            self.write();
        }
    }

    fn write(&mut self) {
        self.last_write = Instant::now();
        if let Ok(text) = serde_json::to_string_pretty(&self.to_json()) {
            let _ = crate::io::atomic_write(&self.path, format!("{text}\n").as_bytes());
        }
    }

    fn to_json(&self) -> Value {
        let mut counts = Map::new();
        for outcome in Outcome::ALL {
            let n = self
                .rows
                .iter()
                .filter(|r| r.ended == Some(outcome))
                .count();
            counts.insert(outcome.as_str().into(), json!(n));
        }
        let finished = self.rows.iter().filter(|r| r.ended.is_some()).count();
        counts.insert("pending".into(), json!(self.rows.len() - finished));
        let commands: Vec<Value> = self
            .rows
            .iter()
            .map(|r| {
                let state = match (r.ended, r.running) {
                    (Some(outcome), _) => outcome.as_str(),
                    (None, true) => "running",
                    (None, false) => "pending",
                };
                json!({
                    "id": r.id,
                    "tier": r.tier,
                    "state": state,
                    "duration_s": r.duration_s,
                    "expected_s": r.expected_s,
                    "credited_from": r.credited_from,
                })
            })
            .collect();
        let current = self.current.as_ref().map(|c| {
            let elapsed_s = c.started.elapsed().as_secs();
            json!({
                "id": self.rows[c.index].id,
                "command": c.command,
                "tier": c.tier,
                "phase": c.phase.as_str(),
                "started_at": c.started_at,
                "elapsed_s": elapsed_s,
                "timeout_s": c.timeout_s,
                "expected_s": c.expected_s,
                "overrun": c.expected_s.is_some_and(|expected| overrun(elapsed_s, expected)),
                "log": c.log,
            })
        });
        json!({
            "schema": 1,
            "kind": "gate-run-list",
            "state": self.state.as_str(),
            "pid": self.pid,
            "updated_at": crate::time::now_rfc3339(),
            "started_at": self.started_at,
            "run_dir": self.run_dir,
            "elapsed_s": self.started.elapsed().as_secs(),
            "budget_s": self.budget_s,
            "total": self.rows.len(),
            "finished": finished,
            "counts": counts,
            "current": current,
            "commands": commands,
        })
    }
}

/// A command has overrun once it has run more than half again as long as
/// expected.
fn overrun(elapsed_s: u64, expected_s: u64) -> bool {
    u128::from(elapsed_s) * 2 > u128::from(expected_s) * 3
}

/// The paths whose state differs between two `dirty_files` listings.
fn changed(before: &DirtyFiles, after: &DirtyFiles) -> Vec<String> {
    let mut paths: BTreeSet<String> = after
        .iter()
        .filter(|(path, digest)| before.get(*path) != Some(digest))
        .map(|(path, _)| path.clone())
        .collect();
    paths.extend(before.keys().filter(|p| !after.contains_key(*p)).cloned());
    paths.into_iter().collect()
}

fn sorted(ids: Vec<String>) -> Vec<String> {
    ids.into_iter()
        .collect::<BTreeSet<_>>()
        .into_iter()
        .collect()
}

/// `blocks.txt`: a pass line for each `pass` or `fixed` command, a block for
/// each other outcome that ran, a `skip:` line holding a placeholder's place,
/// and one `not_run:` line naming every command not run; a cleanup or setup
/// entry writes nothing.
fn blocks(result: &RunListResult) -> String {
    let mut entries: Vec<String> = Vec::new();
    let mut not_run: Vec<&str> = Vec::new();
    for c in result
        .commands
        .iter()
        .filter(|c| c.tier != CLEANUP_TIER && c.tier != SETUP_TIER)
    {
        let summary = if c.summary.is_empty() {
            "none"
        } else {
            c.summary.as_str()
        };
        let log = c.log.as_deref().unwrap_or("");
        let retried = c.retried.map_or_else(String::new, |retry| {
            format!(" | retried: {}", retry.as_str())
        });
        match c.outcome {
            Outcome::NotRun if c.reason == Some(NotRunReason::Skip) => {
                entries.push(format!("skip: {}\n", c.command));
            }
            Outcome::NotRun => not_run.push(&c.command),
            Outcome::Pass | Outcome::Fixed => entries.push(format!(
                "outcome: pass | command: {} | duration: {} | summary: {summary} | log: {log}{retried}\n",
                c.command, c.duration_s
            )),
            Outcome::Flaky | Outcome::Fail | Outcome::Timeout => {
                let exit = c.exit.map_or_else(|| "none".to_string(), |e| e.to_string());
                let mut block = format!(
                    "command: {}\noutcome: {}\nexit: {exit}\nduration_s: {}\nlog: {log}\nsummary: {summary}\n",
                    c.command,
                    c.outcome.as_str(),
                    c.duration_s
                );
                if !c.failed_ids.is_empty() {
                    let shown: Vec<&str> = c
                        .failed_ids
                        .iter()
                        .take(BLOCK_IDS)
                        .map(String::as_str)
                        .collect();
                    let more = c.failed_ids.len().saturating_sub(BLOCK_IDS);
                    let more = if more > 0 {
                        format!(" (+{more} more)")
                    } else {
                        String::new()
                    };
                    block.push_str(&format!("failed_ids: {}{more}\n", shown.join(" ")));
                }
                if let Some(retry) = c.retried {
                    block.push_str(&format!("retried: {}\n", retry.as_str()));
                }
                if let Some(reason) = c.reason {
                    block.push_str(&format!("cut: {}\n", reason.as_str()));
                }
                if let Some(rerun) = &c.rerun {
                    let ended = match (&rerun.skipped, rerun.exit) {
                        (Some(skipped), _) => format!(
                            "skipped: {skipped}, estimate {}s",
                            rerun
                                .estimate_s
                                .map_or_else(|| "none".to_string(), |s| s.to_string())
                        ),
                        (None, exit) => format!(
                            "exit {}; {}",
                            exit.map_or_else(|| "none".to_string(), |e| e.to_string()),
                            if rerun.summary.is_empty() {
                                "none"
                            } else {
                                rerun.summary.as_str()
                            }
                        ),
                    };
                    block.push_str(&format!("rerun: {} → {ended}\n", rerun.command));
                }
                if matches!(c.outcome, Outcome::Fail | Outcome::Timeout) {
                    block.push_str("tail:\n");
                    block.push_str(&c.tail);
                    if !c.tail.is_empty() && !c.tail.ends_with('\n') {
                        block.push('\n');
                    }
                }
                entries.push(block);
            }
        }
    }
    let mut text = entries.join("\n");
    if !not_run.is_empty() {
        if !text.is_empty() {
            text.push('\n');
        }
        text.push_str(&format!("not_run: {}\n", not_run.join("; ")));
    }
    text
}

fn read_or_empty(path: &Path) -> Vec<u8> {
    fs::read(path).unwrap_or_default()
}

fn write_file(path: &Path, bytes: &[u8]) -> Result<()> {
    crate::io::atomic_write(path, bytes).with_context(|| format!("writing {}", path.display()))
}

fn append(path: &Path, text: &str) -> Result<()> {
    use std::io::Write;
    let mut file = OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .with_context(|| format!("opening {}", path.display()))?;
    file.write_all(text.as_bytes())
        .with_context(|| format!("writing {}", path.display()))
}

/// Moves an attempt's log aside before the next attempt writes `log` again.
fn keep_log(log: &Path, kept: &Path) -> Result<()> {
    match fs::rename(log, kept) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Err(e).with_context(|| format!("moving {}", log.display()))
        }
        _ => Ok(()),
    }
}

/// The fully qualified names the entry's TRX report gives as it stands.
fn qualified_names(entry: &ListEntry) -> Option<Qualified> {
    let report = entry.report.as_ref()?;
    if report.format != ReportFormat::Trx {
        return None;
    }
    read_qualified(entry.runner.as_deref()?, &report.path)
}

/// Writes the fully qualified names of the `passed` and `failed` ids beside
/// their id files, and the assemblies the reports ran beside `log`, when the
/// reports cover every assembly the log names. The failed names are written
/// only when every failed id has one, so a failure only the log named leaves
/// a reader unable to clear any check of the run.
fn write_qualified(
    log: &Path,
    qualified: Option<&Qualified>,
    failed: &[String],
    passed: &[String],
) -> Result<()> {
    write_qualified_beside(log, &read_or_empty(log), qualified, failed, passed)
}

/// [`write_qualified`] beside `log`, judging whether the reports cover the
/// run by `ran`, the log the run wrote: a wrapper's inner runner writes no
/// log of its own, so its names are judged by the wrapper's.
fn write_qualified_beside(
    log: &Path,
    ran: &[u8],
    qualified: Option<&Qualified>,
    failed: &[String],
    passed: &[String],
) -> Result<()> {
    let Some(qualified) = qualified.filter(|names| reports_cover_log(names, ran)) else {
        return Ok(());
    };
    let lines = |names: BTreeSet<String>| -> String {
        names.into_iter().map(|name| format!("{name}\n")).collect()
    };
    let names_of = |ids: &[String]| -> BTreeSet<String> {
        ids.iter()
            .filter_map(|id| qualified.by_id.get(id))
            .flatten()
            .cloned()
            .collect()
    };
    let passed_names = lines(names_of(passed));
    write_file(
        &qualified_path(&id_path(log, IdFile::Passed)),
        passed_names.as_bytes(),
    )?;
    if failed.iter().all(|id| qualified.by_id.contains_key(id)) {
        let failed_names = lines(names_of(failed));
        write_file(
            &qualified_path(&id_path(log, IdFile::Failed)),
            failed_names.as_bytes(),
        )?;
    }
    let assemblies = qualified
        .storages
        .iter()
        .map(|storage| assembly_name(storage))
        .collect();
    write_file(&assemblies_path(log), lines(assemblies).as_bytes())
}

/// How far a report's modified time may fall before the attempt's start and
/// still count as written by it: a file system stamps a write with a clock
/// coarser than the one the start is read from.
const REPORT_CLOCK_SLACK: Duration = Duration::from_millis(100);

/// The ids each inner runner of the wrapper `entry` gives from its report,
/// read only when every file the report names under `base` was modified at
/// or after `since`, with a .NET runner's fully qualified names. A runner
/// with no report format, no such file, an older one, or a report that
/// cannot be read gives none, so its ids are the log's and it proves nothing.
fn inner_ids(entry: &ListEntry, base: &Path, since: SystemTime) -> BTreeMap<String, InnerFound> {
    let since = since.checked_sub(REPORT_CLOCK_SLACK).unwrap_or(since);
    let root = slashed_display(base);
    let mut found = BTreeMap::new();
    for inner in &entry.runners {
        let Some(format) = inner.format else {
            continue;
        };
        let files = report_files(base, &inner.report);
        let fresh = |file: &PathBuf| {
            fs::metadata(file)
                .and_then(|meta| meta.modified())
                .is_ok_and(|modified| modified >= since)
        };
        if files.is_empty() || !files.iter().all(fresh) {
            continue;
        }
        let mut failed = BTreeSet::new();
        let mut passed = BTreeSet::new();
        let read = files.iter().try_for_each(|file| {
            let ids = read_report_ids(&inner.runner, file, format, Some(&root))
                .ok()
                .flatten()?;
            failed.extend(ids.failed);
            passed.extend(ids.passed);
            Some(())
        });
        if read.is_none() {
            continue;
        }
        let qualified = files
            .iter()
            .try_fold(Qualified::default(), |mut all, file| {
                let names = read_qualified(&inner.runner, file)?;
                for (id, found) in names.by_id {
                    all.by_id.entry(id).or_default().extend(found);
                }
                all.storages.extend(names.storages);
                Some(all)
            });
        found.insert(
            inner.runner.clone(),
            InnerFound {
                ids: ReportIds {
                    passed: passed.difference(&failed).cloned().collect(),
                    failed: failed.into_iter().collect(),
                },
                qualified,
            },
        );
    }
    found
}

/// The files `report`, a path or a glob relative to `base`, names, in path
/// order. A glob matches `/`-separated paths below its literal leading
/// directories, `*` never crossing a `/`.
fn report_files(base: &Path, report: &str) -> Vec<PathBuf> {
    let report = report.replace('\\', "/");
    let report = report.trim_start_matches("./");
    let is_glob = |part: &str| part.contains(['*', '?', '[', '{']);
    if !is_glob(report) {
        let path = base.join(report);
        return if path.exists() {
            vec![path]
        } else {
            Vec::new()
        };
    }
    let Ok(glob) = GlobBuilder::new(report).literal_separator(true).build() else {
        return Vec::new();
    };
    let matcher = glob.compile_matcher();
    let parts: Vec<&str> = report.split('/').collect();
    let literal = parts.iter().take_while(|part| !is_glob(part)).count();
    let prefix = parts[..literal].join("/");
    let depth = if report.contains("**") {
        usize::MAX
    } else {
        parts.len() - literal
    };
    let mut files = Vec::new();
    let mut pending = vec![(base.join(&prefix), prefix, 0usize)];
    while let Some((dir, rel, level)) = pending.pop() {
        let Ok(read) = fs::read_dir(&dir) else {
            continue;
        };
        for item in read.flatten() {
            let Some(name) = item.file_name().to_str().map(str::to_string) else {
                continue;
            };
            let rel = if rel.is_empty() {
                name
            } else {
                format!("{rel}/{name}")
            };
            let path = item.path();
            let Ok(kind) = item.file_type() else {
                continue;
            };
            if kind.is_dir() && level + 1 < depth {
                pending.push((path.clone(), rel.clone(), level + 1));
            }
            if kind.is_file() && matcher.is_match(&rel) {
                files.push(path);
            }
        }
    }
    files.sort();
    files
}

/// Writes each inner runner's ids beside `<dir>/<id>.<runner>.log`: its
/// failed ids still among the command's `failed`, and as passed its own
/// passes and every failure a rerun recovered. A .NET runner's fully
/// qualified names and assemblies go beside them under `write_qualified`'s
/// rules, judged against the wrapper's log `<dir>/<id>.log`.
fn write_inner_ids(
    dir: &Path,
    id: &str,
    inner: &BTreeMap<String, InnerFound>,
    failed: &[String],
) -> Result<()> {
    let ran = read_or_empty(&log_path(dir, id));
    for (runner, found) in inner {
        let ids = &found.ids;
        let (still, recovered): (Vec<String>, Vec<String>) =
            ids.failed.iter().cloned().partition(|f| failed.contains(f));
        let still = sorted(still);
        let passed = sorted([ids.passed.clone(), recovered].concat());
        let log = runner_log_path(dir, id, runner);
        write_ids(&log, IdFile::Failed, &still)?;
        write_ids(&log, IdFile::Passed, &passed)?;
        write_qualified_beside(&log, &ran, found.qualified.as_ref(), &still, &passed)?;
    }
    Ok(())
}

/// What stands in for an entry's own report directory in a rerun's key.
const OWN_REPORT: &str = "{own_report}";

/// The key two entries' filled reruns are compared by: `filled`, with the
/// entry's own TRX report directory, which the list writes into its rerun,
/// replaced by one token, so two entries rerunning the same tests share one
/// rerun. The directory is matched as the list spells it, with either
/// separator, and as quoted inside single quotes.
fn rerun_key(entry: &ListEntry, filled: &str) -> String {
    let Some(path) = entry
        .report
        .as_ref()
        .filter(|report| report.format == ReportFormat::Trx)
        .and_then(|report| report.path.to_str())
    else {
        return filled.to_string();
    };
    let mut key = filled.to_string();
    for form in [path.replace('\\', "/"), path.replace('/', "\\")] {
        let quoted = form.replace('\'', r"'\''");
        if quoted != form {
            key = key.replace(&quoted, OWN_REPORT);
        }
        key = key.replace(&form, OWN_REPORT);
    }
    key
}

/// Moves the report at `path` aside to `<path>.first`, replacing what an
/// earlier rerun left there.
fn set_report_aside(path: &Path) -> Result<()> {
    let kept = aside_path(path);
    remove_report(&kept)?;
    keep_log(path, &kept)
}

/// `<path>.first`, where a rerun sets the report at `path` aside.
fn aside_path(path: &Path) -> PathBuf {
    let mut kept = path.to_path_buf().into_os_string();
    kept.push(".first");
    PathBuf::from(kept)
}

/// Copies the report file or directory at `from` to `to`; nothing when
/// `from` does not exist.
fn copy_report(from: &Path, to: &Path) -> Result<()> {
    if from.is_dir() {
        fs::create_dir_all(to).with_context(|| format!("creating {}", to.display()))?;
        let entries = fs::read_dir(from).with_context(|| format!("reading {}", from.display()))?;
        for item in entries {
            let item = item.with_context(|| format!("reading {}", from.display()))?;
            copy_report(&item.path(), &to.join(item.file_name()))?;
        }
        return Ok(());
    }
    copy_if_present(from, to).map(|_| ())
}

/// Removes a report file, or a report directory with everything in it.
fn remove_report(path: &Path) -> Result<()> {
    if path.is_dir() {
        return fs::remove_dir_all(path).with_context(|| format!("removing {}", path.display()));
    }
    remove_if_present(path)
}

/// Whether a rerun that exited `code` shows the `failed` ids flaky: each of
/// them among the rerun's passed ids, or, when the rerun yields no id at all,
/// its summary counting a pass.
fn rerun_is_flaky(code: i64, failed: &[String], rerun: &LogFacts) -> bool {
    if code != 0 {
        return false;
    }
    if rerun.passed.is_empty() && rerun.failed.is_empty() {
        return rerun.passed_any;
    }
    failed.iter().all(|id| rerun.passed.contains(id))
}

fn remove_if_present(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Err(e).with_context(|| format!("removing {}", path.display()))
        }
        _ => Ok(()),
    }
}

/// Whether the runner was asked to stop, so the command it runs is ended
/// rather than left running when it exits.
mod stop {
    use std::sync::atomic::{AtomicBool, Ordering};

    static STOP: AtomicBool = AtomicBool::new(false);

    pub(super) fn requested() -> bool {
        STOP.load(Ordering::Relaxed)
    }

    #[cfg(unix)]
    pub(super) fn install() {
        extern "C" fn on_signal(_: libc::c_int) {
            STOP.store(true, Ordering::Relaxed);
        }
        let handler = on_signal as extern "C" fn(libc::c_int) as libc::sighandler_t;
        for signal in [libc::SIGTERM, libc::SIGINT, libc::SIGHUP] {
            // SAFETY: the handler only stores to an atomic, which is
            // async-signal-safe.
            unsafe { libc::signal(signal, handler) };
        }
    }

    #[cfg(not(unix))]
    pub(super) fn install() {}
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{env_lock, git, with_git_dir};

    #[test]
    fn changed_names_new_altered_and_cleaned_files() {
        let map = |pairs: &[(&str, Option<&[u8]>)]| -> BTreeMap<String, Option<Vec<u8>>> {
            pairs
                .iter()
                .map(|(p, d)| ((*p).to_string(), d.map(<[u8]>::to_vec)))
                .collect()
        };
        let before = map(&[("a", Some(b"1")), ("b", Some(b"2")), ("c", Some(b"3"))]);
        let after = map(&[("a", Some(b"1")), ("b", Some(b"9")), ("d", Some(b"4"))]);
        assert_eq!(changed(&before, &after), ["b", "c", "d"]);
    }

    /// Runs a list of `echo ran >> count.txt`, a check `c2` whose fix
    /// script is `fix`, then `echo ran >> count.txt` again, all in one tier,
    /// and returns the result with how many times the echo ran.
    fn run_around_a_fix(fix: &str) -> (RunListResult, usize) {
        let root = tempfile::tempdir().unwrap();
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join(super::super::run_dir::LIST),
            "[[command]]\nid = \"c1\"\ncommand = \"echo ran >> count.txt\"\n\n\
             [[command]]\nid = \"c2\"\ncommand = \"check\"\nfix = \"fix\"\n\n\
             [[command]]\nid = \"c3\"\ncommand = \"echo ran >> count.txt\"\n",
        )
        .unwrap();
        for (name, text) in [
            ("c1.sh", "echo ran >> count.txt\n"),
            ("c2.sh", "grep -q fixed state.txt\n"),
            ("c2.fix.sh", fix),
            ("c3.sh", "echo ran >> count.txt\n"),
        ] {
            fs::write(dir.path().join(name), text).unwrap();
        }
        let opts = RunListOpts {
            cwd: Some(root.path().to_path_buf()),
            ..RunListOpts::default()
        };
        let result = run_list(dir.path(), &opts).unwrap();
        let ran = fs::read_to_string(root.path().join("count.txt")).unwrap();
        (result, ran.lines().count())
    }

    #[test]
    fn an_identical_entry_after_a_fix_runs_again() {
        let (result, ran) = run_around_a_fix("echo fixed > state.txt\n");
        assert_eq!(result.commands[1].outcome, Outcome::Fixed);
        assert_eq!(ran, 2, "the entry after the fix runs on the fixed tree");
        assert_eq!(result.commands[2].outcome, Outcome::Pass);

        // A fix that ran and left its check failing may still have changed
        // the tree, so it voids reuse too.
        let (result, ran) = run_around_a_fix("echo tried > state.txt\n");
        assert_eq!(result.commands[1].outcome, Outcome::Fail);
        assert_eq!(ran, 2, "the entry after a failed fix runs again");
        assert_eq!(result.commands[2].outcome, Outcome::Pass);
    }

    /// Runs a failing cheap-tier `c1`, marked `continue_on_fail` when
    /// `routed`, then a suite-tier `c2` that passes.
    fn cheap_failure_then_suite(routed: bool) -> RunListResult {
        let root = tempfile::tempdir().unwrap();
        let dir = tempfile::tempdir().unwrap();
        fs::write(
            dir.path().join(super::super::run_dir::LIST),
            format!(
                "[[command]]\nid = \"c1\"\ncommand = \"lint\"\ntier = \"cheap\"\n\
                 continue_on_fail = {routed}\n\n\
                 [[command]]\nid = \"c2\"\ncommand = \"suite\"\ntier = \"suite\"\n"
            ),
        )
        .unwrap();
        fs::write(dir.path().join("c1.sh"), "exit 1\n").unwrap();
        fs::write(dir.path().join("c2.sh"), "exit 0\n").unwrap();
        let opts = RunListOpts {
            cwd: Some(root.path().to_path_buf()),
            ..RunListOpts::default()
        };
        run_list(dir.path(), &opts).unwrap()
    }

    #[test]
    fn a_continue_on_fail_entry_fails_without_stopping_later_tiers() {
        let stopped = cheap_failure_then_suite(false);
        assert_eq!(stopped.commands[0].outcome, Outcome::Fail);
        assert_eq!(stopped.commands[1].reason, Some(NotRunReason::Tier));
        assert_eq!(stopped.stopped_after_tier.as_deref(), Some("cheap"));

        let routed = cheap_failure_then_suite(true);
        assert_eq!(routed.commands[0].outcome, Outcome::Fail);
        assert_eq!(routed.commands[1].outcome, Outcome::Pass);
        assert_eq!(routed.stopped_after_tier, None);
        assert!(!routed.passed(), "the recorded failure still fails the run");
    }

    #[test]
    fn the_tree_digest_leaves_out_the_run_and_the_flow_stores() {
        let run = &["runs/gate-A-1-1".to_string(), "runs/gate-A-1-2".to_string()];
        for path in [
            "runs/gate-A-1-2/c1.log",
            "runs/gate-A-1-1/result.json",
            ".claude/flows/x/tasks.toml",
            ".claude/backlog.toml.sha256",
            ".implement-runs/build.lock",
            "docs/flows/x/notes/a.md",
        ] {
            assert!(excluded(path, run), "{path}");
        }
        for path in [
            "src/a.rs",
            "runs/gate-A-1-10/result.json",
            ".claude/gates.toml",
        ] {
            assert!(!excluded(path, run), "{path}");
        }
    }

    /// A repository whose one commit holds `f.txt` with `content`.
    fn committed_repo(content: &str) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let at = dir.path();
        git(at, &["init", "-q"]);
        git(at, &["config", "user.name", "t"]);
        git(at, &["config", "user.email", "t@t"]);
        git(at, &["config", "core.autocrlf", "false"]);
        fs::write(at.join("f.txt"), content).unwrap();
        git(at, &["add", "f.txt"]);
        git(at, &["commit", "-q", "-m", "base"]);
        dir
    }

    #[test]
    fn the_tree_digest_sees_staged_content() {
        let dir = committed_repo("base\n");
        let at = dir.path();
        let clean = tree_digest(at, &[]).expect("a digest");
        fs::write(at.join("f.txt"), "one\n").unwrap();
        git(at, &["add", "f.txt"]);
        let one = tree_digest(at, &[]).expect("a digest");
        fs::write(at.join("f.txt"), "two\n").unwrap();
        git(at, &["add", "f.txt"]);
        let two = tree_digest(at, &[]).expect("a digest");
        assert_ne!(clean, one);
        assert_ne!(one, two);
    }

    #[test]
    fn the_tree_digest_ignores_an_exported_git_dir() {
        let _lock = env_lock();
        let dir = committed_repo("base\n");
        let other = committed_repo("other\n");
        let own = tree_digest(dir.path(), &[]).expect("a digest");
        let exported = with_git_dir(&other.path().join(".git"), || tree_digest(dir.path(), &[]));
        assert_eq!(exported, Some(own));
    }

    #[test]
    fn the_content_digest_is_the_same_before_and_after_a_commit() {
        let dir = committed_repo("base\n");
        let at = dir.path();
        let digest = || content_digest(at).expect("a digest");
        let base = digest();
        fs::write(at.join("f.txt"), "one\n").unwrap();
        fs::write(at.join("new \"file\".txt"), "new\n").unwrap();
        let edited = digest();
        assert_ne!(base, edited);

        git(at, &["add", "-A"]);
        assert_eq!(digest(), edited, "staged");
        git(at, &["commit", "-q", "-m", "next"]);
        assert_eq!(digest(), edited, "committed");

        fs::write(at.join("f.txt"), "two\n").unwrap();
        assert_ne!(digest(), edited, "edited again");
        // The index holds `two` while the working tree is back to `one`.
        git(at, &["add", "f.txt"]);
        fs::write(at.join("f.txt"), "one\n").unwrap();
        assert_eq!(digest(), edited, "the working tree counts, not the index");
    }

    #[test]
    fn the_content_digest_sees_a_deletion_and_no_flow_store() {
        let dir = committed_repo("base\n");
        let at = dir.path();
        let digest = || content_digest(at).expect("a digest");
        let base = digest();
        for store in [".claude/flows/x/tasks.toml", "docs/flows/x/notes/a.md"] {
            crate::test_support::write(at, store, b"x = 1\n");
        }
        assert_eq!(digest(), base, "uncommitted flow files");
        git(at, &["add", "-A"]);
        git(at, &["commit", "-q", "-m", "stores"]);
        assert_eq!(digest(), base, "committed flow files");

        fs::remove_file(at.join("f.txt")).unwrap();
        let gone = digest();
        assert_ne!(gone, base);
        git(at, &["add", "-A"]);
        git(at, &["commit", "-q", "-m", "gone"]);
        assert_eq!(digest(), gone);
    }

    #[test]
    fn the_content_digest_takes_ids_as_git_stores_them() {
        let dir = committed_repo("base\n");
        let at = dir.path();
        fs::write(at.join(".gitattributes"), "*.txt text eol=lf\n").unwrap();
        let clean = content_digest(at).expect("a digest");
        fs::write(at.join("f.txt"), "base\r\n").unwrap();
        assert_eq!(content_digest(at), Some(clean));
    }

    #[test]
    fn the_content_digest_reads_a_nested_repository() {
        let dir = committed_repo("base\n");
        let at = dir.path();
        let nested = at.join("nested");
        fs::create_dir(&nested).unwrap();
        git(&nested, &["init", "-q"]);
        fs::write(nested.join("a.txt"), "one\n").unwrap();
        let one = content_digest(at).expect("a digest");
        fs::write(nested.join("a.txt"), "two\n").unwrap();
        assert_ne!(content_digest(at).expect("a digest"), one);
    }

    #[cfg(unix)]
    #[test]
    fn the_content_digest_takes_a_link_and_not_what_it_points_at() {
        let dir = committed_repo("base\n");
        let at = dir.path();
        std::os::unix::fs::symlink("absent", at.join("link")).unwrap();
        let loose = content_digest(at).expect("a digest");
        git(at, &["add", "-A"]);
        git(at, &["commit", "-q", "-m", "link"]);
        assert_eq!(content_digest(at), Some(loose));
    }

    #[cfg(unix)]
    #[test]
    fn the_content_digest_counts_an_unreadable_file_by_its_path() {
        use std::os::unix::fs::PermissionsExt;

        let dir = committed_repo("base\n");
        let at = dir.path();
        let without = content_digest(at);
        let locked = at.join("locked.txt");
        fs::write(&locked, "one\n").unwrap();
        let readable = content_digest(at);
        fs::set_permissions(&locked, fs::Permissions::from_mode(0o000)).unwrap();
        if fs::File::open(&locked).is_ok() {
            return;
        }
        let unreadable = content_digest(at);
        assert!(unreadable.is_some());
        assert_eq!(content_digest(at), unreadable);
        assert_ne!(unreadable, without);
        assert_ne!(unreadable, readable);
    }

    #[test]
    fn a_directory_outside_any_repository_has_no_content_digest() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(content_digest(dir.path()), None);
    }

    #[test]
    fn a_command_overruns_past_half_again_its_expected_time() {
        assert!(!overrun(15, 10));
        assert!(overrun(16, 10));
        assert!(!overrun(0, 0));
    }

    /// A TRX report of `results`, each a test name and its outcome.
    fn trx(results: &[(&str, &str)]) -> String {
        let rows: String = results
            .iter()
            .map(|(name, outcome)| {
                format!("<UnitTestResult testName=\"{name}\" outcome=\"{outcome}\"/>")
            })
            .collect();
        format!("<TestRun><Results>{rows}</Results></TestRun>")
    }

    #[test]
    fn an_mtp_exit_8_project_without_the_failed_ids_leaves_the_rerun_flaky() {
        // A solution rerun: one project reruns the failed tests, the other
        // selects none, exits 8 and is ignored, and writes an empty report.
        let dir = tempfile::tempdir().unwrap();
        let reports = dir.path().join("c1.reports");
        fs::create_dir(&reports).unwrap();
        let ran = trx(&[
            ("Ns.Calc.Adds(a: 1)", "Passed"),
            ("Ns.Net.Fetches", "Passed"),
        ]);
        fs::write(reports.join("App.Tests.trx"), ran).unwrap();
        fs::write(reports.join("Other.Tests.trx"), trx(&[])).unwrap();
        let ids = read_report_ids("mtp", &reports, ReportFormat::Trx, None)
            .unwrap()
            .expect("an mtp report maps");
        let rerun = LogFacts {
            passed: ids.passed,
            failed: ids.failed,
            ..LogFacts::default()
        };
        let failed = ["Ns.Calc.Adds(a: 1)".to_string(), "Ns.Net.Fetches".into()];

        assert!(rerun_is_flaky(0, &failed, &rerun));
        assert!(!rerun_is_flaky(8, &failed, &rerun), "an unignored 8 fails");
        let more = [failed[0].clone(), "Ns.Parser.Rejects".into()];
        assert!(
            !rerun_is_flaky(0, &more, &rerun),
            "a failed id the rerun did not pass is no flake"
        );
        let id_less = LogFacts {
            passed_any: true,
            ..LogFacts::default()
        };
        assert!(
            rerun_is_flaky(0, &more, &id_less),
            "no ids: the summary judges"
        );
        assert!(!rerun_is_flaky(0, &more, &LogFacts::default()));
    }

    #[test]
    fn wrapper_runners_write_ids_per_runner_from_reports_written_by_the_attempt() {
        let base = tempfile::tempdir().unwrap();
        let reports = base.path().join("out");
        fs::create_dir(&reports).unwrap();
        let js = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/gate_runner/js");
        let list_dir = tempfile::tempdir().unwrap();
        fs::write(
            list_dir.path().join(super::super::run_dir::LIST),
            "[[command]]\nid = \"c1\"\ncommand = \"bun run gates\"\nrunners = [\n  \
             { runner = \"vitest\", report = \"out/vitest.json\", format = \"vitest-json\" },\n  \
             { runner = \"bun\", report = \"out/*.xml\", format = \"junit\" },\n]\n",
        )
        .unwrap();
        let entry = read_list(list_dir.path()).unwrap().entries.remove(0);

        // Copied by content, since a copy can keep the fixture's own time.
        let put = |fixture: &str, name: &str| {
            fs::write(reports.join(name), fs::read(js.join(fixture)).unwrap()).unwrap();
        };
        let since = SystemTime::now();
        put("vitest.json", "vitest.json");
        put("bun-junit.xml", "bun.xml");
        // A report left from an earlier run counts as unwritten.
        let stale = File::options()
            .write(true)
            .open(reports.join("bun.xml"))
            .unwrap();
        stale
            .set_modified(since - Duration::from_secs(3600))
            .unwrap();
        drop(stale);

        let inner = inner_ids(&entry, base.path(), since);
        assert_eq!(inner.keys().collect::<Vec<_>>(), ["vitest"]);
        let vitest = &inner["vitest"].ids;
        assert!(!vitest.passed.is_empty() && !vitest.failed.is_empty());
        assert!(inner["vitest"].qualified.is_none());

        // A rerun recovered the first failure: it moves to the runner's passes.
        let recovered = vitest.failed[0].clone();
        let failed: Vec<String> = vitest.failed[1..].to_vec();
        write_inner_ids(list_dir.path(), "c1", &inner, &failed).unwrap();
        let read = |kind| {
            let log = runner_log_path(list_dir.path(), "c1", "vitest");
            super::super::run_dir::parse_ids(&fs::read(id_path(&log, kind)).unwrap())
        };
        assert_eq!(read(IdFile::Failed), failed);
        assert!(read(IdFile::Passed).contains(&recovered));
        let bun = runner_log_path(list_dir.path(), "c1", "bun");
        assert!(!id_path(&bun, IdFile::Passed).exists());

        // Once it is rewritten, the bun runner's report is read too.
        put("bun-junit.xml", "bun.xml");
        let inner = inner_ids(&entry, base.path(), since);
        assert_eq!(inner.keys().collect::<Vec<_>>(), ["bun", "vitest"]);
        assert!(
            inner["bun"]
                .ids
                .failed
                .iter()
                .chain(&inner["bun"].ids.passed)
                .all(|id| !vitest.passed.contains(id) && !vitest.failed.contains(id))
        );
    }

    #[test]
    fn a_report_glob_names_the_files_below_its_literal_directories() {
        let base = tempfile::tempdir().unwrap();
        let nested = base.path().join("out/pkg/a");
        fs::create_dir_all(&nested).unwrap();
        for file in ["out/x.xml", "out/y.json", "out/pkg/a/z.xml"] {
            fs::write(base.path().join(file), "").unwrap();
        }
        let names = |report: &str| -> Vec<String> {
            report_files(base.path(), report)
                .iter()
                .map(|path| {
                    path.strip_prefix(base.path())
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/")
                })
                .collect()
        };
        assert_eq!(names("out/*.xml"), ["out/x.xml"]);
        assert_eq!(names("out/**/*.xml"), ["out/pkg/a/z.xml", "out/x.xml"]);
        assert_eq!(names("./out/y.json"), ["out/y.json"]);
        assert!(names("out/missing.json").is_empty());
    }

    fn dotnet_fixture(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/gate_runner/dotnet")
            .join(name)
    }

    #[test]
    fn dotnet_fqn_proof_files_are_written_only_when_the_reports_cover_the_run() {
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("c1.log");
        fs::copy(dotnet_fixture("vstest.log"), &log).unwrap();
        let qualified =
            read_qualified("vstest", &dotnet_fixture("vstest.trx")).expect("a vstest report");
        let failed = ["Ns.Calc.Adds(a: 1)".to_string(), "Ns.Parser.Rejects".into()];
        let passed = ["Ns.Calc.Adds(a: 2)".to_string(), "Ns.Calc.Subtracts".into()];
        let read = |path: PathBuf| fs::read_to_string(path).ok();
        let fqn = |kind| qualified_path(&id_path(&log, kind));

        write_qualified(&log, Some(&qualified), &failed, &passed).unwrap();
        assert_eq!(
            read(fqn(IdFile::Passed)).as_deref(),
            Some("Ns.Calc.Adds\nNs.Calc.Subtracts\n")
        );
        assert_eq!(
            read(fqn(IdFile::Failed)).as_deref(),
            Some("Ns.Calc.Adds\nNs.Parser.Rejects\n")
        );
        assert_eq!(read(assemblies_path(&log)).as_deref(), Some("app.tests\n"));

        let console_only = [failed[0].clone(), "Ns.Host.Crashed".into()];
        fs::remove_file(fqn(IdFile::Failed)).unwrap();
        write_qualified(&log, Some(&qualified), &console_only, &passed).unwrap();
        assert_eq!(
            read(fqn(IdFile::Failed)),
            None,
            "a failure only the log named leaves no failed names"
        );

        let other = dir.path().join("c2.log");
        fs::write(
            &other,
            "Passed!  - Failed: 0 - A.dll (net8.0)\nPassed!  - Failed: 0 - B.dll (net8.0)\n",
        )
        .unwrap();
        write_qualified(&other, Some(&qualified), &[], &passed).unwrap();
        assert_eq!(
            read(qualified_path(&id_path(&other, IdFile::Passed))),
            None,
            "a project with no report proves nothing"
        );
        assert_eq!(read(assemblies_path(&other)), None);
    }
}
