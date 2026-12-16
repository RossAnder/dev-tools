//! `gate reap`: ends every gate command of a run directory that `gate run`
//! started and that has neither exited nor been reaped, then removes each
//! declared lock whose holder is dead. It ends nothing but a recorded job or
//! session, and removes no file but a declared lock.

use std::fs;
use std::path::Path;
use std::time::Duration;

use anyhow::{Context, Result};
use serde_json::{Value, json};

use super::base::{main_root, resolve_at};
use super::os;
use super::run::{is_recorded_container, valid_id};
use crate::cli::GateReapArgs;
use crate::invocation::ExitWith;
use crate::output::print_json_compact;

pub(super) fn reap(args: GateReapArgs) -> Result<()> {
    let root = main_root()?;
    let dir = resolve_at(&root, &args.run_dir);
    let grace = Duration::from_millis(args.grace_ms);
    let (reaped, survivors) = reap_dir(&dir, grace)?;

    let locks = args
        .lock
        .iter()
        .map(|lock| clear_lock(&resolve_at(&root, lock), lock))
        .collect::<Result<Vec<_>>>()?;

    let clean = survivors.is_empty();
    print_json_compact(&json!({
        "reaped": reaped,
        "survivors": survivors,
        "locks": locks,
    }))?;
    if clean {
        Ok(())
    } else {
        Err(ExitWith(1).into())
    }
}

/// Ends each pending command of `dir`: the `reaped` rows and the pids that
/// survived.
fn reap_dir(dir: &Path, grace: Duration) -> Result<(Vec<Value>, Vec<u32>)> {
    let mut reaped = Vec::new();
    let mut survivors: Vec<u32> = Vec::new();
    for id in pending_ids(dir)? {
        let pid_file = dir.join(format!("{id}.pid"));
        let text = fs::read_to_string(&pid_file)
            .with_context(|| format!("reading {}", pid_file.display()))?;
        // A pid file `gate run` has not finished writing, or one it never
        // wrote, names nothing this verb may end; a later reap reads it again.
        let Some(tag) = text.lines().nth(1).map(str::trim) else {
            continue;
        };
        // A session whose leader started after the one recorded is a
        // reused pid, not the gate's; it is left as it is.
        if !os::tag_is_valid(tag) || !is_recorded_container(&text, tag) {
            continue;
        }
        let done = match os::end_recorded(tag, grace)? {
            Some(ended) => {
                reaped.push(json!({ "id": id, "job": tag, "forced": ended.forced }));
                let clean = ended.survivors.is_empty();
                survivors.extend(ended.survivors);
                clean
            }
            None => true,
        };
        if done {
            let mark = dir.join(format!("{id}.reaped"));
            fs::write(&mark, "REAPED\n").with_context(|| format!("writing {}", mark.display()))?;
        }
    }
    Ok((reaped, survivors))
}

/// The ids of `<id>.pid` files with no `<id>.exit` or `<id>.reaped` beside
/// them, sorted. A missing run directory has none, so a stop can always reap.
fn pending_ids(dir: &Path) -> Result<Vec<String>> {
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(Vec::new()),
        Err(e) => return Err(e).with_context(|| format!("reading {}", dir.display())),
    };
    let mut ids = Vec::new();
    for entry in entries {
        let entry = entry.with_context(|| format!("reading {}", dir.display()))?;
        let name = entry.file_name();
        let Some(id) = name.to_str().and_then(|n| n.strip_suffix(".pid")) else {
            continue;
        };
        if !valid_id(id)
            || dir.join(format!("{id}.exit")).exists()
            || dir.join(format!("{id}.reaped")).exists()
        {
            continue;
        }
        ids.push(id.to_string());
    }
    ids.sort();
    Ok(ids)
}

/// Removes `path` only when its first integer is a pid that names no running
/// process; a live holder, no integer, or no file leaves it as it is.
pub(super) fn clear_lock(path: &Path, given: &Path) -> Result<Value> {
    let report = |removed: bool, reason: &str| {
        json!({
            "path": given.to_string_lossy(),
            "removed": removed,
            "reason": reason,
        })
    };
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(report(false, "absent")),
        Err(e) => return Err(e).with_context(|| format!("reading {}", path.display())),
    };
    let Some(pid) = first_integer(&bytes).filter(|&pid| pid > 0) else {
        return Ok(report(false, "no-pid"));
    };
    if os::pid_alive(pid) {
        return Ok(report(false, "holder-alive"));
    }
    fs::remove_file(path).with_context(|| format!("removing {}", path.display()))?;
    Ok(report(true, "holder-dead"))
}

/// The first run of ASCII digits in `bytes`, when it fits a pid.
fn first_integer(bytes: &[u8]) -> Option<u32> {
    let start = bytes.iter().position(u8::is_ascii_digit)?;
    let digits: &[u8] = &bytes[start..];
    let end = digits
        .iter()
        .position(|b| !b.is_ascii_digit())
        .unwrap_or(digits.len());
    std::str::from_utf8(&digits[..end]).ok()?.parse().ok()
}

#[cfg(test)]
mod tests {
    use super::first_integer;

    /// A pid file whose recorded start is earlier than the live leader's
    /// names a reused pid: the reap leaves that session running and unmarked,
    /// and reaps it once the recorded start matches.
    #[test]
    fn reap_skips_a_session_whose_leader_started_later() {
        #[cfg(target_os = "linux")]
        {
            use std::process::{Command, Stdio};
            use std::time::Duration;

            let dir = tempfile::tempdir().unwrap();
            let pid_path = dir.path().join("c1.pid");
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
            assert_eq!(lines[1], sid.to_string());
            let start: u64 = lines[2].parse().unwrap();

            // The leader now running started after the one the file records.
            let earlier = start.checked_sub(1).unwrap();
            std::fs::write(&pid_path, format!("{}\n{sid}\n{earlier}\n", lines[0])).unwrap();
            let (reaped, survivors) = super::reap_dir(dir.path(), Duration::from_secs(2)).unwrap();
            assert!(reaped.is_empty(), "{reaped:?}");
            assert!(survivors.is_empty(), "{survivors:?}");
            assert!(!dir.path().join("c1.reaped").exists());
            assert_eq!(
                child.try_wait().unwrap(),
                None,
                "the skipped session was ended"
            );

            std::fs::write(&pid_path, &text).unwrap();
            let (reaped, _) = super::reap_dir(dir.path(), Duration::from_secs(2)).unwrap();
            assert_eq!(reaped.len(), 1, "{reaped:?}");
            let _ = child.wait();
        }
    }

    #[test]
    fn first_integer_reads_the_first_digit_run() {
        assert_eq!(first_integer(b"pid=4242 started 17"), Some(4242));
        assert_eq!(first_integer(b"7\n"), Some(7));
        assert_eq!(first_integer(b"locked"), None);
        assert_eq!(first_integer(b"99999999999999"), None);
    }
}
