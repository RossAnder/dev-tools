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
    let mut cmd = Command::new(&args.command[0]);
    cmd.args(&args.command[1..]);
    let launched = launch(
        &dir,
        &args.id,
        &mut cmd,
        Duration::from_secs(args.timeout_s),
        &|| false,
    )?;
    let code = launched.code;
    print_json_compact(&json!({
        "id": args.id,
        "exit": code,
        "duration_s": launched.duration_s,
        "timed_out": launched.ended.is_some(),
    }))?;
    match code {
        0 => Ok(()),
        1..=255 => Err(ExitWith(code as i32).into()),
        // A Windows status such as 0xC000013A has no faithful u8 form.
        _ => Err(ExitWith(1).into()),
    }
}

/// Why a launched command was ended before it exited.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Ended {
    Timeout,
    /// `stop` answered true.
    Stopped,
}

pub(super) struct Launched {
    /// The code written to `<id>.exit`: 124 for a command that was ended.
    pub(super) code: i64,
    pub(super) duration_s: u64,
    pub(super) ended: Option<Ended>,
}

/// Runs `cmd` under the container `gate reap` can end, writing `<id>.pid`
/// before it starts and `<id>.exit` when it ends, in `dir`, made when absent.
/// It is ended once `timeout` passes or `stop` answers true; the stdio set on
/// `cmd` is kept. A launch that never starts records `EXIT=127` and fails.
pub(super) fn launch(
    dir: &Path,
    id: &str,
    cmd: &mut Command,
    timeout: Duration,
    stop: &dyn Fn() -> bool,
) -> Result<Launched> {
    if let Some(base) = dir
        .ancestors()
        .find(|a| {
            a.file_name()
                .is_some_and(|n| n == crate::flow::tracking::RUNS_DIR)
        })
        .and_then(Path::parent)
    {
        crate::flow::tracking::runs_root(base)?;
    }
    fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    let name = job_name(dir, id)?;
    let pid_path = dir.join(format!("{id}.pid"));
    let exit_path = dir.join(format!("{id}.exit"));
    let reaped_path = dir.join(format!("{id}.reaped"));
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
    let (mut child, container) = match os::spawn(cmd, &name, &pid_path, std::process::id()) {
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

    let mut ended = None;
    let status = loop {
        if let Some(status) = child.try_wait().context("waiting for the gate command")? {
            break Some(status);
        }
        let reason = if started.elapsed() >= timeout {
            Some(Ended::Timeout)
        } else if stop() {
            Some(Ended::Stopped)
        } else {
            None
        };
        if reason.is_some() {
            ended = reason;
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
    let duration_s = started.elapsed().as_secs();
    write_exit(&exit_path, code, duration_s)?;
    Ok(Launched {
        code,
        duration_s,
        ended,
    })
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
    if os::tag_is_valid(tag) && is_recorded_container(&text, tag) && os::is_running(tag) {
        Ok(Some(tag.to_string()))
    } else {
        Ok(None)
    }
}

/// Whether the container a pid file's second line names is still the one
/// `gate run` recorded. On POSIX a session id is a pid that can be reused,
/// so the leader's start time on the third line must match the live
/// leader's; a Windows job's name is the run's own and needs no check.
pub(super) fn is_recorded_container(pid_text: &str, tag: &str) -> bool {
    #[cfg(unix)]
    {
        os::same_session(tag, pid_text.lines().nth(2))
    }
    #[cfg(not(unix))]
    {
        let _ = (pid_text, tag);
        true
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

#[cfg(test)]
mod tests {
    /// A pid file whose recorded start is earlier than the live leader's
    /// names a reused pid, so no run is live; the true start restores it.
    #[test]
    fn live_run_ignores_a_session_whose_leader_started_later() {
        #[cfg(target_os = "linux")]
        {
            use std::process::{Command, Stdio};

            let dir = tempfile::tempdir().unwrap();
            let pid_path = dir.path().join("c1.pid");
            let exit_path = dir.path().join("c1.exit");
            let reaped_path = dir.path().join("c1.reaped");
            let mut cmd = Command::new("sleep");
            cmd.arg("60")
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null());
            let (mut child, _container) =
                super::os::spawn(&mut cmd, "c1", &pid_path, std::process::id()).unwrap();
            let sid = child.id();
            let text = std::fs::read_to_string(&pid_path).unwrap();
            let lines: Vec<&str> = text.lines().collect();
            assert_eq!(lines.len(), 3, "{text:?}");
            let start: u64 = lines[2].parse().unwrap();

            let earlier = start.checked_sub(1).unwrap();
            std::fs::write(&pid_path, format!("{}\n{sid}\n{earlier}\n", lines[0])).unwrap();
            assert_eq!(
                super::live_run(&pid_path, &exit_path, &reaped_path).unwrap(),
                None
            );

            std::fs::write(&pid_path, &text).unwrap();
            assert_eq!(
                super::live_run(&pid_path, &exit_path, &reaped_path).unwrap(),
                Some(sid.to_string())
            );
            let _ = child.kill();
            let _ = child.wait();
        }
    }
}
