//! `gate run-list`: runs every command of a run directory's `list.toml`, in
//! order, through the launcher `gate run` uses. It executes only the
//! `<id>.sh` and `<id>.fix.sh` scripts the directory holds and the
//! `<id>.rerun.sh` it writes itself from an entry's rerun template, and it
//! reads no flow store. Per command it leaves the launcher's files, the log
//! and its `.ids` and `.passed` files; for the run, `blocks.txt` in the form
//! `plan run gate --blocks` reads and `result.json`.
//!
//! On POSIX a stopped runner ends the command it is running before it exits,
//! so a `SIGTERM`, `SIGINT` or `SIGHUP` leaves nothing behind; a `SIGKILL`
//! leaves the command's session to `gate reap`. On Windows closing the
//! runner's job handles ends the command.

use std::collections::{BTreeMap, BTreeSet};
use std::fs::{self, File, OpenOptions};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use regex::Regex;
use sha2::{Digest, Sha256};

use super::base::{main_root, resolve_at, shown};
use super::reap::clear_lock;
use super::run::{Ended, Launched, launch};
use super::run_dir::{
    CLEANUP_TIER, CommandResult, IdFile, ListEntry, NotRunReason, Outcome, Report, RerunResult,
    RunListResult, log_path, read_list, write_ids,
};
use super::runner::{LogFacts, fill_rerun, parse_log, read_report_ids};
use crate::cli::GateRunListArgs;
use crate::errors::{ErrorKind, tagged_err};
use crate::invocation::ExitWith;
use crate::output::print_json_compact;

const BLOCKS: &str = "blocks.txt";
/// The file under the runs root that every `build_lock` command of the
/// repository takes as its one lock.
const BUILD_LOCK: &str = "build.lock";
/// A narrow rerun runs only for a failure naming this many ids or fewer.
const MAX_RERUN_IDS: usize = 10;
/// How many failed ids a block's `failed_ids:` line lists.
const BLOCK_IDS: usize = 20;
const TAIL_LINES: usize = 20;
const LOCK_POLL: Duration = Duration::from_millis(100);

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
    let result = run_list(&args.run_dir, &opts)?;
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
    let root = main_root()?;
    let dir = resolve_at(&root, dir);
    let list = read_list(&dir)?;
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
    stop::install();
    let runner = Runner {
        dir: &dir,
        root: &root,
        shell: &shell,
        cwd: cwd.as_deref(),
        transient: &transient,
        opts,
        started: Instant::now(),
    };

    let mut results: Vec<Option<CommandResult>> = vec![None; list.entries.len()];
    let mut failed_tier: Option<String> = None;
    let mut stopped_after_tier = None;
    let (cleanup, main): (Vec<_>, Vec<_>) = list
        .entries
        .iter()
        .enumerate()
        .partition(|(_, e)| e.tier() == CLEANUP_TIER);
    for (index, entry) in main {
        let result = if entry.skip {
            CommandResult::not_run(entry, NotRunReason::Skip)
        } else if stop::requested() {
            CommandResult::not_run(entry, NotRunReason::Stopped)
        } else if let Some(tier) = failed_tier.as_ref().filter(|t| *t != entry.tier()) {
            stopped_after_tier = Some(tier.clone());
            CommandResult::not_run(entry, NotRunReason::Tier)
        } else {
            runner.run_entry(entry)?
        };
        if matches!(result.outcome, Outcome::Fail | Outcome::Timeout) && failed_tier.is_none() {
            failed_tier = Some(entry.tier().to_string());
        }
        results[index] = Some(result);
    }
    for (index, entry) in cleanup {
        let result = if entry.skip {
            CommandResult::not_run(entry, NotRunReason::Skip)
        } else if stop::requested() {
            CommandResult::not_run(entry, NotRunReason::Stopped)
        } else {
            runner.run_entry(entry)?
        };
        results[index] = Some(result);
    }
    let result = RunListResult {
        commands: results.into_iter().flatten().collect(),
        stopped_after_tier,
    };
    write_file(&dir.join(BLOCKS), blocks(&result).as_bytes())?;
    result.write(&dir)?;
    Ok(result)
}

fn refusal(message: impl Into<String>) -> anyhow::Error {
    tagged_err(ErrorKind::Validation, None, message)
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

struct Runner<'a> {
    dir: &'a Path,
    root: &'a Path,
    shell: &'a Path,
    cwd: Option<&'a Path>,
    transient: &'a [Regex],
    opts: &'a RunListOpts,
    started: Instant,
}

impl Runner<'_> {
    fn budget_left(&self) -> Option<Duration> {
        self.opts
            .budget_s
            .map(|budget| Duration::from_secs(budget).saturating_sub(self.started.elapsed()))
    }

    fn run_entry(&self, entry: &ListEntry) -> Result<CommandResult> {
        if self.budget_left() == Some(Duration::ZERO) {
            return Ok(CommandResult::not_run(entry, NotRunReason::Budget));
        }
        let _lock = if entry.build_lock {
            match self.build_lock()? {
                Ok(lock) => Some(lock),
                Err(reason) => return Ok(CommandResult::not_run(entry, reason)),
            }
        } else {
            None
        };
        let id = entry.id.as_str();
        let script = self.dir.join(format!("{id}.sh"));
        let log = log_path(self.dir, id);

        let mut attempt = self.attempt(entry, &script, &log)?;
        let mut retried = false;
        if attempt.outcome() == Outcome::Fail && self.is_transient(&log) {
            keep_log(&log, &self.dir.join(format!("{id}.first.log")))?;
            attempt = self.attempt(entry, &script, &log)?;
            retried = true;
        }
        if let Some(reason) = attempt.cut() {
            return Ok(CommandResult::not_run(entry, reason));
        }
        let mut outcome = attempt.outcome();
        let mut failed = attempt.facts.failed.clone();
        let mut passed = attempt.facts.passed.clone();
        let mut rerun = None;
        let mut fix_paths = None;
        if outcome == Outcome::Timeout {
            self.clear_locks(entry)?;
        }

        if outcome == Outcome::Fail
            && let Some(template) = &entry.rerun
            && (1..=MAX_RERUN_IDS).contains(&failed.len())
            && let Some(filled) = fill_rerun(template, &failed)
        {
            let rerun_script = self.dir.join(format!("{id}.rerun.sh"));
            write_file(&rerun_script, format!("{filled}\n").as_bytes())?;
            let rerun_log = self.dir.join(format!("{id}.rerun.log"));
            let run =
                self.launch_script(&format!("{id}-rerun"), &rerun_script, &rerun_log, entry)?;
            let facts = parse_log(&read_or_empty(&rerun_log), entry.runner.as_deref());
            match &run {
                Run::Budget => return Ok(CommandResult::not_run(entry, NotRunReason::Budget)),
                Run::Stopped => return Ok(CommandResult::not_run(entry, NotRunReason::Stopped)),
                Run::Done(launched) => {
                    if launched.ended == Some(Ended::Timeout) || launched.code == 124 {
                        self.clear_locks(entry)?;
                    }
                    if launched.code == 0 && facts.passed_any {
                        outcome = Outcome::Flaky;
                        passed.append(&mut failed);
                    }
                    rerun = Some(RerunResult {
                        command: filled,
                        exit: launched.code,
                        summary: facts.summary.clone(),
                    });
                }
                Run::NotStarted => {
                    rerun = Some(RerunResult {
                        command: filled,
                        exit: 127,
                        summary: String::new(),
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

        if outcome == Outcome::Fail && entry.fix.is_some() {
            let fix_script = self.dir.join(format!("{id}.fix.sh"));
            let fix_log = self.dir.join(format!("{id}.fix.log"));
            let before = self.dirty_files();
            let run = self.launch_script(&format!("{id}-fix"), &fix_script, &fix_log, entry)?;
            match run {
                Run::Budget => return Ok(CommandResult::not_run(entry, NotRunReason::Budget)),
                Run::Stopped => return Ok(CommandResult::not_run(entry, NotRunReason::Stopped)),
                _ => {}
            }
            let after = self.dirty_files();
            keep_log(&log, &self.dir.join(format!("{id}.unfixed.log")))?;
            attempt = self.attempt(entry, &script, &log)?;
            if let Some(reason) = attempt.cut() {
                return Ok(CommandResult::not_run(entry, reason));
            }
            outcome = match attempt.outcome() {
                Outcome::Pass | Outcome::Flaky => Outcome::Fixed,
                other => other,
            };
            if outcome == Outcome::Timeout {
                self.clear_locks(entry)?;
            }
            failed = attempt.facts.failed.clone();
            passed = attempt.facts.passed.clone();
            fix_paths = Some(changed(&before, &after));
        }

        let failed = sorted(failed);
        let passed = sorted(passed);
        write_ids(&log, IdFile::Failed, &failed)?;
        write_ids(&log, IdFile::Passed, &passed)?;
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
            reason: None,
            exit: attempt.exit(),
            duration_s: attempt.duration_s(),
            summary: attempt.facts.summary.clone(),
            failed_ids: failed,
            paths,
            tail,
            retried,
            rerun,
            log: Some(shown(&log)),
        })
    }

    /// One full run of the entry's script into `log`, read with its runner
    /// and, for an entry with a report, the ids that report gives.
    fn attempt(&self, entry: &ListEntry, script: &Path, log: &Path) -> Result<Attempt> {
        if let Some(report) = &entry.report {
            remove_if_present(&report.path)?;
        }
        let run = self.launch_script(&entry.id, script, log, entry)?;
        let mut facts = parse_log(&read_or_empty(log), entry.runner.as_deref());
        if let (Some(runner), Some(Report { path, format })) = (&entry.runner, &entry.report) {
            let root = shown(self.cwd.unwrap_or(self.root));
            // A report the command never wrote leaves the log's ids standing.
            if let Ok(Some(ids)) = read_report_ids(runner, path, *format, Some(&root)) {
                facts.failed = ids.failed;
                facts.passed = ids.passed;
            }
        }
        Ok(Attempt { run, facts })
    }

    /// Runs `script` under the shell as launch `launch_id`, its output to
    /// `log`, bounded by the entry's timeout and the budget left.
    fn launch_script(
        &self,
        launch_id: &str,
        script: &Path,
        log: &Path,
        entry: &ListEntry,
    ) -> Result<Run> {
        let timeout = Duration::from_secs(entry.timeout_s);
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
                &format!("gate run-list: {} does not exist\n", shown(script)),
            )?;
            return Ok(Run::NotStarted);
        }
        let mut cmd = Command::new(self.shell);
        cmd.arg(shown(script))
            .stdin(Stdio::null())
            .stdout(out)
            .stderr(err);
        if let Some(cwd) = self.cwd {
            cmd.current_dir(cwd);
        }
        match launch(self.dir, launch_id, &mut cmd, limit, &stop::requested) {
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

    fn is_transient(&self, log: &Path) -> bool {
        if self.transient.is_empty() {
            return false;
        }
        let text = String::from_utf8_lossy(&read_or_empty(log)).into_owned();
        self.transient.iter().any(|re| re.is_match(&text))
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
            std::thread::sleep(LOCK_POLL);
        }
    }

    /// The digest of each file git reports modified or untracked, keyed by
    /// its repo-relative path; empty when git cannot say.
    fn dirty_files(&self) -> BTreeMap<String, Option<Vec<u8>>> {
        let at = self.cwd.unwrap_or(self.root);
        let git = |args: &[&str]| {
            Command::new("git")
                .arg("-C")
                .arg(at)
                .args(args)
                .stdin(Stdio::null())
                .output()
                .ok()
                .filter(|out| out.status.success())
                .map(|out| out.stdout)
        };
        let Some(top) = git(&["rev-parse", "--show-toplevel"]) else {
            return BTreeMap::new();
        };
        let top = PathBuf::from(String::from_utf8_lossy(&top).trim());
        let Some(listed) = git(&[
            "ls-files",
            "-z",
            "--full-name",
            "--modified",
            "--others",
            "--exclude-standard",
        ]) else {
            return BTreeMap::new();
        };
        listed
            .split(|b| *b == 0)
            .filter(|p| !p.is_empty())
            .map(|p| {
                let rel = String::from_utf8_lossy(p).into_owned();
                let digest = fs::read(top.join(&rel))
                    .ok()
                    .map(|bytes| Sha256::digest(&bytes).to_vec());
                (rel, digest)
            })
            .collect()
    }
}

/// The paths whose state differs between two `dirty_files` listings.
fn changed(
    before: &BTreeMap<String, Option<Vec<u8>>>,
    after: &BTreeMap<String, Option<Vec<u8>>>,
) -> Vec<String> {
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
/// and one `not_run:` line naming every command not run; a cleanup entry
/// writes nothing.
fn blocks(result: &RunListResult) -> String {
    let mut entries: Vec<String> = Vec::new();
    let mut not_run: Vec<&str> = Vec::new();
    for c in result.commands.iter().filter(|c| c.tier != CLEANUP_TIER) {
        let summary = if c.summary.is_empty() {
            "none"
        } else {
            c.summary.as_str()
        };
        let log = c.log.as_deref().unwrap_or("");
        let retried = if c.retried {
            " | retried: transient"
        } else {
            ""
        };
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
                if c.retried {
                    block.push_str("retried: transient\n");
                }
                if let Some(rerun) = &c.rerun {
                    block.push_str(&format!(
                        "rerun: {} → exit {}; {}\n",
                        rerun.command,
                        rerun.exit,
                        if rerun.summary.is_empty() {
                            "none"
                        } else {
                            rerun.summary.as_str()
                        }
                    ));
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
    fs::write(path, bytes).with_context(|| format!("writing {}", path.display()))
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

fn remove_if_present(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Err(e).with_context(|| format!("removing {}", path.display()))
        }
        _ => Ok(()),
    }
}

/// The last `count` lines of `bytes`, as `tail -n` gives them.
fn tail(bytes: &[u8], count: usize) -> &[u8] {
    let body = bytes.strip_suffix(b"\n").unwrap_or(bytes);
    let mut seen = 0;
    for (at, byte) in body.iter().enumerate().rev() {
        if *byte == b'\n' {
            seen += 1;
            if seen == count {
                return &bytes[at + 1..];
            }
        }
    }
    bytes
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

    #[test]
    fn tail_keeps_the_last_lines() {
        assert_eq!(tail(b"a\nb\nc\n", 2), b"b\nc\n");
        assert_eq!(tail(b"a", 2), b"a");
    }
}
