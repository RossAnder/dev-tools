//! `gate run` and `gate reap` as real processes: the exit code and files a
//! run leaves, a timeout, a reap that ends every process a command started,
//! native grandchildren under Git Bash included, and the locks a reap may and
//! may not remove. Every wait is bounded, so a failure cannot hang the suite.

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;

/// The longest any one tomlctl call here may take.
const BOUND: Duration = Duration::from_secs(60);
const POLL: Duration = Duration::from_millis(100);

struct Done {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

impl Done {
    /// The JSON line the verb prints last, after anything the command printed.
    fn report(&self) -> Value {
        let line = self.stdout.lines().rev().find(|l| !l.trim().is_empty());
        serde_json::from_str(line.unwrap_or("")).unwrap_or_else(|e| {
            panic!(
                "no JSON report ({e}); stdout {:?}, stderr {:?}",
                self.stdout, self.stderr
            )
        })
    }
}

/// The built binary as its own process in `work`, which is also its root.
fn tomlctl(work: &Path, args: &[&str]) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_tomlctl"));
    cmd.env("TOMLCTL_ROOT", work)
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .current_dir(work)
        .stdin(Stdio::null())
        .args(args);
    cmd
}

/// Waits for `child`, killing it and failing once `bound` passes.
fn wait_bounded(child: &mut Child, bound: Duration, what: &str) -> ExitStatus {
    let deadline = Instant::now() + bound;
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            return status;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("{what} did not finish within {bound:?}");
        }
        std::thread::sleep(POLL);
    }
}

/// Runs `cmd` to the end within [`BOUND`], its output going to files so a
/// grandchild holding a handle cannot keep a pipe open.
fn run_bounded(mut cmd: Command, work: &Path, tag: &str) -> Done {
    let out = work.join(format!("{tag}.stdout"));
    let err = work.join(format!("{tag}.stderr"));
    cmd.stdout(File::create(&out).unwrap())
        .stderr(File::create(&err).unwrap());
    let mut child = cmd.spawn().unwrap();
    let status = wait_bounded(&mut child, BOUND, tag);
    Done {
        code: status.code(),
        stdout: fs::read_to_string(&out).unwrap(),
        stderr: fs::read_to_string(&err).unwrap(),
    }
}

fn gate_run(work: &Path, id: &str, timeout_s: &str, command: &[&str]) -> Done {
    let mut args = vec![
        "gate",
        "run",
        "--run-dir",
        "run",
        "--id",
        id,
        "--timeout-s",
        timeout_s,
        "--",
    ];
    args.extend_from_slice(command);
    run_bounded(tomlctl(work, &args), work, &format!("run-{id}"))
}

fn gate_reap(work: &Path, extra: &[&str], tag: &str) -> Done {
    let mut args = vec!["gate", "reap", "--run-dir", "run"];
    args.extend_from_slice(extra);
    run_bounded(tomlctl(work, &args), work, tag)
}

/// Polls for `path` to hold a pid, within [`BOUND`].
fn wait_for_pid(path: &Path) -> u32 {
    let deadline = Instant::now() + BOUND;
    loop {
        if let Some(pid) = fs::read_to_string(path)
            .ok()
            .and_then(|t| t.trim().parse().ok())
        {
            return pid;
        }
        assert!(
            Instant::now() < deadline,
            "{} never held a pid",
            path.display()
        );
        std::thread::sleep(POLL);
    }
}

/// Whether `pid` is gone within ten seconds.
fn gone_soon(pid: u32) -> bool {
    let deadline = Instant::now() + Duration::from_secs(10);
    while alive(pid) {
        if Instant::now() >= deadline {
            return false;
        }
        std::thread::sleep(POLL);
    }
    true
}

/// The image name of a running `pid`, from `tasklist`.
#[cfg(windows)]
fn image(pid: u32) -> Option<String> {
    let out = Command::new("tasklist")
        .args(["/FI", &format!("PID eq {pid}"), "/FO", "CSV", "/NH"])
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    let needle = format!("\"{pid}\"");
    text.lines()
        .find(|line| line.contains(&needle))
        .and_then(|line| line.split(',').next())
        .map(|name| name.trim_matches('"').to_string())
}

#[cfg(windows)]
fn alive(pid: u32) -> bool {
    image(pid).is_some()
}

#[cfg(unix)]
fn alive(pid: u32) -> bool {
    Command::new("kill")
        .args(["-0", &pid.to_string()])
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

/// A Git Bash (MSYS) on PATH, whose `/proc/<pid>/winpid` gives a background
/// job's Windows pid; WSL's `bash.exe` has none and is skipped.
#[cfg(windows)]
fn msys_bash() -> bool {
    let Ok(mut child) = Command::new("bash")
        .args(["-c", "test -r /proc/$$/winpid"])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    else {
        return false;
    };
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            return status.success();
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return false;
        }
        std::thread::sleep(POLL);
    }
}

/// A command exiting with `code`.
fn exit_with(code: &str) -> Vec<String> {
    if cfg!(windows) {
        vec!["cmd".into(), "/c".into(), format!("exit {code}")]
    } else {
        vec!["sh".into(), "-c".into(), format!("exit {code}")]
    }
}

fn work() -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_path_buf();
    (dir, path)
}

#[test]
fn run_passes_the_exit_code_and_writes_both_files() {
    let (_dir, work) = work();
    let command = exit_with("3");
    let command: Vec<&str> = command.iter().map(String::as_str).collect();
    let done = gate_run(&work, "c1", "60", &command);
    assert_eq!(done.code, Some(3), "stderr: {}", done.stderr);
    let report = done.report();
    assert_eq!(report["id"], "c1");
    assert_eq!(report["exit"], 3);
    assert_eq!(report["timed_out"], false);

    let pid = fs::read_to_string(work.join("run/c1.pid")).unwrap();
    let lines: Vec<&str> = pid.lines().collect();
    // Linux adds the session leader's start time as a third line.
    let expected = if cfg!(target_os = "linux") { 3 } else { 2 };
    assert_eq!(lines.len(), expected, "{pid:?}");
    if expected == 3 {
        assert!(lines[2].parse::<u64>().is_ok(), "{pid:?}");
    }
    assert!(lines[0].parse::<u32>().is_ok(), "{pid:?}");
    if cfg!(windows) {
        assert!(
            lines[1].starts_with("tomlctl-gate-") && lines[1].ends_with("-c1"),
            "{pid:?}"
        );
    } else {
        assert!(lines[1].parse::<u32>().is_ok(), "{pid:?}");
    }
    let exit = fs::read_to_string(work.join("run/c1.exit")).unwrap();
    assert!(exit.starts_with("EXIT=3 DUR="), "{exit:?}");

    // Nothing is left running, so a reap ends nothing.
    let reap = gate_reap(&work, &[], "reap");
    assert_eq!(reap.code, Some(0), "stderr: {}", reap.stderr);
    assert_eq!(reap.report()["reaped"], serde_json::json!([]));
}

#[test]
fn a_timeout_returns_124_and_leaves_no_child_running() {
    let (_dir, work) = work();
    // Each form writes the pid of a background child to `child.pid`.
    #[cfg(windows)]
    let checks_child = msys_bash();
    #[cfg(windows)]
    let command: Vec<&str> = if checks_child {
        vec![
            "bash",
            "-c",
            "ping -n 60 127.0.0.1 >/dev/null & sleep 1; cat /proc/$!/winpid > child.pid; wait",
        ]
    } else {
        vec!["ping", "-n", "60", "127.0.0.1"]
    };
    #[cfg(unix)]
    let checks_child = true;
    #[cfg(unix)]
    let command: Vec<&str> = vec!["sh", "-c", "sleep 60 & echo $! > child.pid; wait"];

    let started = Instant::now();
    let done = gate_run(&work, "c1", "4", &command);
    assert_eq!(done.code, Some(124), "stderr: {}", done.stderr);
    assert!(started.elapsed() < Duration::from_secs(30));
    assert_eq!(done.report()["timed_out"], true);
    let exit = fs::read_to_string(work.join("run/c1.exit")).unwrap();
    assert!(exit.starts_with("EXIT=124 "), "{exit:?}");
    if checks_child {
        let child = wait_for_pid(&work.join("child.pid"));
        assert!(
            gone_soon(child),
            "the timed-out command's child {child} still runs"
        );
    }
}

/// Starts `command` under `gate run` in the background, waits for it to
/// write `child.pid`, reaps the run directory and checks that child is gone.
fn reap_ends(command: &[&str]) {
    let (_dir, work) = work();
    let mut args = vec![
        "gate",
        "run",
        "--run-dir",
        "run",
        "--id",
        "c1",
        "--timeout-s",
        "120",
        "--",
    ];
    args.extend_from_slice(command);
    let mut launch = tomlctl(&work, &args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let child = wait_for_pid(&work.join("child.pid"));
    // Let a launching shell that exits early do so before the reap.
    std::thread::sleep(Duration::from_secs(1));
    #[cfg(windows)]
    assert_eq!(image(child).as_deref(), Some("PING.EXE"));
    #[cfg(unix)]
    assert!(alive(child));

    let reap = gate_reap(&work, &[], "reap");
    assert_eq!(reap.code, Some(0), "stderr: {}", reap.stderr);
    let report = reap.report();
    assert_eq!(
        report["reaped"].as_array().map(Vec::len),
        Some(1),
        "{report}"
    );
    assert_eq!(report["reaped"][0]["id"], "c1");
    assert_eq!(report["survivors"], serde_json::json!([]));
    assert!(
        gone_soon(child),
        "the reaped command's child {child} still runs"
    );
    wait_bounded(&mut launch, BOUND, "the reaped gate run");
    assert!(work.join("run/c1.reaped").is_file());

    let again = gate_reap(&work, &[], "again");
    assert_eq!(again.code, Some(0), "stderr: {}", again.stderr);
    assert_eq!(again.report()["reaped"], serde_json::json!([]));
}

#[cfg(windows)]
#[test]
fn reap_ends_a_git_bash_launch_and_its_native_ping() {
    if !msys_bash() {
        eprintln!("skipped: no Git Bash on PATH");
        return;
    }
    reap_ends(&[
        "bash",
        "-c",
        "ping -n 300 127.0.0.1 >/dev/null & sleep 1; cat /proc/$!/winpid > child.pid; wait",
    ]);
}

#[cfg(windows)]
#[test]
fn reap_ends_a_native_ping_whose_launching_bash_has_exited() {
    if !msys_bash() {
        eprintln!("skipped: no Git Bash on PATH");
        return;
    }
    reap_ends(&[
        "bash",
        "-c",
        "bash -c 'ping -n 300 127.0.0.1 >/dev/null & sleep 1; cat /proc/$!/winpid > child.pid'; sleep 300",
    ]);
}

#[cfg(unix)]
#[test]
fn reap_ends_a_session_and_its_background_child() {
    reap_ends(&["sh", "-c", "sleep 300 & echo $! > child.pid; wait"]);
}

#[cfg(unix)]
#[test]
fn reap_ends_a_child_whose_launching_shell_has_exited() {
    reap_ends(&[
        "sh",
        "-c",
        "sh -c 'sleep 300 & echo $! > child.pid'; sleep 300",
    ]);
}

#[test]
fn a_rerun_removes_the_stale_exit_and_reaped_marks() {
    #[cfg(windows)]
    let command: Vec<&str> = {
        if !msys_bash() {
            eprintln!("skipped: no Git Bash on PATH");
            return;
        }
        vec![
            "bash",
            "-c",
            "ping -n 300 127.0.0.1 >/dev/null & sleep 1; cat /proc/$!/winpid > child.pid; wait",
        ]
    };
    #[cfg(unix)]
    let command: Vec<&str> = vec!["sh", "-c", "sleep 300 & echo $! > child.pid; wait"];

    let (_dir, work) = work();
    fs::create_dir_all(work.join("run")).unwrap();
    fs::write(work.join("run/c1.exit"), "EXIT=9 DUR=0\n").unwrap();
    fs::write(work.join("run/c1.reaped"), "REAPED\n").unwrap();

    let mut args = vec![
        "gate",
        "run",
        "--run-dir",
        "run",
        "--id",
        "c1",
        "--timeout-s",
        "120",
        "--",
    ];
    args.extend_from_slice(&command);
    let mut launch = tomlctl(&work, &args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let child = wait_for_pid(&work.join("child.pid"));
    assert!(!work.join("run/c1.exit").exists());
    assert!(!work.join("run/c1.reaped").exists());

    let reap = gate_reap(&work, &[], "reap");
    assert_eq!(reap.code, Some(0), "stderr: {}", reap.stderr);
    let report = reap.report();
    assert_eq!(report["reaped"][0]["id"], "c1", "{report}");
    assert!(
        gone_soon(child),
        "the reaped command's child {child} still runs"
    );
    wait_bounded(&mut launch, BOUND, "the reaped gate run");
}

#[test]
fn a_command_that_cannot_start_still_writes_exit_127() {
    let (_dir, work) = work();
    let done = gate_run(&work, "c1", "60", &["tomlctl-no-such-command-xyz"]);
    assert_ne!(done.code, Some(0), "stderr: {}", done.stderr);
    let exit = fs::read_to_string(work.join("run/c1.exit")).unwrap();
    assert!(exit.starts_with("EXIT=127 "), "{exit:?}");

    let reap = gate_reap(&work, &[], "reap");
    assert_eq!(reap.code, Some(0), "stderr: {}", reap.stderr);
    assert_eq!(reap.report()["reaped"], serde_json::json!([]));
}

#[test]
fn reap_skips_a_pid_file_whose_tag_is_foreign_or_unsafe() {
    let (_dir, work) = work();
    fs::create_dir_all(work.join("run")).unwrap();
    #[cfg_attr(windows, allow(unused_mut))]
    let mut ids = vec!["a", "b", "c", "d"];
    fs::write(work.join("run/a.pid"), "1\n1\n").unwrap();
    fs::write(work.join("run/b.pid"), "1\n0\n").unwrap();
    fs::write(work.join("run/c.pid"), "1\nnot-a-job\n").unwrap();
    fs::write(work.join("run/d.pid"), "1\n").unwrap();
    #[cfg(unix)]
    {
        let own = Command::new("ps")
            .args(["-o", "sid=", "-p", &std::process::id().to_string()])
            .output()
            .unwrap();
        let sid = String::from_utf8_lossy(&own.stdout).trim().to_string();
        fs::write(work.join("run/e.pid"), format!("1\n{sid}\n")).unwrap();
        ids.push("e");
    }

    let reap = gate_reap(&work, &[], "reap");
    assert_eq!(reap.code, Some(0), "stderr: {}", reap.stderr);
    assert_eq!(reap.report()["reaped"], serde_json::json!([]));
    for id in ids {
        assert!(
            !work.join(format!("run/{id}.reaped")).exists(),
            "{id} was marked reaped"
        );
    }
    assert!(alive(std::process::id()));
}

#[test]
fn reap_removes_only_a_declared_lock_with_a_dead_holder() {
    let (_dir, work) = work();
    let command = exit_with("0");
    let mut finished = Command::new(&command[0])
        .args(&command[1..])
        .stdout(Stdio::null())
        .spawn()
        .unwrap();
    let dead = finished.id();
    wait_bounded(&mut finished, BOUND, "the short-lived holder");

    fs::write(work.join("dead.lock"), format!("{dead}\n")).unwrap();
    fs::write(
        work.join("live.lock"),
        format!("pid {}\n", std::process::id()),
    )
    .unwrap();
    fs::write(work.join("none.lock"), "locked\n").unwrap();
    fs::write(work.join("undeclared.lock"), format!("{dead}\n")).unwrap();

    let reap = gate_reap(
        &work,
        &[
            "--lock",
            "dead.lock",
            "--lock",
            "live.lock",
            "--lock",
            "none.lock",
        ],
        "reap",
    );
    assert_eq!(reap.code, Some(0), "stderr: {}", reap.stderr);
    let locks = reap.report()["locks"].clone();
    let reason = |path: &str| {
        locks
            .as_array()
            .unwrap()
            .iter()
            .find(|l| l["path"] == path)
            .map(|l| (l["removed"].clone(), l["reason"].clone()))
    };
    assert_eq!(
        reason("dead.lock"),
        Some((Value::Bool(true), "holder-dead".into()))
    );
    assert_eq!(
        reason("live.lock"),
        Some((Value::Bool(false), "holder-alive".into()))
    );
    assert_eq!(
        reason("none.lock"),
        Some((Value::Bool(false), "no-pid".into()))
    );
    assert!(!work.join("dead.lock").exists());
    assert!(work.join("live.lock").exists());
    assert!(work.join("none.lock").exists());
    assert!(work.join("undeclared.lock").exists());
}
