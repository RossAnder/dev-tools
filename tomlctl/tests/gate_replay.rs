//! The early checks replayed on an invented plan, `fixtures/gate_replay/`:
//! a milestone of seven gates and fifty narrow test checks gets a gate list
//! of its gates and one proof per check; wrapped web checks become proofs
//! only through a gates config entry; a format slip, a lint failure and a
//! failing own test are caught by `plan task-check`; a fail-fast suite gate
//! shows every failure in one run; and a base rerun tells a broken test from
//! an environmental failure. Tools are shell scripts, `cargo` among them, and
//! every wait is bounded.

use std::cell::Cell;
use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::common::{git_available, git_bash, git_command, hex_digest, sandbox, stage_tasks_flow};

const SLUG: &str = "gate-replay";
const RUNS: &str = ".implement-runs/gate-replay";
const BOUND: Duration = Duration::from_secs(120);

const FMT: &str = "cargo fmt --all -- --check";
const CLIPPY: &str = "cargo clippy --workspace --all-targets -- -D warnings";
const SUITE: &str = "cargo nextest run";
const DOC: &str = "cargo test --doc";
const WEB_TEST: &str = "bun run --cwd web test";
const WEB_LINT: &str = "bun run --cwd web lint";
const WEB_TYPES: &str = "bun run --cwd web typecheck";
const SMOKE: &str = "sh tools/smoke.sh";
const WEB_FILE_CHECK: &str = "bun run --cwd web test src/cart/total.test.ts";
const WEB_PIPE_CHECK: &str =
    "bun run --cwd web test -t 'cart total' 2>&1 | grep -Eq 'Tests +[0-9]+ passed'";

const POSTING: &str = "crates/ledger-core/src/posting.rs";
const POSTING_TESTS: &str = "crates/ledger-core/tests/posting.rs";
const BALANCE: &str = "crates/ledger-core/src/balance.rs";
const FRESH: &str = "crates/ledger-core/src/fresh.rs";
const POSTING_CASES: &str = "posting::rejects_unbalanced pass\n\
                             posting::accepts_balanced pass\n\
                             posting::keeps_entry_order pass\n\
                             posting::splits_by_account pass\n\
                             posting::rounds_half_even pass\n";

fn fixture(rel: &str) -> String {
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join("gate_replay")
        .join(rel);
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()))
}

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

struct Done {
    code: Option<i32>,
    stdout: String,
    stderr: String,
}

impl Done {
    fn json(&self) -> Value {
        serde_json::from_str(self.stdout.trim()).unwrap_or_else(|e| {
            panic!(
                "no JSON report ({e}); stdout {:?}, stderr {:?}",
                self.stdout, self.stderr
            )
        })
    }

    fn ok(self) -> Value {
        assert_eq!(self.code, Some(0), "{}{}", self.stdout, self.stderr);
        self.json()
    }
}

/// A repository holding the fixture's task store, gates config and tools,
/// with `bin/` first on the PATH every call sees and each tool call appended
/// to `calls`, outside the repository.
struct Replay {
    _dir: tempfile::TempDir,
    _outside: tempfile::TempDir,
    root: PathBuf,
    outside: PathBuf,
    calls: PathBuf,
    spawned: Cell<u32>,
}

fn replay() -> Replay {
    let (dir, root) = sandbox();
    let outside_dir = tempfile::tempdir().unwrap();
    let outside = outside_dir.path().canonicalize().unwrap();
    fs::write(
        root.join(".gitignore"),
        format!("{}/\n.claude/\n", tomlctl::layout::IMPLEMENT_RUNS_DIR),
    )
    .unwrap();
    put(&root, ".claude/gates.toml", &fixture("gates.toml"));
    for rel in [
        "bin/cargo",
        "tools/fmt.sh",
        "tools/lint.sh",
        "tools/smoke.sh",
    ] {
        put(&root, rel, &fixture(rel));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(root.join("bin/cargo"), fs::Permissions::from_mode(0o755)).unwrap();
    }
    put(&root, "cases.txt", POSTING_CASES);
    let store = stage_tasks_flow(
        &root,
        SLUG,
        "docs/flows/gate-replay/brief.md",
        Some(&fixture("tasks.toml")),
    );
    fs::write(store.with_file_name("plan.toml"), "schema_version = 2\n").unwrap();
    Replay {
        _dir: dir,
        _outside: outside_dir,
        calls: outside.join("calls.log"),
        root,
        outside,
        spawned: Cell::new(0),
    }
}

impl Replay {
    fn path_var(&self) -> OsString {
        let inherited = std::env::var_os("PATH").unwrap_or_default();
        let dirs = std::iter::once(self.root.join("bin")).chain(std::env::split_paths(&inherited));
        std::env::join_paths(dirs).unwrap()
    }

    /// One tomlctl call as a real process, its output in files outside the
    /// repository; `service` sets the variable the smoke check needs.
    fn run(&self, args: &[&str], service: bool) -> Done {
        let n = self.spawned.get() + 1;
        self.spawned.set(n);
        let out = self.outside.join(format!("call-{n}.stdout"));
        let err = self.outside.join(format!("call-{n}.stderr"));
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_tomlctl"));
        cmd.env("TOMLCTL_ROOT", &self.root)
            .env("TOMLCTL_LOCK_TIMEOUT", "5")
            .env("PATH", self.path_var())
            .env("REPLAY_CALLS", &self.calls)
            .env_remove("REPLAY_SERVICE_URL")
            .current_dir(&self.root)
            .stdin(Stdio::null())
            .stdout(File::create(&out).unwrap())
            .stderr(File::create(&err).unwrap())
            .args(args);
        if service {
            cmd.env("REPLAY_SERVICE_URL", "http://127.0.0.1:9");
        }
        let mut child = cmd.spawn().unwrap();
        let deadline = Instant::now() + BOUND;
        let status = loop {
            if let Some(status) = child.try_wait().unwrap() {
                break status;
            }
            if Instant::now() >= deadline {
                let _ = child.kill();
                let _ = child.wait();
                panic!("tomlctl {args:?} did not finish within {BOUND:?}");
            }
            std::thread::sleep(Duration::from_millis(100));
        };
        Done {
            code: status.code(),
            stdout: fs::read_to_string(out).unwrap(),
            stderr: fs::read_to_string(err).unwrap(),
        }
    }

    fn gate_list(&self, milestone: &str, extra: &[&str]) -> Value {
        let mut args = vec![
            "plan",
            "emit",
            "gate-list",
            "--slug",
            SLUG,
            "--milestone",
            milestone,
        ];
        args.extend(extra);
        self.run(&args, false).ok()
    }

    fn task_check(&self, task: u32, bash: &Path) -> Done {
        let task = task.to_string();
        let bash = bash.to_string_lossy();
        self.run(
            &[
                "plan",
                "task-check",
                "--slug",
                SLUG,
                "--task",
                &task,
                "--shell",
                &bash,
            ],
            false,
        )
    }

    fn run_list(&self, run_dir: &str, bash: &Path, extra: &[&str], service: bool) -> Done {
        let bash = bash.to_string_lossy();
        let mut args = vec!["gate", "run-list", "--run-dir", run_dir, "--shell", &bash];
        args.extend(extra);
        self.run(&args, service)
    }

    fn record(&self, extra: &[&str]) -> Value {
        self.record_in("R", extra)
    }

    fn record_in(&self, milestone: &str, extra: &[&str]) -> Value {
        let mut args = vec![
            "plan",
            "run",
            "gate",
            "--slug",
            SLUG,
            "--milestone",
            milestone,
            "--round",
            "0",
        ];
        args.extend(extra);
        self.run(&args, false).ok()
    }

    /// The `[[gate_round]]` tables of the flow's plan store.
    fn gate_rounds(&self) -> Vec<toml::Value> {
        let plan: toml::Value =
            toml::from_str(&self.read(".claude/flows/gate-replay/plan.toml")).unwrap();
        plan.get("gate_round")
            .and_then(toml::Value::as_array)
            .cloned()
            .unwrap_or_default()
    }

    fn read(&self, rel: &str) -> String {
        fs::read_to_string(self.root.join(rel)).unwrap()
    }

    fn result(&self, rel: &str) -> Value {
        serde_json::from_str(&self.read(rel)).unwrap()
    }

    fn calls(&self) -> Vec<String> {
        fs::read_to_string(&self.calls)
            .unwrap_or_default()
            .lines()
            .map(str::to_string)
            .collect()
    }

    /// Commits every file not ignored, so `HEAD` holds the work before the
    /// milestone.
    fn commit(&self) {
        for args in [
            &["add", "-A"][..],
            &["commit", "-q", "-m", "before the milestone"],
        ] {
            let out = git_command(&self.root)
                .args(["-c", "user.name=t", "-c", "user.email=t@example.com"])
                .args(["-c", "commit.gpgsign=false"])
                .args(args)
                .output()
                .unwrap();
            assert!(
                out.status.success(),
                "git {args:?}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
        }
    }
}

/// Each row of `milestone` in the fixture, with its files and its count of
/// accept checks.
fn rows(milestone: &str) -> Vec<(u32, Vec<String>, usize)> {
    let store: toml::Value = toml::from_str(&fixture("tasks.toml")).unwrap();
    let specs = store["specs"].as_array().unwrap();
    store["items"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|item| item["milestone"].as_str() == Some(milestone))
        .map(|item| {
            let spec = specs
                .iter()
                .find(|spec| spec["ref"] == item["ref"])
                .unwrap();
            (
                u32::try_from(item["id"].as_integer().unwrap()).unwrap(),
                item["files"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|f| f.as_str().unwrap().to_string())
                    .collect(),
                spec["accept"].as_array().unwrap().len(),
            )
        })
        .collect()
}

/// The digest `plan task-check` takes over `files`, each a plain file.
fn files_digest(root: &Path, files: &[String]) -> String {
    let sorted: BTreeSet<&String> = files.iter().collect();
    let mut bytes = Vec::new();
    for file in sorted {
        bytes.extend_from_slice(file.as_bytes());
        bytes.push(0);
        if let Ok(content) = fs::read(root.join(file)) {
            bytes.extend_from_slice(&content);
            bytes.push(0);
        }
    }
    hex_digest(&bytes)
}

/// Writes every file of milestone B, then for each row but `except` the
/// result a worker's passing `plan task-check` call leaves, one passed check
/// per check the call lists. Returns the checks `except` would run.
fn pass_every_row(replay: &Replay, except: Option<u32>) -> Vec<Value> {
    let mut left = Vec::new();
    for (_, files, _) in rows("B") {
        for file in &files {
            put(&replay.root, file, &format!("// {file}\n"));
        }
    }
    for (task, files, _) in rows("B") {
        let id = task.to_string();
        let listed = replay
            .run(
                &[
                    "plan",
                    "task-check",
                    "--slug",
                    SLUG,
                    "--task",
                    &id,
                    "--list",
                ],
                false,
            )
            .ok();
        let checks: Vec<Value> = listed["checks"].as_array().unwrap().clone();
        if Some(task) == except {
            left = checks;
            continue;
        }
        let ran: Vec<Value> = checks
            .iter()
            .map(|check| {
                json!({
                    "id": check["id"],
                    "kind": check["kind"],
                    "accept": check["accept"],
                    "command": check["command"],
                    "outcome": "pass",
                    "summary": "",
                    "failed_ids": [],
                    "paths": [],
                    "tail": "",
                })
            })
            .collect();
        let digest = files_digest(&replay.root, &files);
        let outcome = if ran.is_empty() { "no_checks" } else { "pass" };
        put(
            &replay.root,
            &format!("{RUNS}/checks/task-{task}/task-result.json"),
            &json!({ "task": task, "digest": digest, "outcome": outcome, "checks": ran })
                .to_string(),
        );
    }
    left
}

/// Each command's `(command, tier)`, less the pending task tier.
fn gates_of(out: &Value) -> Vec<(String, String)> {
    out["commands"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|entry| entry["tier"] != "task")
        .map(|entry| {
            (
                entry["command"].as_str().unwrap().to_string(),
                entry["tier"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

/// Each command's `(command, source)`, less the pending task tier.
fn sources_of(out: &Value) -> Vec<(String, String)> {
    out["commands"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|entry| entry["tier"] != "task")
        .map(|entry| {
            (
                entry["command"].as_str().unwrap().to_string(),
                entry["source"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

fn pairs(items: &[(&str, &str)]) -> Vec<(String, String)> {
    items
        .iter()
        .map(|(a, b)| ((*a).to_string(), (*b).to_string()))
        .collect()
}

fn seven_gates() -> Vec<(String, String)> {
    pairs(&[
        (FMT, "cheap"),
        (CLIPPY, "cheap"),
        (WEB_LINT, "cheap"),
        (WEB_TYPES, "cheap"),
        (SUITE, "suite"),
        (DOC, "suite"),
        (WEB_TEST, "suite"),
    ])
}

#[test]
fn gate_list_the_fifty_check_milestone_is_its_seven_gates_and_one_proof_per_check() {
    let replay = replay();
    pass_every_row(&replay, None);

    let out = replay.gate_list("B", &[]);

    let commands = out["commands"].as_array().unwrap();
    assert_eq!(commands.len(), 7, "{out}");
    assert_eq!(gates_of(&out), seven_gates(), "cheap before suite: {out}");
    assert!(
        commands.iter().all(|entry| entry["source"] == "gate"),
        "{out}"
    );
    let expected: BTreeSet<(u64, u64)> = rows("B")
        .iter()
        .flat_map(|(task, _, count)| (0..*count).map(move |index| (u64::from(*task), index as u64)))
        .collect();
    assert_eq!(expected.len(), 50);
    let proofs = out["proofs"].as_array().unwrap();
    let proved: BTreeSet<(u64, u64)> = proofs
        .iter()
        .map(|proof| {
            (
                proof["task"].as_u64().unwrap(),
                proof["accept"].as_u64().unwrap(),
            )
        })
        .collect();
    assert_eq!(proofs.len(), 50, "one proof per narrow check: {out}");
    assert_eq!(proved, expected, "{out}");
    assert!(
        proofs.iter().all(|proof| proof["gate"] == SUITE),
        "every proof is read from the whole nextest run: {out}"
    );
    assert_eq!(out["skipped"], json!([]), "{out}");
}

#[test]
fn gate_list_a_row_without_a_task_check_result_has_its_checks_in_tier_task() {
    let replay = replay();
    let left = pass_every_row(&replay, Some(4));

    let out = replay.gate_list("B", &[]);

    let pending: Vec<(String, String)> = out["commands"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|entry| entry["tier"] == "task")
        .map(|entry| {
            (
                entry["command"].as_str().unwrap().to_string(),
                entry["source"].as_str().unwrap().to_string(),
            )
        })
        .collect();
    let expected: Vec<(String, String)> = left
        .iter()
        .map(|check| {
            (
                check["command"].as_str().unwrap().to_string(),
                format!("task:4:{}", check["id"].as_str().unwrap()),
            )
        })
        .collect();
    assert_eq!(left.len(), 7, "a format, a lint and five tests: {left:?}");
    assert_eq!(pending, expected, "{out}");
    assert_eq!(
        out["commands"][0]["tier"], "task",
        "the task tier runs first: {out}"
    );
    assert_eq!(gates_of(&out), seven_gates(), "{out}");
    assert_eq!(out["proofs"].as_array().unwrap().len(), 50, "{out}");
}

#[test]
fn gate_list_wrapped_web_checks_become_proofs_only_with_a_gates_config_entry() {
    let replay = replay();

    let without = replay.gate_list("W", &[]);

    assert!(without.get("proofs").is_none(), "{without}");
    assert_eq!(
        sources_of(&without),
        pairs(&[
            (WEB_LINT, "gate"),
            (WEB_TEST, "gate"),
            (WEB_FILE_CHECK, "accept:11:0"),
            (WEB_PIPE_CHECK, "accept:11:1"),
        ]),
        "an unrecognised wrapped command proves nothing: {without}"
    );

    let config = format!(
        "{}\n{}",
        fixture("gates.toml"),
        fixture("gates-web-test.toml")
    );
    put(&replay.root, ".claude/gates.toml", &config);
    let with = replay.gate_list("W", &[]);

    let proofs = with["proofs"].as_array().unwrap();
    assert_eq!(proofs.len(), 1, "{with}");
    assert_eq!(proofs[0]["task"], 11, "{with}");
    assert_eq!(proofs[0]["accept"], 0, "the check that adds a file: {with}");
    assert_eq!(proofs[0]["gate"], WEB_TEST, "{with}");
    assert!(
        proofs[0]["pattern"]
            .as_str()
            .is_some_and(|pattern| pattern.contains("total")),
        "{with}"
    );
    assert_eq!(
        sources_of(&with),
        pairs(&[
            (WEB_LINT, "gate"),
            (WEB_TEST, "gate"),
            (WEB_PIPE_CHECK, "accept:11:1"),
        ]),
        "the check that ends in a pipe into grep stays a command: {with}"
    );
}

/// The `task-result.json` check of `kind` for accept entry `accept`, or the first
/// of that kind when `accept` is none.
fn check_of(result: &Value, kind: &str, accept: Option<u64>) -> Value {
    result["checks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["kind"] == kind && accept.is_none_or(|index| c["accept"] == index))
        .unwrap_or_else(|| panic!("no {kind} check in {result}"))
        .clone()
}

const TASK_ONE_RESULT: &str = ".implement-runs/gate-replay/checks/task-1/task-result.json";

#[test]
fn early_a_format_slip_in_a_new_file_is_fixed_by_the_task_check() {
    let Some(bash) = git_bash() else {
        return;
    };
    let replay = replay();
    put(&replay.root, POSTING, "pub fn post() {}  \n");
    put(
        &replay.root,
        POSTING_TESTS,
        "#[test]\nfn rejects_unbalanced() {}\n",
    );

    let done = replay.task_check(1, &bash);

    assert_eq!(done.code, Some(0), "{}{}", done.stdout, done.stderr);
    assert_eq!(replay.read(POSTING), "pub fn post() {}\n");
    let result = replay.result(TASK_ONE_RESULT);
    assert_eq!(
        check_of(&result, "format", None)["outcome"],
        "fixed",
        "{result}"
    );
    assert_eq!(
        check_of(&result, "lint", None)["outcome"],
        "pass",
        "{result}"
    );
    for index in 0..5 {
        assert_eq!(
            check_of(&result, "test", Some(index))["outcome"],
            "pass",
            "{result}"
        );
    }
}

#[test]
fn early_a_lint_failure_in_a_new_file_fails_the_task_check() {
    let Some(bash) = git_bash() else {
        return;
    };
    let replay = replay();
    put(&replay.root, POSTING, "pub fn post() { dbg!(1); }\n");
    put(
        &replay.root,
        POSTING_TESTS,
        "#[test]\nfn rejects_unbalanced() {}\n",
    );

    let done = replay.task_check(1, &bash);

    assert_eq!(done.code, Some(1), "{}{}", done.stdout, done.stderr);
    let result = replay.result(TASK_ONE_RESULT);
    let lint = check_of(&result, "lint", None);
    assert_eq!(lint["outcome"], "fail", "{result}");
    assert_eq!(lint["paths"], json!([POSTING]), "{result}");
    assert_eq!(
        check_of(&result, "format", None)["outcome"],
        "pass",
        "{result}"
    );
    assert_eq!(done.json()["counts"]["fail"], 1, "{}", done.stdout);
}

#[test]
fn early_a_failing_test_its_own_task_wrote_fails_the_task_check() {
    let Some(bash) = git_bash() else {
        return;
    };
    let replay = replay();
    put(&replay.root, POSTING, "pub fn post() {}\n");
    put(
        &replay.root,
        POSTING_TESTS,
        "#[test]\nfn rejects_unbalanced() {}\n",
    );
    put(
        &replay.root,
        "cases.txt",
        &POSTING_CASES.replace(
            "posting::rejects_unbalanced pass",
            &format!("posting::rejects_unbalanced fail {POSTING_TESTS}:2:1"),
        ),
    );

    let done = replay.task_check(1, &bash);

    assert_eq!(done.code, Some(1), "{}{}", done.stdout, done.stderr);
    let result = replay.result(TASK_ONE_RESULT);
    let own = check_of(&result, "test", Some(0));
    assert_eq!(own["outcome"], "fail", "{result}");
    assert_eq!(
        own["failed_ids"],
        json!(["posting::rejects_unbalanced"]),
        "{result}"
    );
    assert_eq!(
        check_of(&result, "format", None)["outcome"],
        "pass",
        "{result}"
    );
    assert_eq!(
        check_of(&result, "lint", None)["outcome"],
        "pass",
        "{result}"
    );
}

/// The `result.json` row of command `id`.
fn row(result: &Value, id: &str) -> Value {
    result["commands"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == id)
        .unwrap_or_else(|| panic!("no command {id} in {result}"))
        .clone()
}

/// The id a written gate list gave `command`.
fn id_of(out: &Value, command: &str) -> String {
    out["commands"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["command"] == command)
        .and_then(|entry| entry["id"].as_str())
        .unwrap_or_else(|| panic!("no {command} in {out}"))
        .to_string()
}

#[test]
fn suite_a_fail_fast_gate_runs_whole_and_shows_every_failure_in_one_run() {
    let Some(bash) = git_bash() else {
        return;
    };
    let replay = replay();
    put(
        &replay.root,
        "cases.txt",
        "ledger::a_first pass\nledger::b_second fail\nledger::c_third pass\n\
         ledger::d_fourth fail\nledger::e_fifth fail\nledger::f_sixth pass\n",
    );
    let run = format!("{RUNS}/r0");

    let out = replay.gate_list("R", &["--run-dir", &run]);
    let id = id_of(&out, SUITE);
    assert_eq!(
        replay.read(&format!("{run}/{id}.sh")),
        format!("{SUITE} --no-fail-fast\n"),
        "the script carries the run-everything argument"
    );
    let list: toml::Value = toml::from_str(&replay.read(&format!("{run}/list.toml"))).unwrap();
    let stored = list["command"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["id"].as_str() == Some(id.as_str()))
        .unwrap();
    assert_eq!(
        stored["command"].as_str(),
        Some(SUITE),
        "the stored command is kept as written"
    );

    let done = replay.run_list(&run, &bash, &[], true);

    assert_eq!(done.code, Some(1), "{}{}", done.stdout, done.stderr);
    let suite = row(&replay.result(&format!("{run}/result.json")), &id);
    assert_eq!(suite["outcome"], "fail", "{suite}");
    assert_eq!(
        suite["failed_ids"],
        json!(["ledger::b_second", "ledger::d_fourth", "ledger::e_fifth"]),
        "{suite}"
    );
    let whole: Vec<String> = replay
        .calls()
        .into_iter()
        .filter(|call| call.starts_with("cargo ") && !call.contains("--exact"))
        .collect();
    assert_eq!(whole.len(), 1, "one run of the suite: {whole:?}");
}

/// Each recorded command of `out` as `(command, outcome)`.
fn outcomes(out: &Value) -> Vec<(String, String)> {
    out["commands"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            (
                c["command"].as_str().unwrap().to_string(),
                c["outcome"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

#[test]
fn tier_stop_a_cheap_failure_is_recorded_as_a_failed_pre_gate_round_with_its_suites_not_run() {
    let Some(bash) = git_bash() else {
        return;
    };
    let replay = replay();
    pass_every_row(&replay, None);
    let run = format!("{RUNS}/b0");
    replay.gate_list("B", &["--run-dir", &run]);
    let done = replay.run_list(&run, &bash, &[], false);
    assert_eq!(done.code, Some(1), "{}{}", done.stdout, done.stderr);
    assert_eq!(
        done.json()["stopped_after_tier"],
        "cheap",
        "{}",
        done.stdout
    );

    let recorded = replay.record_in("B", &["--blocks", &format!("{run}/blocks.txt")]);

    assert_eq!(recorded["outcome"], "fail", "{recorded}");
    assert_eq!(recorded["pre_gate"], true, "{recorded}");
    assert_eq!(recorded["gate_passed"], false, "{recorded}");
    let ran = outcomes(&recorded);
    for suite in [SUITE, DOC, WEB_TEST] {
        assert!(
            ran.contains(&(suite.to_string(), "not_run".to_string())),
            "{suite} was never run: {recorded}"
        );
    }
    for cheap in [FMT, CLIPPY, WEB_LINT, WEB_TYPES] {
        assert!(
            ran.iter()
                .any(|(command, outcome)| command == cheap && outcome != "not_run"),
            "{cheap} ran: {recorded}"
        );
    }
    let rounds = replay.gate_rounds();
    assert_eq!(rounds.len(), 1, "{rounds:?}");
    let stored = rounds[0]["commands"].as_array().unwrap();
    let suite = stored
        .iter()
        .find(|c| c["command"].as_str() == Some(SUITE))
        .unwrap();
    assert_eq!(suite["outcome"].as_str(), Some("not_run"), "{suite:?}");
    assert_eq!(suite["tier"].as_str(), Some("suite"), "{suite:?}");
    assert!(
        suite
            .get("failed_ids")
            .and_then(toml::Value::as_array)
            .is_none_or(Vec::is_empty),
        "{suite:?}"
    );

    let narrow = replay.gate_list("B", &["--narrow", "0"]);
    let named: Vec<&str> = narrow["commands"]
        .as_array()
        .unwrap()
        .iter()
        .flat_map(|entry| match &entry["narrows"] {
            serde_json::Value::Array(fulls) => fulls.iter().filter_map(|f| f.as_str()).collect(),
            full => full.as_str().into_iter().collect::<Vec<_>>(),
        })
        .collect();
    for suite in [SUITE, DOC, WEB_TEST] {
        assert!(
            !named.contains(&suite),
            "a command never run holds no failure: {narrow}"
        );
    }
}

#[test]
fn held_a_full_run_with_a_held_command_passes_the_gate_only_once_its_held_run_passes() {
    let Some(bash) = git_bash() else {
        return;
    };
    let replay = replay();
    let run = format!("{RUNS}/h0-1");
    let listed = replay.gate_list("R", &["--run-dir", &run, "--hold", SMOKE]);
    assert_eq!(
        listed["held"][0]["command"], SMOKE,
        "the smoke check is held: {listed}"
    );
    let done = replay.run_list(&run, &bash, &[], false);
    assert_eq!(done.code, Some(0), "{}{}", done.stdout, done.stderr);

    let recorded = replay.record(&["--blocks", &format!("{run}/blocks.txt")]);

    assert_eq!(
        recorded["outcome"], "pass",
        "a held command never fails the run it was held from: {recorded}"
    );
    assert_eq!(recorded["gate_passed"], false, "{recorded}");
    assert_eq!(
        recorded["owes"],
        json!([{ "command": SMOKE, "held": "judgement" }]),
        "{recorded}"
    );
    assert!(recorded.get("pre_gate").is_none(), "{recorded}");
    let ran = outcomes(&recorded);
    assert!(
        ran.contains(&(SUITE.to_string(), "pass".to_string())),
        "{recorded}"
    );
    assert!(
        ran.contains(&(SMOKE.to_string(), "not_run".to_string())),
        "{recorded}"
    );

    let held = format!("{RUNS}/h0-2");
    replay.gate_list("R", &["--run-dir", &held, "--hold", SMOKE, "--held"]);
    let done = replay.run_list(&held, &bash, &[], true);
    assert_eq!(done.code, Some(0), "{}{}", done.stdout, done.stderr);

    let merged = replay.record(&["--blocks", &format!("{held}/blocks.txt"), "--rerun"]);

    assert_eq!(merged["outcome"], "pass", "{merged}");
    assert_eq!(merged["gate_passed"], true, "{merged}");
    assert_eq!(
        outcomes(&merged),
        pairs(&[(SUITE, "pass"), (SMOKE, "pass")]),
        "{merged}"
    );
}

/// Commits the milestone's base: the tools, an all-passing case list and the
/// balance module. None where git or bash does not run.
fn based_replay() -> Option<(Replay, PathBuf)> {
    if !git_available() {
        return None;
    }
    let bash = git_bash()?;
    let replay = replay();
    put(
        &replay.root,
        "cases.txt",
        "ledger::balance::sums_debits pass\nledger::balance::totals_match pass\n",
    );
    put(&replay.root, BALANCE, "pub fn total() -> i64 { 0 }\n");
    replay.commit();
    Some((replay, bash))
}

#[test]
fn base_skip_a_failure_in_a_new_file_gets_no_base_rerun_and_one_in_a_modified_file_does() {
    let Some((replay, bash)) = based_replay() else {
        return;
    };
    put(&replay.root, BALANCE, "pub fn total() -> i64 { 1 }\n");
    put(&replay.root, FRESH, "pub fn open() {}\n");
    put(
        &replay.root,
        "cases.txt",
        &format!(
            "ledger::balance::sums_debits pass\nledger::fresh::opens_period fail {FRESH}:1:5\n"
        ),
    );
    put(
        &replay.root,
        "smoke.fail",
        &format!("{BALANCE}:1: error: the totals no longer balance\n"),
    );
    let run = format!("{RUNS}/r0");
    replay.gate_list("R", &["--run-dir", &run]);
    let done = replay.run_list(&run, &bash, &[], true);
    assert_eq!(done.code, Some(1), "{}{}", done.stdout, done.stderr);

    let recorded = replay.record(&["--blocks", &format!("{run}/blocks.txt")]);

    let marks: Vec<(String, String)> = recorded["commands"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            (
                c["command"].as_str().unwrap().to_string(),
                c["base"].as_str().unwrap_or_default().to_string(),
            )
        })
        .collect();
    assert_eq!(
        marks,
        pairs(&[(SUITE, "skip"), (SMOKE, "")]),
        "only a failure naming files absent at HEAD skips its base rerun: {recorded}"
    );
    let base = replay.gate_list(
        "R",
        &[
            "--narrow",
            "0",
            "--base",
            "--run-dir",
            &format!("{RUNS}/b0"),
        ],
    );
    let commands = base["commands"].as_array().unwrap();
    assert_eq!(commands.len(), 2, "{base}");
    assert_eq!(commands[0]["command"], SUITE, "{base}");
    assert_eq!(commands[0]["skip"], true, "{base}");
    assert_eq!(commands[1]["command"], SMOKE, "{base}");
    assert!(commands[1].get("skip").is_none(), "{base}");
}

#[test]
fn base_rerun_a_broken_test_passes_in_the_base_tree_and_an_environmental_failure_fails_there() {
    let Some((replay, bash)) = based_replay() else {
        return;
    };
    put(&replay.root, BALANCE, "pub fn total() -> i64 { 1 }\n");
    put(
        &replay.root,
        "cases.txt",
        &format!(
            "ledger::balance::sums_debits pass\nledger::balance::totals_match fail {BALANCE}:1:9\n"
        ),
    );
    let run = format!("{RUNS}/r0");
    replay.gate_list("R", &["--run-dir", &run]);
    let done = replay.run_list(&run, &bash, &[], false);
    assert_eq!(done.code, Some(1), "{}{}", done.stdout, done.stderr);
    let recorded = replay.record(&["--blocks", &format!("{run}/blocks.txt")]);
    assert_eq!(recorded["outcome"], "fail", "{recorded}");
    assert!(
        recorded["commands"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| c["outcome"] == "fail" && c.get("base").is_none()),
        "both failures name no new file: {recorded}"
    );

    let tree = replay.outside.join("replay-base");
    let tree_arg = tree.to_string_lossy().into_owned();
    let added = replay.run(&["gate", "base", "add", "--at", &tree_arg], false);
    assert_eq!(added.code, Some(0), "{}{}", added.stdout, added.stderr);
    let base_run = format!("{RUNS}/b0");
    let listed = replay.gate_list("R", &["--narrow", "0", "--base", "--run-dir", &base_run]);
    let commands = listed["commands"].as_array().unwrap();
    assert_eq!(commands.len(), 2, "{listed}");
    assert!(commands.iter().all(|c| c.get("skip").is_none()), "{listed}");
    let narrowed = commands[0]["command"].as_str().unwrap();
    assert!(
        narrowed.starts_with(SUITE) && narrowed.contains("ledger::balance::totals_match"),
        "the broken test is rerun alone: {listed}"
    );
    assert_eq!(commands[1]["command"], SMOKE, "{listed}");
    let calls_before = replay.calls().len();

    let done = replay.run_list(&base_run, &bash, &["--cwd", &tree_arg], false);

    assert_eq!(done.code, Some(1), "{}{}", done.stdout, done.stderr);
    let result = replay.result(&format!("{base_run}/result.json"));
    assert_eq!(row(&result, "c1")["outcome"], "pass", "{result}");
    assert_eq!(row(&result, "c2")["outcome"], "fail", "{result}");
    let in_base: Vec<String> = replay.calls()[calls_before..].to_vec();
    let ran = |tool: &str| {
        in_base
            .iter()
            .filter(|call| call.starts_with(&format!("{tool} ")) && call.contains("replay-base"))
            .count()
    };
    assert_eq!(ran("cargo"), 1, "{in_base:?}");
    assert_eq!(ran("smoke"), 1, "{in_base:?}");
    assert_eq!(in_base.len(), 2, "nothing else ran: {in_base:?}");

    let based = replay.record(&["--base", "--blocks", &format!("{base_run}/blocks.txt")]);

    let verdicts: Vec<(String, bool, bool)> = based["commands"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| {
            (
                c["command"].as_str().unwrap().to_string(),
                c["base_checked"].as_bool().unwrap(),
                c["base_failure"].as_bool().unwrap(),
            )
        })
        .collect();
    assert_eq!(
        verdicts,
        [
            (SUITE.to_string(), true, false),
            (SMOKE.to_string(), true, true),
        ],
        "{based}"
    );
    let removed = replay.run(&["gate", "base", "remove", "--at", &tree_arg], false);
    assert_eq!(
        removed.code,
        Some(0),
        "{}{}",
        removed.stdout,
        removed.stderr
    );
}
