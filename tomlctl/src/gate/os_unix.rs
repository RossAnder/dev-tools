//! POSIX: a gate command runs as the leader of a new session, whose id is
//! the command's pid. Ending it signals the session's process group and, on
//! Linux, every other process `/proc` places in the session.

use std::ffi::CString;
use std::os::unix::ffi::OsStrExt;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Child, Command};
use std::time::{Duration, Instant};

use anyhow::Result;

use crate::errors::{ErrorKind, tagged_err};

/// Names no job here; kept so the run's container name has one form.
pub(super) const JOB_PREFIX: &str = "tomlctl-gate-";
/// What a pid file's second line names, for messages.
pub(super) const CONTAINER: &str = "session";

const POLL: Duration = Duration::from_millis(50);
/// How long a `SIGKILL`ed session gets to empty before what is left is
/// reported as surviving.
const KILL_WAIT: Duration = Duration::from_secs(1);

pub(super) struct Container {
    sid: libc::pid_t,
}

pub(super) struct Ended {
    pub(super) forced: bool,
    pub(super) survivors: Vec<u32>,
}

/// Starts the command in a new session. The child writes the pid file
/// itself between `setsid` and `exec`, so it exists before the command runs.
pub(super) fn spawn(
    cmd: &mut Command,
    _name: &str,
    pid_path: &Path,
    own_pid: u32,
) -> Result<(Child, Container)> {
    let path = CString::new(pid_path.as_os_str().as_bytes()).map_err(|_| {
        tagged_err(
            ErrorKind::Validation,
            None,
            format!("{} holds a NUL byte", pid_path.display()),
        )
    })?;
    let head = format!("{own_pid}\n").into_bytes();
    // SAFETY: the hook runs between fork and exec and calls only
    // async-signal-safe functions (setsid, getpid, open, write, close) on
    // buffers built before the fork; it allocates nothing.
    unsafe {
        cmd.pre_exec(move || {
            if libc::setsid() == -1 {
                return Err(std::io::Error::last_os_error());
            }
            let mut digits = [0u8; 24];
            let mut at = digits.len();
            digits[at - 1] = b'\n';
            at -= 1;
            let mut pid = libc::getpid() as u64;
            loop {
                at -= 1;
                digits[at] = b'0' + (pid % 10) as u8;
                pid /= 10;
                if pid == 0 {
                    break;
                }
            }
            let fd = libc::open(
                path.as_ptr(),
                libc::O_WRONLY | libc::O_CREAT | libc::O_TRUNC | libc::O_CLOEXEC,
                0o644 as libc::c_uint,
            );
            if fd == -1 {
                return Err(std::io::Error::last_os_error());
            }
            let tail = &digits[at..];
            let ok = write_all(fd, &head) && write_all(fd, tail);
            let err = std::io::Error::last_os_error();
            libc::close(fd);
            if ok { Ok(()) } else { Err(err) }
        });
    }
    let child = cmd.spawn().map_err(|e| {
        tagged_err(
            ErrorKind::Other,
            None,
            format!("starting the gate command: {e}"),
        )
    })?;
    let sid = child.id() as libc::pid_t;
    // `spawn` returns once the child has exec'd, so its own write is done.
    // The start time is set at fork and kept across exec, so the leader's
    // reads the same now as when it began. A reap that reads the file before
    // this line lands, or after a write that failed, treats it as one written
    // without a start time; failing here would leave the started command
    // running with no launcher to wait on it.
    if let Some(start) = leader_start(sid) {
        use std::io::Write;
        let _ = std::fs::OpenOptions::new()
            .append(true)
            .open(pid_path)
            .and_then(|mut file| file.write_all(format!("{start}\n").as_bytes()));
    }
    Ok((child, Container { sid }))
}

/// The start time of process `pid`, in clock ticks since boot, from field
/// 22 of `/proc/<pid>/stat`; `None` where there is no `/proc` or no such
/// process.
pub(super) fn leader_start(pid: libc::pid_t) -> Option<u64> {
    let stat = std::fs::read_to_string(format!("/proc/{pid}/stat")).ok()?;
    start_from_stat(&stat)
}

/// Field 22 of a `/proc/<pid>/stat` line, read after the last `)` since
/// `comm` may hold spaces and parentheses; field 3, the state, is the first
/// one after it.
fn start_from_stat(stat: &str) -> Option<u64> {
    let (_, rest) = stat.rsplit_once(')')?;
    rest.split_whitespace().nth(22 - 3)?.parse().ok()
}

/// Whether the session `tag` names is still the one the pid file recorded,
/// judged by its leader's start time on the file's third line. A file with
/// no third line, written before the start was recorded or where it could
/// not be read, is taken as it is. A recorded start that differs from the
/// live leader's names a session the gate did not start. A leader whose
/// start cannot be read is still the gate's on Linux: a pid that is some
/// process's session id is never handed out again, so either the gate's
/// session holds it or nothing of it is left. Where there is no `/proc` the
/// session is skipped.
pub(super) fn same_session(tag: &str, recorded: Option<&str>) -> bool {
    let Some(recorded) = recorded.map(str::trim).filter(|r| !r.is_empty()) else {
        return true;
    };
    let (Ok(sid), Ok(recorded)) = (tag.parse::<libc::pid_t>(), recorded.parse::<u64>()) else {
        return false;
    };
    match leader_start(sid) {
        Some(live) => live == recorded,
        None => cfg!(target_os = "linux"),
    }
}

/// `write(2)` until every byte is out; false on an error.
fn write_all(fd: libc::c_int, mut bytes: &[u8]) -> bool {
    while !bytes.is_empty() {
        // SAFETY: `bytes` is a live slice of the length passed.
        let n = unsafe { libc::write(fd, bytes.as_ptr().cast(), bytes.len()) };
        if n <= 0 {
            return false;
        }
        bytes = &bytes[n as usize..];
    }
    true
}

impl Container {
    /// Ends the session on a timeout: `SIGTERM`, then `SIGKILL` once `grace`
    /// passes, reaping the leader as it goes so it never reads as alive.
    pub(super) fn end(&self, child: &mut Child, grace: Duration) -> Result<()> {
        signal_session(self.sid, libc::SIGTERM);
        let deadline = Instant::now() + grace;
        while Instant::now() < deadline {
            let _ = child.try_wait();
            if !session_alive(self.sid) {
                return Ok(());
            }
            std::thread::sleep(POLL);
        }
        signal_session(self.sid, libc::SIGKILL);
        Ok(())
    }

    /// Ends what the command left running in its session once it exited, as
    /// closing the job does on Windows.
    pub(super) fn finish(self) {
        signal_session(self.sid, libc::SIGKILL);
    }
}

/// A pid file's second line names a session other than init's or ours.
pub(super) fn tag_is_valid(tag: &str) -> bool {
    // SAFETY: getsid(0) reads the caller's own session id.
    let own = unsafe { libc::getsid(0) };
    matches!(tag.parse::<libc::pid_t>(), Ok(sid) if sid > 1 && sid != own)
}

/// Whether anything of the recorded session is left; a tag that is no
/// session id, such as a job name, names nothing running here.
pub(super) fn is_running(tag: &str) -> bool {
    tag.parse::<libc::pid_t>()
        .is_ok_and(|sid| sid > 1 && session_alive(sid))
}

/// Ends the recorded session; `None` when nothing of it is left.
pub(super) fn end_recorded(tag: &str, grace: Duration) -> Result<Option<Ended>> {
    let sid: libc::pid_t = tag.parse().map_err(|_| {
        tagged_err(
            ErrorKind::Validation,
            None,
            format!("`{tag}` is no session id"),
        )
    })?;
    if !session_alive(sid) {
        return Ok(None);
    }
    signal_session(sid, libc::SIGTERM);
    let mut forced = false;
    if !wait_empty(sid, grace) {
        forced = true;
        signal_session(sid, libc::SIGKILL);
        wait_empty(sid, KILL_WAIT);
    }
    let survivors = if session_alive(sid) {
        let members = members(sid);
        if members.is_empty() {
            vec![sid as u32]
        } else {
            members
        }
    } else {
        Vec::new()
    };
    Ok(Some(Ended { forced, survivors }))
}

fn wait_empty(sid: libc::pid_t, within: Duration) -> bool {
    let deadline = Instant::now() + within;
    loop {
        if !session_alive(sid) {
            return true;
        }
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(POLL);
    }
}

fn signal_session(sid: libc::pid_t, signal: libc::c_int) {
    // SAFETY: signals the process group the session's leader made; a group
    // that no longer exists only sets ESRCH.
    unsafe { libc::kill(-sid, signal) };
    for pid in members(sid) {
        // SAFETY: as above, for one member that left the leader's group.
        unsafe { libc::kill(pid as libc::pid_t, signal) };
    }
}

fn session_alive(sid: libc::pid_t) -> bool {
    if cfg!(target_os = "linux") {
        return !members(sid).is_empty();
    }
    // SAFETY: signal 0 only tests that the group exists.
    unsafe { libc::kill(-sid, 0) == 0 }
}

/// The live, non-zombie processes of session `sid`, read from `/proc`;
/// empty where there is no `/proc`.
fn members(sid: libc::pid_t) -> Vec<u32> {
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in entries.flatten() {
        let Some(pid) = entry
            .file_name()
            .to_str()
            .and_then(|n| n.parse::<u32>().ok())
        else {
            continue;
        };
        let Ok(stat) = std::fs::read_to_string(entry.path().join("stat")) else {
            continue;
        };
        // `pid (comm) state ppid pgrp session ...`; `comm` may hold spaces
        // and parentheses, so the fields are read after the last `)`.
        let Some((_, rest)) = stat.rsplit_once(')') else {
            continue;
        };
        let fields: Vec<&str> = rest.split_whitespace().collect();
        if fields.len() > 3
            && fields[0] != "Z"
            && fields[3].parse::<libc::pid_t>().ok() == Some(sid)
        {
            out.push(pid);
        }
    }
    out
}

/// Whether `pid` names a process; anything short of `ESRCH` counts as
/// running, so a lock is only removed on proof its holder is gone.
pub(super) fn pid_alive(pid: u32) -> bool {
    let Ok(pid) = libc::pid_t::try_from(pid) else {
        return true;
    };
    // SAFETY: signal 0 only tests that the process exists.
    if unsafe { libc::kill(pid, 0) } == 0 {
        return true;
    }
    std::io::Error::last_os_error().raw_os_error() != Some(libc::ESRCH)
}

#[cfg(test)]
mod tests {
    use super::{same_session, start_from_stat};

    #[test]
    fn same_session_reads_the_recorded_start() {
        assert!(same_session("1", None));
        assert!(same_session("1", Some("  ")));
        assert!(!same_session("1", Some("x")));
        assert!(!same_session("abc", Some("5")));
        #[cfg(target_os = "linux")]
        {
            let pid = std::process::id();
            let start = super::leader_start(pid as libc::pid_t).unwrap();
            assert!(same_session(&pid.to_string(), Some(&start.to_string())));
            assert!(!same_session(
                &pid.to_string(),
                Some(&(start + 1).to_string())
            ));
        }
    }

    #[test]
    fn start_from_stat_reads_field_22_past_a_comm_with_parentheses() {
        let stat = "42 (a b) c) S 1 42 42 0 -1 4194560 100 0 0 0 0 0 0 0 20 0 1 0 987654 1 2";
        assert_eq!(start_from_stat(stat), Some(987654));
        assert_eq!(start_from_stat("42 (x) S 1"), None);
    }
}
