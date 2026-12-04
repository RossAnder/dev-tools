//! `gate run`: the launcher every gate command runs under. The command runs
//! inside a container `gate reap` can end whole, a named Job Object on
//! Windows and a new session elsewhere, and its `<id>.pid` names that
//! container before the command starts.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitStatus};
use std::time::{Duration, Instant};

use anyhow::{Context, Result};
use serde_json::json;
use sha2::{Digest, Sha256};

use super::base::{main_root, resolve_at};
use super::os;
use crate::cli::GateRunArgs;
use crate::errors::{ErrorKind, tagged_arg_err, tagged_err};
use crate::invocation::ExitWith;
use crate::output::print_json_compact;

/// The exit code a timed-out command is recorded with, as `timeout(1)` uses.
const TIMED_OUT: i64 = 124;
/// The exit code a launch that never started is recorded with.
const NOT_STARTED: i64 = 127;
const POLL: Duration = Duration::from_millis(50);
/// How long a timed-out POSIX session gets between `SIGTERM` and `SIGKILL`.
const TIMEOUT_GRACE: Duration = Duration::from_secs(5);

pub(super) fn run(args: GateRunArgs) -> Result<()> {
    check_id(&args.id)?;
    let root = main_root()?;
    let dir = resolve_at(&root, &args.run_dir);
    fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
    let name = job_name(&dir, &args.id)?;
    let pid_path = dir.join(format!("{}.pid", args.id));
    let exit_path = dir.join(format!("{}.exit", args.id));
    let reaped_path = dir.join(format!("{}.reaped", args.id));
    // A run of the same id still going owns these files: touching any of
    // them would hide it from `gate reap` or record an exit it never made.
    if let Some(tag) = live_run(&pid_path, &exit_path, &reaped_path)? {
        return Err(still_running(&tag));
    }
    // A file left by an earlier run of the same id would make `gate reap`
    // skip this one.
    for stale in [&exit_path, &reaped_path] {
        remove_if_present(stale)?;
    }

    let started = Instant::now();
    let mut cmd = Command::new(&args.command[0]);
    cmd.args(&args.command[1..]);
    let (mut child, container) = match os::spawn(&mut cmd, &name, &pid_path, std::process::id()) {
        Ok(launched) => launched,
        Err(err) => {
            // A job of this name that started after the check above is a
            // live run too, and its exit is not this launch's to write.
            if !os::is_running(&name) {
                write_exit(&exit_path, NOT_STARTED, 0)?;
            }
            return Err(err);
        }
    };

    let timeout = Duration::from_secs(args.timeout_s);
    let mut timed_out = false;
    let status = loop {
        if let Some(status) = child.try_wait().context("waiting for the gate command")? {
            break Some(status);
        }
        if started.elapsed() >= timeout {
            timed_out = true;
            container.end(&mut child, TIMEOUT_GRACE)?;
            let _ = child.wait();
            break None;
        }
        std::thread::sleep(POLL);
    };
    container.finish();
    let code = match status {
        Some(status) => exit_code(status),
        None => TIMED_OUT,
    };
    let duration = started.elapsed().as_secs();
    write_exit(&exit_path, code, duration)?;
    print_json_compact(&json!({
        "id": args.id,
        "exit": code,
        "duration_s": duration,
        "timed_out": timed_out,
    }))?;
    match code {
        0 => Ok(()),
        1..=255 => Err(ExitWith(code as i32).into()),
        // A Windows status such as 0xC000013A has no faithful u8 form.
        _ => Err(ExitWith(1).into()),
    }
}

/// The job a run's command is ended through, named from the run directory
/// and the id so `gate reap` can open it with nothing but the pid file.
pub(super) fn job_name(dir: &Path, id: &str) -> Result<String> {
    let canonical = dir
        .canonicalize()
        .with_context(|| format!("resolving {}", dir.display()))?;
    let canonical = crate::strip_verbatim_drive(canonical);
    let digest = Sha256::digest(canonical.to_string_lossy().as_bytes());
    let hex: String = digest[..8].iter().map(|b| format!("{b:02x}")).collect();
    Ok(format!("{}{hex}-{id}", os::JOB_PREFIX))
}

/// An id names files in the run directory and the job, so it may hold
/// nothing a path or an object name would read as a separator.
pub(super) fn valid_id(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

fn check_id(id: &str) -> Result<()> {
    if valid_id(id) {
        return Ok(());
    }
    Err(tagged_arg_err(
        ErrorKind::Validation,
        "id",
        format!("`--id {id}` must be 1 to 64 letters, digits, `-` or `_`"),
    ))
}

/// The container named in `pid_path` when the run it records is still
/// going: it has neither exited nor been reaped, and its job or session
/// still exists. `None` when there is no pid file or nothing of it is left.
fn live_run(pid_path: &Path, exit_path: &Path, reaped_path: &Path) -> Result<Option<String>> {
    let text = match fs::read_to_string(pid_path) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(e).with_context(|| format!("reading {}", pid_path.display())),
    };
    if exit_path.exists() || reaped_path.exists() {
        return Ok(None);
    }
    let Some(tag) = text.lines().nth(1).map(str::trim) else {
        return Ok(None);
    };
    if os::tag_is_valid(tag) && os::is_running(tag) {
        Ok(Some(tag.to_string()))
    } else {
        Ok(None)
    }
}

fn still_running(tag: &str) -> anyhow::Error {
    tagged_err(
        ErrorKind::Validation,
        None,
        format!(
            "a gate command with this run directory and id is still running in {} {tag}; end it with `tomlctl gate reap` first",
            os::CONTAINER
        ),
    )
}

/// The form the `verification` agent's poll and `entry.sh` read.
fn write_exit(path: &PathBuf, code: i64, duration: u64) -> Result<()> {
    fs::write(path, format!("EXIT={code} DUR={duration}\n"))
        .with_context(|| format!("writing {}", path.display()))
}

fn remove_if_present(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => {
            Err(e).with_context(|| format!("removing {}", path.display()))
        }
        _ => Ok(()),
    }
}

/// A Windows exit code as the unsigned value `cmd` shows; a POSIX signal
/// death as `128 + signal`, as a shell reports it.
fn exit_code(status: ExitStatus) -> i64 {
    #[cfg(windows)]
    {
        i64::from(status.code().unwrap_or(1) as u32)
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::ExitStatusExt;
        match (status.code(), status.signal()) {
            (Some(code), _) => i64::from(code),
            (None, Some(signal)) => 128 + i64::from(signal),
            (None, None) => 1,
        }
    }
}
