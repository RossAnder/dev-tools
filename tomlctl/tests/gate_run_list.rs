//! `gate run-list` as a real process over small shell scripts: tiers, the
//! transient retry, the narrow rerun, the fix form, timeouts and their reap,
//! the build lock and its wait, the budget, `--cwd`, cleanup and skip
//! entries, and the `blocks.txt` that `plan run gate` reads back. Every wait
//! is bounded, so a failure cannot hang the suite.

use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::common::{
    self, TASKS_SLUG, cli, git_available, git_bash, git_command, sandbox, seed_tasks,
};

/// The longest any one tomlctl call here may take.
const BOUND: Duration = Duration::from_secs(90);
const POLL: Duration = Duration::from_millis(100);
const RUN_DIR: &str = "run";

struct Done {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

impl Done {
    fn report(&self) -> Value {
        serde_json::from_str(self.stdout.trim()).unwrap_or_else(|e| {
            panic!(
                "no JSON report ({e}); stdout {:?}, stderr {:?}",
                self.stdout, self.stderr
            )
        })
    }
}

/// A work root and the bash every script runs under; none where no bash
/// runs, which skips the test.
fn setup() -> Option<(tempfile::TempDir, PathBuf, PathBuf)> {
    let bash = git_bash()?;
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path().canonicalize().unwrap();
    Some((dir, root, bash))
}

/// Writes `list.toml` and each `(id, script)` into `<root>/<run>`.
fn stage(root: &Path, run: &str, list: &str, scripts: &[(&str, &str)]) -> PathBuf {
    let dir = root.join(run);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("list.toml"), list).unwrap();
    for (name, body) in scripts {
        fs::write(dir.join(name), body).unwrap();
    }
    dir
}

fn command(root: &Path, bash: &Path, run: &str, extra: &[&str]) -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_tomlctl"));
    cmd.env("TOMLCTL_ROOT", root)
        .env("TOMLCTL_LOCK_TIMEOUT", "5")
        .current_dir(root)
        .stdin(Stdio::null())
        .args(["gate", "run-list", "--run-dir", run, "--shell"])
        .arg(bash)
        .args(extra);
    cmd
}

fn wait_bounded(child: &mut Child, what: &str) -> ExitStatus {
    let deadline = Instant::now() + BOUND;
    loop {
        if let Some(status) = child.try_wait().unwrap() {
            return status;
        }
        if Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            panic!("{what} did not finish within {BOUND:?}");
        }
        std::thread::sleep(POLL);
    }
}

/// Starts `cmd` with its output going to files, so a grandchild holding a
/// handle cannot keep a pipe open.
fn start(mut cmd: Command, root: &Path, tag: &str) -> Child {
    cmd.stdout(File::create(root.join(format!("{tag}.stdout"))).unwrap())
        .stderr(File::create(root.join(format!("{tag}.stderr"))).unwrap());
    cmd.spawn().unwrap()
}

fn finish(mut child: Child, root: &Path, tag: &str) -> Done {
    let status = wait_bounded(&mut child, tag);
    Done {
        code: status.code(),
        stdout: fs::read_to_string(root.join(format!("{tag}.stdout"))).unwrap(),
        stderr: fs::read_to_string(root.join(format!("{tag}.stderr"))).unwrap(),
    }
}

fn run_list(root: &Path, bash: &Path, extra: &[&str]) -> Done {
    let child = start(command(root, bash, RUN_DIR, extra), root, "run-list");
    finish(child, root, "run-list")
}

fn result(root: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(root.join(RUN_DIR).join("result.json")).unwrap())
        .unwrap()
}

fn blocks(root: &Path) -> String {
    fs::read_to_string(root.join(RUN_DIR).join("blocks.txt")).unwrap()
}

/// The `result.json` row of command `id`.
fn row(result: &Value, id: &str) -> Value {
    result["commands"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == json!(id))
        .unwrap_or_else(|| panic!("no command {id} in {result}"))
        .clone()
}

fn lines(path: &Path) -> Vec<String> {
    fs::read_to_string(path)
        .unwrap_or_default()
        .lines()
        .map(str::to_string)
        .collect()
}

#[test]
fn tier_a_failing_cheap_tier_leaves_the_suite_not_run() {
    let Some((_dir, root, bash)) = setup() else {
        return;
    };
    stage(
        &root,
        RUN_DIR,
        r#"
[[command]]
id = "c1"
command = "fmt check"
source = "gate"
tier = "cheap"

[[command]]
id = "c2"
command = "lint"
source = "gate"
tier = "cheap"

[[command]]
id = "c3"
command = "the suite"
source = "gate"
tier = "suite"
"#,
        &[
            ("c1.sh", "echo 'Diff in src/a.rs:3:'\nexit 1\n"),
            ("c2.sh", "exit 0\n"),
            ("c3.sh", "touch suite-ran\nexit 0\n"),
        ],
    );
    let done = run_list(&root, &bash, &[]);
    assert_eq!(done.code, Some(1), "{}", done.stderr);
    let report = done.report();
    assert_eq!(report["stopped_after_tier"], json!("cheap"));
    assert_eq!(report["counts"]["fail"], json!(1));
    assert_eq!(report["counts"]["pass"], json!(1));
    assert_eq!(report["counts"]["not_run"], json!(1));
    let shown: Vec<&str> = report["commands"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_str().unwrap())
        .collect();
    assert_eq!(shown, ["c1", "c3"], "a passing command is not printed");
    assert!(!root.join("suite-ran").exists());
    let result = result(&root);
    assert_eq!(row(&result, "c3")["reason"], json!("tier"));
    assert!(blocks(&root).contains("not_run: the suite"));
}

#[test]
fn tier_every_command_of_a_failing_tier_still_runs() {
    let Some((_dir, root, bash)) = setup() else {
        return;
    };
    stage(
        &root,
        RUN_DIR,
        r#"
[[command]]
id = "c1"
command = "first"
tier = "cheap"

[[command]]
id = "c2"
command = "second"
tier = "cheap"
"#,
        &[("c1.sh", "exit 2\n"), ("c2.sh", "touch second-ran\n")],
    );
    let done = run_list(&root, &bash, &[]);
    assert_eq!(done.code, Some(1));
    assert!(root.join("second-ran").exists());
    let result = result(&root);
    assert_eq!(row(&result, "c1")["outcome"], json!("fail"));
    assert_eq!(row(&result, "c1")["exit"], json!(2));
    assert_eq!(row(&result, "c2")["outcome"], json!("pass"));
    assert_eq!(result["stopped_after_tier"], Value::Null);
}

#[test]
fn timeout_a_command_past_its_timeout_is_ended_with_what_it_started_and_its_lock() {
    let Some((_dir, root, bash)) = setup() else {
        return;
    };
    // A lock whose holder has exited, which the reap after a timeout removes.
    let mut gone = Command::new(&bash).args(["-c", "exit 0"]).spawn().unwrap();
    let gone_pid = gone.id();
    gone.wait().unwrap();
    fs::write(root.join("tool.lock"), format!("{gone_pid}\n")).unwrap();
    stage(
        &root,
        RUN_DIR,
        r#"
[[command]]
id = "c1"
command = "hangs"
timeout_s = 2
locks = ["tool.lock"]

[[command]]
id = "c2"
command = "after"
"#,
        &[
            ("c1.sh", "sleep 60 &\necho $! > child.pid\nwait\n"),
            ("c2.sh", "exit 0\n"),
        ],
    );
    let started = Instant::now();
    let done = run_list(&root, &bash, &[]);
    assert!(started.elapsed() < Duration::from_secs(40));
    assert_eq!(done.code, Some(1));
    let result = result(&root);
    let c1 = row(&result, "c1");
    assert_eq!(c1["outcome"], json!("timeout"));
    assert_eq!(c1["exit"], json!(124));
    assert_eq!(row(&result, "c2")["outcome"], json!("pass"));
    assert!(
        !root.join("tool.lock").exists(),
        "the dead holder's lock stays"
    );
    let exit = fs::read_to_string(root.join(RUN_DIR).join("c1.exit")).unwrap();
    assert!(exit.starts_with("EXIT=124 "), "{exit}");
    #[cfg(unix)]
    {
        let pid: u32 = fs::read_to_string(root.join("child.pid"))
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        let deadline = Instant::now() + Duration::from_secs(10);
        while alive(pid) {
            assert!(Instant::now() < deadline, "the command's child survived");
            std::thread::sleep(POLL);
        }
    }
}

#[cfg(unix)]
fn alive(pid: u32) -> bool {
    Command::new("kill")
        .args(["-0", &pid.to_string()])
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success())
}

#[test]
fn transient_a_failure_matching_a_transient_pattern_is_retried_once() {
    let Some((_dir, root, bash)) = setup() else {
        return;
    };
    stage(
        &root,
        RUN_DIR,
        r#"
transient = ["failed to write output.*[Pp]ermission denied"]

[[command]]
id = "c1"
command = "cargo build"
"#,
        &[(
            "c1.sh",
            "if [ -f tried ]; then exit 0; fi\ntouch tried\n\
             echo 'rust-lld: failed to write output x: Permission denied'\nexit 1\n",
        )],
    );
    let done = run_list(&root, &bash, &[]);
    assert_eq!(done.code, Some(0), "{}", done.stdout);
    let c1 = row(&result(&root), "c1");
    assert_eq!(c1["outcome"], json!("pass"));
    assert_eq!(c1["retried"], json!(true));
    assert_eq!(c1["retried_by"], json!("transient"));
    assert!(blocks(&root).contains("| retried: transient"));
    assert!(root.join(RUN_DIR).join("c1.first.log").is_file());
}

#[test]
fn transient_scoped_a_test_failure_matching_a_pattern_is_not_retried() {
    let Some((_dir, root, bash)) = setup() else {
        return;
    };
    stage(
        &root,
        RUN_DIR,
        r#"
transient = ["[Pp]ermission denied"]

[[command]]
id = "c1"
command = "cargo test"
runner = "libtest"
"#,
        &[(
            "c1.sh",
            "if [ -f tried ]; then exit 0; fi\ntouch tried\n\
             printf 'test a::b ... FAILED\\nopening x: Permission denied\\n\
             test result: FAILED. 0 passed; 1 failed\\n'\nexit 101\n",
        )],
    );
    let done = run_list(&root, &bash, &[]);
    assert_eq!(done.code, Some(1), "{}", done.stdout);
    let c1 = row(&result(&root), "c1");
    assert_eq!(c1["outcome"], json!("fail"));
    assert_eq!(c1["retried"], json!(false));
    assert_eq!(c1["failed_ids"], json!(["a::b"]));
    assert!(!root.join(RUN_DIR).join("c1.first.log").exists());
}

#[test]
fn transient_scoped_an_entry_pattern_retries_that_command() {
    let Some((_dir, root, bash)) = setup() else {
        return;
    };
    stage(
        &root,
        RUN_DIR,
        r#"
[[command]]
id = "c1"
command = "bun run build"
transient = ["socket hang up"]
"#,
        &[(
            "c1.sh",
            "if [ -f tried ]; then exit 0; fi\ntouch tried\necho 'Error: socket hang up'\nexit 1\n",
        )],
    );
    let done = run_list(&root, &bash, &[]);
    assert_eq!(done.code, Some(0), "{}", done.stdout);
    let c1 = row(&result(&root), "c1");
    assert_eq!(c1["outcome"], json!("pass"));
    assert_eq!(c1["retried"], json!(true));
}

#[test]
fn network_default_a_dns_failure_is_retried_without_a_pattern() {
    let Some((_dir, root, bash)) = setup() else {
        return;
    };
    stage(
        &root,
        RUN_DIR,
        r#"
[[command]]
id = "c1"
command = "dotnet restore"
"#,
        &[(
            "c1.sh",
            "if [ -f tried ]; then exit 0; fi\ntouch tried\n\
             echo 'curl: (6) Could not resolve host: api.nuget.org'\nexit 1\n",
        )],
    );
    let done = run_list(&root, &bash, &[]);
    assert_eq!(done.code, Some(0), "{}", done.stdout);
    let c1 = row(&result(&root), "c1");
    assert_eq!(c1["outcome"], json!("pass"));
    assert_eq!(c1["retried"], json!(true));
}

#[test]
fn network_default_turned_off_leaves_a_dns_failure_failed() {
    let Some((_dir, root, bash)) = setup() else {
        return;
    };
    stage(
        &root,
        RUN_DIR,
        r#"
transient_defaults = false

[[command]]
id = "c1"
command = "dotnet restore"
"#,
        &[(
            "c1.sh",
            "if [ -f tried ]; then exit 0; fi\ntouch tried\n\
             echo 'curl: (6) Could not resolve host: api.nuget.org'\nexit 1\n",
        )],
    );
    let done = run_list(&root, &bash, &[]);
    assert_eq!(done.code, Some(1), "{}", done.stdout);
    let c1 = row(&result(&root), "c1");
    assert_eq!(c1["outcome"], json!("fail"));
    assert_eq!(c1["retried"], json!(false));
}

#[test]
fn retry_once_a_second_attempt_pass_is_flaky() {
    let Some((_dir, root, bash)) = setup() else {
        return;
    };
    let script = |marker: &str| {
        format!(
            "if [ -f {marker} ]; then exit 0; fi\ntouch {marker}\necho 'timing assertion'\nexit 1\n"
        )
    };
    let (once, plain) = (script("tried-1"), script("tried-2"));
    stage(
        &root,
        RUN_DIR,
        r#"
[[command]]
id = "c1"
command = "timing sensitive"
retry = 1

[[command]]
id = "c2"
command = "no retry"
"#,
        &[("c1.sh", &once), ("c2.sh", &plain)],
    );
    let done = run_list(&root, &bash, &[]);
    assert_eq!(done.code, Some(1), "{}", done.stdout);
    let result = result(&root);
    let c1 = row(&result, "c1");
    assert_eq!(c1["outcome"], json!("flaky"));
    assert_eq!(c1["retried"], json!(true));
    assert_eq!(c1["retried_by"], json!("retry"));
    assert!(blocks(&root).contains("retried: retry\n"));
    assert!(root.join(RUN_DIR).join("c1.first.log").is_file());
    let c2 = row(&result, "c2");
    assert_eq!(c2["outcome"], json!("fail"));
    assert_eq!(c2["retried"], json!(false));
}

#[test]
fn flaky_a_failure_that_passes_its_narrow_rerun_is_flaky() {
    let Some((_dir, root, bash)) = setup() else {
        return;
    };
    stage(
        &root,
        RUN_DIR,
        r#"
[[command]]
id = "c1"
command = "cargo test"
runner = "libtest"
rerun = "printf 'test %s ... ok\ntest result: ok. 1 passed; 0 failed\n' {ids}"
"#,
        &[(
            "c1.sh",
            "printf 'test a::b ... FAILED\\ntest c::d ... ok\\n\
             test result: FAILED. 1 passed; 1 failed\\n'\nexit 101\n",
        )],
    );
    let done = run_list(&root, &bash, &[]);
    assert_eq!(done.code, Some(0), "{}", done.stdout);
    let report = done.report();
    assert_eq!(report["counts"]["flaky"], json!(1));
    let c1 = row(&result(&root), "c1");
    assert_eq!(c1["outcome"], json!("flaky"));
    assert_eq!(c1["rerun"]["exit"], json!(0));
    assert_eq!(c1["failed_ids"], json!([]));
    let run = root.join(RUN_DIR);
    assert!(
        fs::read_to_string(run.join("c1.rerun.sh"))
            .unwrap()
            .contains("'a::b'")
    );
    assert!(run.join("c1.rerun.log").is_file());
    assert_eq!(lines(&run.join("c1.log.ids")), Vec::<String>::new());
    assert_eq!(lines(&run.join("c1.log.passed")), ["a::b", "c::d"]);
    assert!(blocks(&root).contains("outcome: flaky"));
}

#[test]
fn rerun_dedup_two_entries_with_identical_filled_reruns_launch_one_rerun() {
    let Some((_dir, root, bash)) = setup() else {
        return;
    };
    let failing = "printf 'test a::b ... FAILED\\ntest result: FAILED. 0 passed; 1 failed\\n'\n\
                   exit 101\n";
    stage(
        &root,
        RUN_DIR,
        r#"
[[command]]
id = "c1"
command = "cargo test"
runner = "libtest"
rerun = "echo x >> launches; printf 'test %s ... ok\ntest result: ok. 1 passed; 0 failed\n' {ids}"

[[command]]
id = "c2"
command = "cargo test a::b"
runner = "libtest"
rerun = "echo x >> launches; printf 'test %s ... ok\ntest result: ok. 1 passed; 0 failed\n' {ids}"
"#,
        &[("c1.sh", failing), ("c2.sh", failing)],
    );
    let done = run_list(&root, &bash, &[]);
    assert_eq!(done.code, Some(0), "{} {}", done.stdout, done.stderr);
    assert_eq!(lines(&root.join("launches")), ["x"], "the rerun ran twice");
    let result = result(&root);
    for id in ["c1", "c2"] {
        let c = row(&result, id);
        assert_eq!(c["outcome"], json!("flaky"), "{c}");
        assert_eq!(c["rerun"]["exit"], json!(0), "{c}");
        assert_eq!(c["failed_ids"], json!([]), "{c}");
    }
    let run = root.join(RUN_DIR);
    assert!(!run.join("c2.rerun.sh").exists(), "c2 wrote its own rerun");
    assert_eq!(
        fs::read_to_string(run.join("c2.rerun.log")).unwrap(),
        fs::read_to_string(run.join("c1.rerun.log")).unwrap()
    );
    assert_eq!(lines(&run.join("c2.log.passed")), ["a::b"]);
}

/// A libtest script that fails `a::b` and writes a JUnit report giving that
/// case `secs` seconds.
fn failing_with_report(secs: &str) -> String {
    format!(
        "printf '<testsuites><testsuite name=\"s\">\
         <testcase name=\"a::b\" time=\"{secs}\"><failure/></testcase>\
         <testcase name=\"c::d\" time=\"900\"/></testsuite></testsuites>' > {RUN_DIR}/c1.report\n\
         printf 'test a::b ... FAILED\\ntest c::d ... ok\\n\
         test result: FAILED. 1 passed; 1 failed\\n'\nexit 101\n"
    )
}

#[test]
fn rerun_budget_a_long_failed_case_skips_the_rerun() {
    let Some((_dir, root, bash)) = setup() else {
        return;
    };
    stage(
        &root,
        RUN_DIR,
        r#"
[[command]]
id = "c1"
command = "cargo test"
runner = "libtest"
rerun = "printf 'test %s ... ok\ntest result: ok. 1 passed; 0 failed\n' {ids}"
rerun_max_s = 60
report = { path = "c1.report", format = "junit" }
"#,
        &[("c1.sh", &failing_with_report("400.2"))],
    );
    let done = run_list(&root, &bash, &[]);
    assert_eq!(done.code, Some(1), "{}", done.stdout);
    let c1 = row(&result(&root), "c1");
    assert_eq!(c1["outcome"], json!("fail"));
    assert_eq!(c1["failed_ids"], json!(["a::b"]));
    assert_eq!(c1["rerun"]["skipped"], json!("long"));
    assert_eq!(c1["rerun"]["estimate_s"], json!(401));
    assert_eq!(c1["rerun"]["exit"], json!(null));
    assert_eq!(c1["rerun"]["duration_s"], json!(0));
    assert_eq!(c1["total_s"], c1["duration_s"]);
    assert!(!root.join(RUN_DIR).join("c1.rerun.sh").exists());
    assert!(!root.join(RUN_DIR).join("c1.rerun.log").exists());
    assert!(blocks(&root).contains("→ skipped: long, estimate 401s"));
}

#[test]
fn rerun_budget_a_short_failed_case_reruns_under_a_capped_timeout() {
    let Some((_dir, root, bash)) = setup() else {
        return;
    };
    stage(
        &root,
        RUN_DIR,
        r#"
[[command]]
id = "c1"
command = "cargo test"
runner = "libtest"
timeout_s = 60
rerun = "sleep 30; echo {ids}"
rerun_max_s = 2
report = { path = "c1.report", format = "junit" }
"#,
        &[("c1.sh", &failing_with_report("0.4"))],
    );
    let started = Instant::now();
    let done = run_list(&root, &bash, &[]);
    assert!(
        started.elapsed() < Duration::from_secs(25),
        "the rerun ran uncapped"
    );
    assert_eq!(done.code, Some(1), "{}", done.stdout);
    let c1 = row(&result(&root), "c1");
    assert_eq!(c1["outcome"], json!("fail"));
    let rerun = &c1["rerun"];
    assert_eq!(rerun.get("skipped"), None);
    assert_eq!(rerun["estimate_s"], json!(1));
    assert_eq!(rerun["exit"], json!(124));
    let rerun_s = rerun["duration_s"].as_u64().unwrap();
    assert!((1..20).contains(&rerun_s), "{rerun}");
    let total_s = c1["total_s"].as_u64().unwrap();
    assert_eq!(total_s, c1["duration_s"].as_u64().unwrap() + rerun_s);
    assert!(root.join(RUN_DIR).join("c1.rerun.log").is_file());
}

#[test]
fn fix_a_failed_check_with_a_fix_form_is_fixed_and_names_what_changed() {
    let Some((_dir, root, bash)) = setup() else {
        return;
    };
    if git_available() {
        let status = Command::new("git")
            .args(["init", "-q"])
            .current_dir(&root)
            .status()
            .unwrap();
        assert!(status.success());
    }
    fs::write(root.join(".gitignore"), "run/\n*.stdout\n*.stderr\n").unwrap();
    fs::write(root.join("src.txt"), "unformatted\n").unwrap();
    stage(
        &root,
        RUN_DIR,
        r#"
[[command]]
id = "c1"
command = "fmt --check src.txt"
tier = "task"
fix = "fmt src.txt"
"#,
        &[
            (
                "c1.sh",
                "grep -q formatted src.txt && ! grep -q unformatted src.txt\n",
            ),
            ("c1.fix.sh", "echo formatted > src.txt\n"),
        ],
    );
    let done = run_list(&root, &bash, &[]);
    assert_eq!(done.code, Some(0), "{}", done.stdout);
    let report = done.report();
    assert_eq!(report["counts"]["fixed"], json!(1));
    let c1 = row(&result(&root), "c1");
    assert_eq!(c1["outcome"], json!("fixed"));
    if git_available() {
        assert_eq!(c1["paths"], json!(["src.txt"]));
    }
    assert!(blocks(&root).starts_with("outcome: pass | command: fmt --check src.txt |"));
    assert!(root.join(RUN_DIR).join("c1.fix.log").is_file());
}

#[test]
fn blocks_the_runner_writes_are_read_back_by_plan_run_gate() {
    let Some(bash) = git_bash() else {
        return;
    };
    let (_dir, root) = sandbox();
    let tasks = json!({
        "schema_version": common::TASKS_SCHEMA_VERSION,
        "milestones": [{ "id": "M", "rationale": "this one" }],
        "items": [{
            "id": 1, "ref": "row-1", "title": "Row 1", "effort": "S",
            "status": "done", "milestone": "M", "files": ["src/row1.rs"],
        }],
    });
    seed_tasks(&root, &toml::to_string(&tasks).unwrap());
    let flow = common::flow_dir(&root, TASKS_SLUG);
    fs::write(flow.join("plan.toml"), "schema_version = 2\n").unwrap();
    let run = &format!("{}/fixture/r0", tomlctl::layout::IMPLEMENT_RUNS_DIR);
    stage(
        &root,
        run,
        r#"
[[command]]
id = "c1"
command = "cargo build"

[[command]]
id = "c2"
command = "cargo test"
runner = "libtest"
"#,
        &[
            ("c1.sh", "echo built\n"),
            (
                "c2.sh",
                "printf 'test a::b ... FAILED\\ntest result: FAILED. 0 passed; 1 failed\\n'\nexit 101\n",
            ),
        ],
    );
    let child = start(command(&root, &bash, run, &[]), &root, "run-list");
    let done = finish(child, &root, "run-list");
    assert_eq!(done.code, Some(1), "{}", done.stderr);

    let blocks_file = root.join(run).join("blocks.txt");
    cli(&root)
        .args(["plan", "run", "gate", "--slug", TASKS_SLUG])
        .args(["--milestone", "M", "--round", "0", "--blocks"])
        .arg(&blocks_file)
        .assert()
        .success();
    let plan: toml::Value =
        toml::from_str(&fs::read_to_string(flow.join("plan.toml")).unwrap()).unwrap();
    let commands = plan["gate_round"][0]["commands"].as_array().unwrap();
    assert_eq!(commands.len(), 2);
    assert_eq!(commands[0]["command"].as_str(), Some("cargo build"));
    assert_eq!(commands[0]["outcome"].as_str(), Some("pass"));
    assert_eq!(commands[1]["command"].as_str(), Some("cargo test"));
    assert_eq!(commands[1]["outcome"].as_str(), Some("fail"));
    let ids: Vec<&str> = commands[1]["failed_ids"]
        .as_array()
        .unwrap()
        .iter()
        .map(|id| id.as_str().unwrap())
        .collect();
    assert_eq!(ids, ["a::b"]);
}

/// A script that fails when another holder is inside the same section.
const SECTION: &str = "if ! mkdir ../inside 2>/dev/null; then touch ../overlap; exit 1; fi\n\
                       sleep 2\nrmdir ../inside\n";

#[test]
fn lock_two_runners_holding_the_build_lock_never_overlap() {
    let Some((_dir, root, bash)) = setup() else {
        return;
    };
    for run in ["one", "two"] {
        stage(
            &root,
            &format!("runs/{run}"),
            "[[command]]\nid = \"c1\"\ncommand = \"cargo test\"\nbuild_lock = true\n",
            &[("c1.sh", SECTION)],
        );
    }
    let mut one = command(&root, &bash, "runs/one", &[]);
    one.current_dir(root.join("runs").join("one"));
    let mut two = command(&root, &bash, "runs/two", &[]);
    two.current_dir(root.join("runs").join("two"));
    let first = start(one, &root, "one");
    let second = start(two, &root, "two");
    let first = finish(first, &root, "one");
    let second = finish(second, &root, "two");
    assert_eq!(first.code, Some(0), "{}", first.stdout);
    assert_eq!(second.code, Some(0), "{}", second.stdout);
    assert!(!root.join("runs").join("overlap").exists());
}

#[test]
fn lock_wait_a_command_past_the_lock_wait_is_not_run() {
    let Some((_dir, root, bash)) = setup() else {
        return;
    };
    let path = root
        .join(tomlctl::layout::IMPLEMENT_RUNS_DIR)
        .join("build.lock");
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    let held = File::create(&path).unwrap();
    held.lock().unwrap();
    stage(
        &root,
        RUN_DIR,
        r#"
[[command]]
id = "c1"
command = "cargo clippy"
tier = "task"
build_lock = true

[[command]]
id = "c2"
command = "oxfmt --check a.ts"
tier = "task"
"#,
        &[("c1.sh", "touch clippy-ran\n"), ("c2.sh", "exit 0\n")],
    );
    let done = run_list(&root, &bash, &["--lock-wait-s", "1"]);
    drop(held);
    assert_eq!(done.code, Some(1));
    let report = done.report();
    assert_eq!(report["commands"][0]["outcome"], json!("not_run"));
    assert_eq!(report["commands"][0]["reason"], json!("lock"));
    assert!(!root.join("clippy-ran").exists());
    assert_eq!(row(&result(&root), "c2")["outcome"], json!("pass"));
}

#[test]
fn budget_a_command_past_the_budget_is_stopped_and_the_rest_not_run() {
    let Some((_dir, root, bash)) = setup() else {
        return;
    };
    stage(
        &root,
        RUN_DIR,
        r#"
[[command]]
id = "c1"
command = "slow"
tier = "task"

[[command]]
id = "c2"
command = "later"
tier = "task"
"#,
        &[("c1.sh", "sleep 60\n"), ("c2.sh", "touch later-ran\n")],
    );
    let started = Instant::now();
    let done = run_list(&root, &bash, &["--budget-s", "2"]);
    assert!(started.elapsed() < Duration::from_secs(40));
    assert_eq!(done.code, Some(1));
    let result = result(&root);
    for id in ["c1", "c2"] {
        let c = row(&result, id);
        assert_eq!(c["outcome"], json!("not_run"), "{c}");
        assert_eq!(c["reason"], json!("budget"), "{c}");
    }
    assert!(!root.join("later-ran").exists());
    assert!(
        root.join(RUN_DIR).join("c1.exit").is_file(),
        "c1 was reaped"
    );
}

#[test]
fn budget_a_rerun_the_budget_cuts_leaves_the_failure_standing() {
    let Some((_dir, root, bash)) = setup() else {
        return;
    };
    stage(
        &root,
        RUN_DIR,
        r#"
[[command]]
id = "c1"
command = "cargo test"
runner = "libtest"
rerun = "sleep 60; echo {ids}"
"#,
        &[(
            "c1.sh",
            "printf 'test a::b ... FAILED\\ntest c::d ... ok\\n\
             test result: FAILED. 1 passed; 1 failed\\n'\nexit 101\n",
        )],
    );
    let started = Instant::now();
    let done = run_list(&root, &bash, &["--budget-s", "5"]);
    assert!(started.elapsed() < Duration::from_secs(40));
    assert_eq!(done.code, Some(1), "{}", done.stdout);
    let c1 = row(&result(&root), "c1");
    assert_eq!(c1["outcome"], json!("fail"), "{c1}");
    assert_eq!(c1["reason"], json!("budget"), "{c1}");
    assert_eq!(c1["failed_ids"], json!(["a::b"]), "{c1}");
    assert_eq!(c1["exit"], json!(101), "{c1}");
    assert_eq!(c1["rerun"]["skipped"], json!("budget"), "{c1}");
    assert!(
        c1["tail"].as_str().unwrap().contains("a::b ... FAILED"),
        "{c1}"
    );
    let run = root.join(RUN_DIR);
    assert_eq!(lines(&run.join("c1.log.ids")), ["a::b"]);
    let blocks = blocks(&root);
    assert!(blocks.contains("outcome: fail\n"), "{blocks}");
    assert!(blocks.contains("cut: budget\n"), "{blocks}");
}

#[test]
fn budget_a_retry_the_budget_cuts_keeps_the_first_failure() {
    let Some((_dir, root, bash)) = setup() else {
        return;
    };
    stage(
        &root,
        RUN_DIR,
        r#"
[[command]]
id = "c1"
command = "timing sensitive"
retry = 1
"#,
        &[(
            "c1.sh",
            "if [ -f tried ]; then sleep 60; fi\ntouch tried\necho 'first failure'\nexit 1\n",
        )],
    );
    let started = Instant::now();
    let done = run_list(&root, &bash, &["--budget-s", "5"]);
    assert!(started.elapsed() < Duration::from_secs(40));
    assert_eq!(done.code, Some(1), "{}", done.stdout);
    let c1 = row(&result(&root), "c1");
    assert_eq!(c1["outcome"], json!("fail"), "{c1}");
    assert_eq!(c1["reason"], json!("budget"), "{c1}");
    assert_eq!(c1["exit"], json!(1), "{c1}");
    assert_eq!(c1["retried_by"], json!("retry"), "{c1}");
    assert!(
        c1["tail"].as_str().unwrap().contains("first failure"),
        "{c1}"
    );
    let log = fs::read_to_string(root.join(RUN_DIR).join("c1.log")).unwrap();
    assert!(log.contains("first failure"), "{log}");
}

#[test]
fn wrapper_a_log_read_runner_keeps_its_failures_beside_a_fresh_report() {
    let Some((_dir, root, bash)) = setup() else {
        return;
    };
    let vitest = r#"{"testResults":[{"name":"web/a.test.ts","assertionResults":[{"ancestorTitles":["a"],"title":"adds","status":"passed"}]}]}"#;
    let script = format!(
        "mkdir -p out\nprintf '%s' '{vitest}' > out/vitest.json\n\
         echo 'FAILED tests/test_x.py::test_x - assert 0'\n\
         echo '=========== 1 failed, 1 passed in 0.10s ==========='\nexit 1\n"
    );
    stage(
        &root,
        RUN_DIR,
        r#"
[[command]]
id = "c1"
command = "bun run gates"
runners = [
  { runner = "vitest", report = "out/vitest.json", format = "vitest-json" },
  { runner = "pytest", report = "out/py.xml" },
]
"#,
        &[("c1.sh", &script)],
    );
    let done = run_list(&root, &bash, &[]);
    assert_eq!(done.code, Some(1), "{}", done.stdout);
    let c1 = row(&result(&root), "c1");
    assert_eq!(c1["outcome"], json!("fail"), "{c1}");
    let failed = c1["failed_ids"].as_array().unwrap();
    assert!(
        failed.contains(&json!("tests/test_x.py::test_x")),
        "the log-read runner's failure was dropped: {c1}"
    );
    let run = root.join(RUN_DIR);
    assert!(
        lines(&run.join("c1.log.ids")).contains(&"tests/test_x.py::test_x".to_string()),
        "{:?}",
        lines(&run.join("c1.log.ids"))
    );
    assert!(blocks(&root).contains("tests/test_x.py::test_x"));
}

#[test]
fn cwd_every_script_runs_from_the_directory_cwd_names() {
    let Some((_dir, root, bash)) = setup() else {
        return;
    };
    fs::create_dir_all(root.join("base")).unwrap();
    stage(
        &root,
        RUN_DIR,
        "[[command]]\nid = \"c1\"\ncommand = \"where\"\n",
        &[("c1.sh", "touch here\n")],
    );
    let done = run_list(&root, &bash, &["--cwd", "base"]);
    assert_eq!(done.code, Some(0), "{}", done.stdout);
    assert!(root.join("base").join("here").exists());
    assert!(!root.join("here").exists());
}

#[test]
fn cleanup_an_entry_runs_after_a_failed_tier_and_writes_no_block() {
    let Some((_dir, root, bash)) = setup() else {
        return;
    };
    stage(
        &root,
        RUN_DIR,
        r#"
[[command]]
id = "c1"
command = "cheap"
tier = "cheap"

[[command]]
id = "c2"
command = "suite"
tier = "suite"

[[command]]
id = "c3"
command = "clean up"
tier = "cleanup"
source = "base-cleanup"
"#,
        &[
            ("c1.sh", "exit 1\n"),
            ("c2.sh", "exit 0\n"),
            ("c3.sh", "touch cleaned\nexit 3\n"),
        ],
    );
    let done = run_list(&root, &bash, &[]);
    assert_eq!(done.code, Some(1));
    assert!(root.join("cleaned").exists());
    let result = result(&root);
    assert_eq!(row(&result, "c2")["reason"], json!("tier"));
    assert_eq!(row(&result, "c3")["outcome"], json!("fail"));
    let text = blocks(&root);
    assert!(!text.contains("clean up"), "{text}");
    assert!(text.contains("not_run: suite"), "{text}");
}

#[test]
fn skip_an_entry_runs_nothing_and_holds_its_place_in_the_blocks() {
    let Some((_dir, root, bash)) = setup() else {
        return;
    };
    stage(
        &root,
        RUN_DIR,
        r#"
[[command]]
id = "c1"
command = "cargo nextest run"
skip = true

[[command]]
id = "c2"
command = "cargo clippy"
"#,
        &[("c1.sh", "touch skipped-ran\n"), ("c2.sh", "exit 1\n")],
    );
    let done = run_list(&root, &bash, &[]);
    assert_eq!(done.code, Some(1));
    assert!(!root.join("skipped-ran").exists());
    let text = blocks(&root);
    assert!(
        text.starts_with("skip: cargo nextest run\n\ncommand: cargo clippy\noutcome: fail\n"),
        "{text}"
    );
    assert_eq!(row(&result(&root), "c1")["reason"], json!("skip"));
}

#[test]
fn skip_a_base_list_answers_its_failing_commands_one_for_one() {
    let Some((_dir, root, bash)) = setup() else {
        return;
    };
    stage(
        &root,
        RUN_DIR,
        r#"
[[command]]
id = "c1"
command = "first"
skip = true

[[command]]
id = "c2"
command = "second"

[[command]]
id = "c3"
command = "rm -rf target/base"
tier = "cleanup"
source = "base-cleanup"
"#,
        &[
            ("c1.sh", "exit 0\n"),
            ("c2.sh", "exit 1\n"),
            ("c3.sh", "exit 0\n"),
        ],
    );
    run_list(&root, &bash, &[]);
    let text = blocks(&root);
    let opened: Vec<&str> = text
        .lines()
        .filter(|l| l.starts_with("skip: ") || l.starts_with("command: "))
        .collect();
    assert_eq!(opened, ["skip: first", "command: second"]);
}

const SETUP_LIST: &str = r#"
[[command]]
id = "c1"
command = "dotnet build App.sln"
tier = "setup"
source = "gate"

[[command]]
id = "c2"
command = "dotnet test App.sln --no-build"
source = "gate"

[[command]]
id = "c3"
command = "rm -rf target/base"
tier = "cleanup"
source = "base-cleanup"
"#;

#[test]
fn narrow_build_setup_failure_leaves_every_later_entry_not_run() {
    let Some((_dir, root, bash)) = setup() else {
        return;
    };
    stage(
        &root,
        RUN_DIR,
        SETUP_LIST,
        &[
            ("c1.sh", "exit 1\n"),
            ("c2.sh", "touch tested\nexit 0\n"),
            ("c3.sh", "touch cleaned\nexit 0\n"),
        ],
    );
    let done = run_list(&root, &bash, &[]);
    assert_eq!(done.code, Some(1));
    assert!(!root.join("tested").exists());
    assert!(root.join("cleaned").exists());
    let result = result(&root);
    assert_eq!(row(&result, "c2")["outcome"], json!("not_run"));
    assert_eq!(row(&result, "c2")["reason"], json!("tier"));
    let text = blocks(&root);
    assert!(!text.contains("dotnet build"), "{text}");
    assert!(
        text.contains("not_run: dotnet test App.sln --no-build"),
        "{text}"
    );
}

#[test]
fn narrow_build_setup_pass_writes_no_block_and_the_rest_line_up() {
    let Some((_dir, root, bash)) = setup() else {
        return;
    };
    stage(
        &root,
        RUN_DIR,
        SETUP_LIST,
        &[
            ("c1.sh", "exit 0\n"),
            ("c2.sh", "exit 1\n"),
            ("c3.sh", "exit 0\n"),
        ],
    );
    run_list(&root, &bash, &[]);
    let text = blocks(&root);
    assert!(!text.contains("dotnet build"), "{text}");
    assert!(
        text.starts_with("command: dotnet test App.sln --no-build\noutcome: fail\n"),
        "{text}"
    );
}

/// Waits, bounded, until `ready` answers true for the parsed `file` of the
/// run directory, and returns that value.
fn wait_for(root: &Path, file: &str, what: &str, ready: impl Fn(&Value) -> bool) -> Value {
    let deadline = Instant::now() + BOUND;
    loop {
        let read = fs::read_to_string(root.join(RUN_DIR).join(file))
            .ok()
            .and_then(|text| serde_json::from_str::<Value>(&text).ok());
        if let Some(value) = read.filter(|v| ready(v)) {
            return value;
        }
        assert!(Instant::now() < deadline, "{what} within {BOUND:?}");
        std::thread::sleep(POLL);
    }
}

#[test]
fn killed_a_runner_killed_after_its_second_command_leaves_both_passes_recorded() {
    let Some((_dir, root, bash)) = setup() else {
        return;
    };
    let git = git_available();
    if git {
        let init = git_command(&root).args(["init", "-q"]).status().unwrap();
        assert!(init.success());
    }
    stage(
        &root,
        RUN_DIR,
        r#"
[[command]]
id = "c1"
command = "first"
tier = "cheap"

[[command]]
id = "c2"
command = "second"
tier = "cheap"

[[command]]
id = "c3"
command = "hangs"

[[command]]
id = "c4"
command = "never reached"
"#,
        &[
            ("c1.sh", "exit 0\n"),
            ("c2.sh", "exit 0\n"),
            ("c3.sh", "sleep 60\n"),
            ("c4.sh", "touch c4-ran\n"),
        ],
    );
    let mut cmd = command(&root, &bash, RUN_DIR, &[]);
    cmd.env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE");
    let mut child = start(cmd, &root, "killed");
    wait_for(&root, "result.json", "c2 recorded", |r| {
        r["commands"][1]["outcome"] == json!("pass")
    });
    let pid = root.join(RUN_DIR).join("c3.pid");
    let deadline = Instant::now() + BOUND;
    while !pid.is_file() {
        assert!(Instant::now() < deadline, "c3 never started");
        std::thread::sleep(POLL);
    }
    child.kill().unwrap();
    child.wait().unwrap();
    let reaped = cli(&root)
        .args(["gate", "reap", "--run-dir", RUN_DIR])
        .output()
        .unwrap();
    assert!(reaped.status.success(), "{reaped:?}");

    let result = result(&root);
    assert_eq!(result["state"], json!("running"), "{result}");
    for id in ["c1", "c2"] {
        assert_eq!(row(&result, id)["outcome"], json!("pass"), "{result}");
    }
    for id in ["c3", "c4"] {
        let c = row(&result, id);
        assert_eq!(c["outcome"], json!("not_run"), "{c}");
        assert_eq!(c["reason"], json!("stopped"), "{c}");
        assert_eq!(c["tree"], Value::Null, "{c}");
    }
    assert!(!root.join("c4-ran").exists());
    if git {
        let tree = row(&result, "c1")["tree"].clone();
        assert_eq!(tree.as_str().map(str::len), Some(64), "{result}");
        assert_eq!(row(&result, "c2")["tree"], tree, "an unchanged tree");
    }
    let text = blocks(&root);
    assert_eq!(
        text.matches("outcome: pass | command: ").count(),
        2,
        "{text}"
    );
    assert!(text.ends_with("not_run: hangs; never reached\n"), "{text}");
}

/// A git work tree at `root` whose scripts leave their marks under the
/// ignored `marks/`, and a finished prior run in `runs/r1`: `first` and
/// `second` pass, `failing` fails. None where git or bash is missing.
fn resume_setup() -> Option<(tempfile::TempDir, PathBuf, PathBuf)> {
    let (dir, root, bash) = setup()?;
    if !git_available() {
        return None;
    }
    let init = git_command(&root).args(["init", "-q"]).status().unwrap();
    assert!(init.success());
    fs::write(root.join(".gitignore"), "marks/\n*.stdout\n*.stderr\n").unwrap();
    fs::create_dir_all(root.join("marks")).unwrap();
    stage(
        &root,
        "runs/r1",
        r#"
[[command]]
id = "c1"
command = "first"
tier = "cheap"

[[command]]
id = "c2"
command = "second"
runner = "libtest"

[[command]]
id = "c3"
command = "failing"
"#,
        &[
            ("c1.sh", "echo first ran\n"),
            (
                "c2.sh",
                "printf 'test a::b ... ok\\ntest result: ok. 1 passed; 0 failed\\n'\n",
            ),
            ("c3.sh", "exit 1\n"),
        ],
    );
    let prior = git_free(command(&root, &bash, "runs/r1", &[]));
    let prior = finish(start(prior, &root, "prior"), &root, "prior");
    assert_eq!(prior.code, Some(1), "{}", prior.stderr);
    Some((dir, root, bash))
}

/// `cmd` with no git variable a calling hook may have set.
fn git_free(mut cmd: Command) -> Command {
    cmd.env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE");
    cmd
}

/// The resumed run in `runs/r2`: `first` as before, `second` under another
/// runner, `failing` and a new command, each script marking that it ran.
fn stage_resumed(root: &Path) {
    stage(
        root,
        "runs/r2",
        r#"
[[command]]
id = "n1"
command = "first"
tier = "cheap"

[[command]]
id = "n2"
command = "second"
runner = "nextest"

[[command]]
id = "n3"
command = "failing"

[[command]]
id = "n4"
command = "new"
"#,
        &[
            ("n1.sh", "touch marks/n1\n"),
            ("n2.sh", "touch marks/n2\n"),
            ("n3.sh", "touch marks/n3\n"),
            ("n4.sh", "touch marks/n4\n"),
        ],
    );
}

fn resumed(root: &Path, bash: &Path) -> (Done, Value) {
    let cmd = git_free(command(root, bash, "runs/r2", &["--resume", "runs/r1"]));
    let done = finish(start(cmd, root, "resumed"), root, "resumed");
    let text = fs::read_to_string(root.join("runs/r2/result.json")).unwrap();
    (done, serde_json::from_str(&text).unwrap())
}

#[test]
fn resume_credits_each_matching_pass_and_reruns_the_rest() {
    let Some((_dir, root, bash)) = resume_setup() else {
        return;
    };
    stage_resumed(&root);
    let (done, result) = resumed(&root, &bash);
    assert_eq!(done.code, Some(0), "{} {}", done.stdout, done.stderr);

    let n1 = row(&result, "n1");
    assert_eq!(n1["outcome"], json!("pass"), "{n1}");
    assert!(
        n1["credited_from"].as_str().unwrap().ends_with("runs/r1"),
        "{n1}"
    );
    assert!(!root.join("marks/n1").exists(), "a credited pass ran again");
    let run = root.join("runs/r2");
    assert_eq!(
        fs::read_to_string(run.join("n1.log")).unwrap().trim(),
        "first ran"
    );
    assert!(run.join("n1.log.ids").is_file());
    assert!(run.join("n1.log.passed").is_file());
    assert!(
        n1["log"].as_str().unwrap().ends_with("runs/r2/n1.log"),
        "{n1}"
    );
    for id in ["n2", "n3", "n4"] {
        let c = row(&result, id);
        assert_eq!(c["outcome"], json!("pass"), "{c}");
        assert_eq!(c["credited_from"], Value::Null, "{c}");
        assert!(root.join("marks").join(id).exists(), "{id} did not run");
    }
    let progress: Value =
        serde_json::from_str(&fs::read_to_string(run.join("progress.json")).unwrap()).unwrap();
    assert!(
        progress["commands"][0]["credited_from"].is_string(),
        "{progress}"
    );
    assert_eq!(progress["commands"][1]["credited_from"], Value::Null);
}

#[test]
fn resume_a_changed_tree_credits_nothing() {
    let Some((_dir, root, bash)) = resume_setup() else {
        return;
    };
    fs::write(root.join("src.txt"), "changed after the stop\n").unwrap();
    stage_resumed(&root);
    let (done, result) = resumed(&root, &bash);
    assert_eq!(done.code, Some(0), "{} {}", done.stdout, done.stderr);
    for id in ["n1", "n2", "n3", "n4"] {
        let c = row(&result, id);
        assert_eq!(c["credited_from"], Value::Null, "{c}");
        assert!(root.join("marks").join(id).exists(), "{id} did not run");
    }

    let own = git_free(command(&root, &bash, "runs/r2", &["--resume", "runs/r2"]));
    let refused = finish(start(own, &root, "own"), &root, "own");
    assert_ne!(
        refused.code,
        Some(0),
        "resuming from the run's own directory"
    );
}

#[test]
fn progress_a_running_gate_publishes_its_progress_and_overrun() {
    let Some((_dir, root, bash)) = setup() else {
        return;
    };
    stage(
        &root,
        RUN_DIR,
        r#"
[[command]]
id = "c1"
command = "slow"
expected_s = 1
timeout_s = 60

[[command]]
id = "c2"
command = "quick"
"#,
        &[("c1.sh", "sleep 7\n"), ("c2.sh", "exit 0\n")],
    );
    let child = start(command(&root, &bash, RUN_DIR, &[]), &root, "progress");
    let running = wait_for(&root, "progress.json", "an overrun heartbeat", |p| {
        p["current"]["overrun"] == json!(true)
    });
    assert_eq!(running["schema"], json!(1));
    assert_eq!(running["kind"], json!("gate-run-list"));
    assert_eq!(running["state"], json!("running"));
    assert!(running["pid"].as_u64().is_some(), "{running}");
    assert!(running["updated_at"].as_str().is_some(), "{running}");
    assert_eq!(running["total"], json!(2));
    assert_eq!(running["finished"], json!(0));
    assert_eq!(running["counts"]["pending"], json!(2));
    let current = &running["current"];
    assert_eq!(current["id"], json!("c1"));
    assert_eq!(current["command"], json!("slow"));
    assert_eq!(current["phase"], json!("run"));
    assert_eq!(current["timeout_s"], json!(60));
    assert_eq!(current["expected_s"], json!(1));
    assert!(current["elapsed_s"].as_u64().unwrap() >= 2, "{current}");
    assert!(
        current["log"].as_str().unwrap().ends_with("c1.log"),
        "{current}"
    );
    assert_eq!(running["commands"][0]["state"], json!("running"));
    assert_eq!(running["commands"][1]["state"], json!("pending"));

    let done = finish(child, &root, "progress");
    assert_eq!(done.code, Some(0), "{}", done.stderr);
    let text = fs::read_to_string(root.join(RUN_DIR).join("progress.json")).unwrap();
    let last: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(last["state"], json!("done"));
    assert_eq!(last["finished"], json!(2));
    assert_eq!(last["counts"]["pass"], json!(2));
    assert_eq!(last["counts"]["pending"], json!(0));
    assert_eq!(last["current"], Value::Null);
    assert_eq!(last["commands"][0]["expected_s"], json!(1));
    assert_eq!(last["commands"][1]["state"], json!("pass"));
    assert_eq!(result(&root)["state"], json!("done"));
}
