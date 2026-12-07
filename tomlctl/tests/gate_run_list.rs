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

use crate::common::{TASKS_SLUG, cli, git_available, git_bash, sandbox, seed_tasks};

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
    assert!(blocks(&root).contains("| retried: transient"));
    assert!(root.join(RUN_DIR).join("c1.first.log").is_file());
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
        "schema_version": 2,
        "checkpoints": [{ "id": "M", "rationale": "this one" }],
        "items": [{
            "id": 1, "ref": "row-1", "title": "Row 1", "effort": "S",
            "status": "done", "checkpoint": "M", "files": ["src/row1.rs"],
        }],
    });
    seed_tasks(&root, &toml::to_string(&tasks).unwrap());
    let flow = root.join(".claude").join("flows").join(TASKS_SLUG);
    fs::write(flow.join("plan.toml"), "schema_version = 2\n").unwrap();
    let run = ".implement-v2-runs/fixture/r0";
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
    let path = root.join(".implement-v2-runs").join("build.lock");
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
