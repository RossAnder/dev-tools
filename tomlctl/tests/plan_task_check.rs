//! `plan task-check` over a temporary repository whose format, lint and test
//! tools are small shell scripts declared in `.claude/gates.toml`: the fix
//! form, a lint failure, an own test failing, noise, the fix form's file
//! scope, a granted path, a granted correction, the build-lock wait and the
//! budget. Every wait is bounded.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::{Value, json};

use crate::common::{
    cli, flow_dir, git_available, git_bash, implement_runs_dir, sandbox, stage_tasks_flow,
    stdout_json, write_tasks_store,
};

const SLUG: &str = "task-check";
const BOUND: Duration = Duration::from_secs(120);

const GATES: &str = r#"
[[gate]]
match = '^sh tools/fmt\.sh --all$'
tier = "cheap"
files = "sh tools/fmt.sh --check {files}"
fix = "sh tools/fmt.sh --apply {files}"
paths = ["src/*.txt", "sub/*.txt"]

[[gate]]
match = '^sh tools/lint\.sh --all$'
tier = "cheap"
files = "sh tools/lint.sh {files}"
paths = ["src/*.txt"]
"#;

const FMT: &str = r#"mode=$1; shift
st=0
for f; do
  if [ "$mode" = --apply ]; then
    sed 's/ *$//' "$f" > "$f.tmp" && mv "$f.tmp" "$f"
  elif grep -q ' $' "$f"; then
    echo "$f:1: trailing whitespace"; st=1
  fi
done
exit $st
"#;

const LINT: &str = r#"st=0
for f; do
  if grep -q BAD "$f"; then echo "$f:1: lint: BAD found"; st=1; fi
done
exit $st
"#;

/// `{ACCEPT}` is task 1's accept array; task 2 holds `src/b.txt` in the same
/// milestone, and task 3 holds nothing any check reads.
const TASKS: &str = r#"schema_version = 8
last_updated = 2026-12-01

[[specs]]
ref = "own-work"
outcome = "It works."
constraints = []
accept = {ACCEPT}
premises = []
means = []
design = []
precedent = []
executor = "deep"

[[milestones]]
id = "A"
rationale = "the work"
gates = ["sh tools/fmt.sh --all", "sh tools/lint.sh --all"]
elaboration = "upfront"
defer_reason = ""

[[items]]
id = 1
ref = "own-work"
title = "Own work"
effort = "S"
status = "in-progress"
milestone = "A"
files = ["src/a.txt", "sub/c.txt"]
needs = []
coupling = []
action = "Do it."

[[items]]
id = 2
ref = "other-work"
title = "Other work"
effort = "S"
status = "in-progress"
milestone = "A"
files = ["src/b.txt"]
needs = []
coupling = []
action = "Do the other."

[[items]]
id = 3
ref = "docs-work"
title = "Docs work"
effort = "S"
status = "in-progress"
milestone = "A"
files = ["docs/x.md"]
needs = []
coupling = []
action = "Write."
"#;

struct Repo {
    _dir: tempfile::TempDir,
    root: PathBuf,
    bash: PathBuf,
}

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

/// A repository with the tools, the gates config and the task store, task 1
/// holding `accept`; none where no git or bash runs, which skips the test.
fn repo(accept: &str) -> Option<Repo> {
    if !git_available() {
        return None;
    }
    let bash = git_bash()?;
    let (dir, root) = sandbox();
    fs::write(
        root.join(".gitignore"),
        format!("{}/\n", tomlctl::layout::IMPLEMENT_RUNS_DIR),
    )
    .unwrap();
    for (path, text) in [
        ("tools/fmt.sh", FMT),
        ("tools/lint.sh", LINT),
        (".claude/gates.toml", GATES),
        ("src/a.txt", "alpha\n"),
        ("src/b.txt", "beta\n"),
        ("sub/c.txt", "gamma\n"),
        ("docs/x.md", "# x\n"),
    ] {
        put(&root, path, text);
    }
    let tasks = TASKS.replace("{ACCEPT}", accept);
    stage_tasks_flow(&root, SLUG, "docs/flows/task-check/brief.md", Some(&tasks));
    Some(Repo {
        _dir: dir,
        root,
        bash,
    })
}

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

impl Repo {
    fn check(&self, task: u32, extra: &[&str]) -> Done {
        let out = self.root.join("call.stdout");
        let err = self.root.join("call.stderr");
        let mut child = Command::new(env!("CARGO_BIN_EXE_tomlctl"))
            .env("TOMLCTL_ROOT", &self.root)
            .env("TOMLCTL_LOCK_TIMEOUT", "5")
            .current_dir(&self.root)
            .stdin(Stdio::null())
            .stdout(File::create(&out).unwrap())
            .stderr(File::create(&err).unwrap())
            .args(["plan", "task-check", "--slug", SLUG, "--task"])
            .arg(task.to_string())
            .arg("--shell")
            .arg(&self.bash)
            .args(extra)
            .spawn()
            .unwrap();
        let deadline = Instant::now() + BOUND;
        let status = loop {
            if let Some(status) = child.try_wait().unwrap() {
                break status;
            }
            if Instant::now() >= deadline {
                let _ = child.kill();
                let _ = child.wait();
                panic!("plan task-check did not finish within {BOUND:?}");
            }
            std::thread::sleep(Duration::from_millis(100));
        };
        Done {
            code: status.code(),
            stdout: fs::read_to_string(out).unwrap(),
            stderr: fs::read_to_string(err).unwrap(),
        }
    }

    /// The gate list's entries still owed for `task`.
    fn pending(&self, task: u32) -> Vec<Value> {
        let out = cli(&self.root)
            .args(["plan", "emit", "gate-list", "--slug", SLUG])
            .args(["--milestone", "A"])
            .assert()
            .success();
        let prefix = format!("task:{task}:");
        stdout_json(&out)["commands"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|entry| entry["source"].as_str().unwrap().starts_with(&prefix))
            .cloned()
            .collect()
    }

    fn run_dir(&self, task: u32) -> PathBuf {
        implement_runs_dir(&self.root, SLUG)
            .join("checks")
            .join(format!("task-{task}"))
    }

    fn result(&self, task: u32) -> Value {
        let text = fs::read_to_string(self.run_dir(task).join("task-result.json")).unwrap();
        serde_json::from_str(&text).unwrap()
    }

    fn read(&self, rel: &str) -> String {
        fs::read_to_string(self.root.join(rel)).unwrap()
    }

    fn flow_files(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        let mut files = BTreeMap::new();
        walk(&self.root.join(".claude").join("flows"), &mut files);
        files
    }
}

fn walk(dir: &Path, files: &mut BTreeMap<PathBuf, Vec<u8>>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            walk(&path, files);
        } else {
            files.insert(path.clone(), fs::read(&path).unwrap());
        }
    }
}

/// The `task-result.json` check of `kind`, the first when several share it.
fn check_of(result: &Value, kind: &str) -> Value {
    result["checks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["kind"] == json!(kind))
        .unwrap_or_else(|| panic!("no {kind} check in {result}"))
        .clone()
}

const NO_ACCEPT: &str = "[]";

#[test]
fn format_a_slip_is_applied_by_the_fix_form_and_recorded_fixed() {
    let Some(repo) = repo(NO_ACCEPT) else {
        return;
    };
    put(&repo.root, "src/a.txt", "alpha  \n");
    let before = repo.flow_files();
    let done = repo.check(1, &[]);
    assert_eq!(done.code, Some(0), "{}{}", done.stdout, done.stderr);
    assert_eq!(repo.read("src/a.txt"), "alpha\n");
    let result = repo.result(1);
    let format = check_of(&result, "format");
    assert_eq!(format["outcome"], json!("fixed"), "{result}");
    assert_eq!(format["accept"], Value::Null);
    assert_eq!(check_of(&result, "lint")["outcome"], json!("pass"));
    assert_eq!(result["task"], json!(1));
    assert_eq!(result["digest"].as_str().map(str::len), Some(64));
    assert_eq!(result["outcome"], json!("pass"));
    assert_eq!(done.report()["counts"]["fixed"], json!(1));
    assert_eq!(repo.flow_files(), before, "the verb writes no flow store");
}

#[test]
fn task_result_file_sits_beside_the_runners_result_and_leaves_it_alone() {
    let Some(repo) = repo(NO_ACCEPT) else {
        return;
    };
    put(&repo.root, "src/a.txt", "BAD\n");
    let done = repo.check(1, &[]);
    assert_eq!(done.code, Some(1), "{}{}", done.stdout, done.stderr);
    let result = repo.result(1);
    assert_eq!(result["outcome"], json!("fail"), "{result}");
    let text = fs::read_to_string(repo.run_dir(1).join("result.json")).unwrap();
    let runner: Value = serde_json::from_str(&text).unwrap();
    assert!(
        runner["commands"].is_array() && runner.get("digest").is_none(),
        "the runner's own record stays its own: {runner}"
    );
}

#[test]
fn no_checks_outcome_an_empty_list_records_no_checks_and_exits_zero() {
    let Some(repo) = repo(NO_ACCEPT) else {
        return;
    };
    let listed = repo.check(3, &["--list"]);
    assert_eq!(listed.code, Some(0));
    assert_eq!(listed.report()["checks"], json!([]));
    let done = repo.check(3, &[]);
    assert_eq!(done.code, Some(0), "{}{}", done.stdout, done.stderr);
    let result = repo.result(3);
    assert_eq!(result["outcome"], json!("no_checks"), "{result}");
    assert_eq!(result["checks"], json!([]));
    assert_eq!(result["task"], json!(3));
}

#[test]
fn a_bad_select_still_prints_the_result_of_passing_checks() {
    let Some(repo) = repo(NO_ACCEPT) else {
        return;
    };
    let done = repo.check(1, &["--select", "nope"]);
    assert_eq!(done.code, Some(0), "{}{}", done.stdout, done.stderr);
    assert_eq!(done.report()["task"], json!(1), "{}", done.stderr);
    assert!(done.stderr.contains("nope"), "no warning: {}", done.stderr);
}

#[test]
fn lint_a_failure_is_reported_and_fails_the_call() {
    let Some(repo) = repo(NO_ACCEPT) else {
        return;
    };
    put(&repo.root, "src/a.txt", "BAD\n");
    let done = repo.check(1, &[]);
    assert_eq!(done.code, Some(1), "{}{}", done.stdout, done.stderr);
    let lint = check_of(&repo.result(1), "lint");
    assert_eq!(lint["outcome"], json!("fail"));
    assert_eq!(lint["paths"], json!(["src/a.txt"]));
    let printed = done.report();
    assert_eq!(printed["counts"]["fail"], json!(1));
    assert_eq!(printed["commands"][0]["kind"], json!("lint"));
}

#[test]
fn own_test_a_failing_test_of_the_task_fails_the_call() {
    let accept = r#"[{ behaviour = "own", check = "sh tools/own_test.sh", kind = "forward", positive = "", writes_build = true }]"#;
    let Some(repo) = repo(accept) else {
        return;
    };
    put(
        &repo.root,
        "tools/own_test.sh",
        "echo 'src/a.txt:3: assertion failed: expected 2'\nexit 1\n",
    );
    let listed = repo.check(1, &["--list"]);
    assert_eq!(listed.code, Some(0));
    let test = listed.report()["checks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["kind"] == json!("test"))
        .cloned()
        .expect("the gate-owned check is listed");
    assert_eq!(test["build_lock"], json!(true), "an unknown runner");
    assert!(!repo.run_dir(1).exists(), "--list runs nothing");

    let done = repo.check(1, &[]);
    assert_eq!(done.code, Some(1), "{}{}", done.stdout, done.stderr);
    let test = check_of(&repo.result(1), "test");
    assert_eq!(test["outcome"], json!("fail"));
    assert_eq!(test["accept"], json!(0));
    assert_eq!(test["command"], json!("sh tools/own_test.sh"));
}

#[test]
fn noise_a_failure_naming_only_another_rows_file_does_not_fail_the_call() {
    let accept = r#"[{ behaviour = "other", check = "sh tools/other.sh", kind = "forward", positive = "", writes_build = false }]"#;
    let Some(repo) = repo(accept) else {
        return;
    };
    put(
        &repo.root,
        "tools/other.sh",
        "echo 'src/b.txt:2: error: broken'\nexit 1\n",
    );
    let done = repo.check(1, &[]);
    assert_eq!(done.code, Some(0), "{}{}", done.stdout, done.stderr);
    let accept = check_of(&repo.result(1), "accept");
    assert_eq!(accept["outcome"], json!("noise"));
    let printed = done.report();
    assert_eq!(printed["counts"]["noise"], json!(1));
    assert_eq!(printed["counts"]["fail"], json!(0));
}

#[test]
fn noise_scope_relative_a_subdirectory_check_naming_the_tasks_file_fails() {
    let accept = r#"[{ behaviour = "scoped", check = "cd sub && sh ../tools/scoped.sh", kind = "forward", positive = "", writes_build = false }]"#;
    let Some(repo) = repo(accept) else {
        return;
    };
    put(
        &repo.root,
        "tools/scoped.sh",
        "echo 'c.txt:2: error: broken'\nexit 1\n",
    );
    let done = repo.check(1, &[]);
    assert_eq!(done.code, Some(1), "{}{}", done.stdout, done.stderr);
    let accept = check_of(&repo.result(1), "accept");
    assert_eq!(accept["outcome"], json!("fail"), "{accept}");
}

#[test]
fn fix_scope_a_fix_form_is_given_only_the_tasks_files() {
    let Some(repo) = repo(NO_ACCEPT) else {
        return;
    };
    put(&repo.root, "src/a.txt", "alpha \n");
    put(&repo.root, "src/b.txt", "beta \n");
    let listed = repo.check(1, &["--list"]).report();
    let format = listed["checks"]
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["kind"] == json!("format"))
        .cloned()
        .unwrap();
    assert_eq!(
        format["fix"],
        json!("sh tools/fmt.sh --apply src/a.txt sub/c.txt")
    );

    let done = repo.check(1, &[]);
    assert_eq!(done.code, Some(0), "{}{}", done.stdout, done.stderr);
    assert_eq!(repo.read("src/a.txt"), "alpha\n");
    assert_eq!(repo.read("src/b.txt"), "beta \n", "another row's file");
    let fixes: String = fs::read_dir(repo.run_dir(1))
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| path.to_string_lossy().ends_with(".fix.sh"))
        .map(|path| fs::read_to_string(path).unwrap())
        .collect();
    assert!(fixes.contains("src/a.txt"), "{fixes}");
    assert!(!fixes.contains("src/b.txt"), "{fixes}");
}

/// A plan whose one unapplied request, of task 1, grants `src/granted.txt`,
/// denies `src/denied.txt` and leaves `src/open.txt` open.
const PLAN_WITH_REQUEST: &str = r#"schema_version = 5

[[request]]
id = "Q1"
run_id = "wf_1"
milestone = "A"
task = 1
at = 2026-12-01T10:00:00Z
status = "open"
applied = false

[[request.paths]]
path = "src/granted.txt"
why = "needed"
ruling = "granted"
by = "orchestrator"
reason = ""

[[request.paths]]
path = "src/denied.txt"
why = "needed"
ruling = "denied"
by = "orchestrator"
reason = "not needed"

[[request.paths]]
path = "src/open.txt"
why = "needed"
ruling = "open"
by = ""
reason = ""
"#;

#[test]
fn a_granted_path_is_checked_with_the_tasks_files() {
    let Some(repo) = repo(NO_ACCEPT) else {
        return;
    };
    let flow = flow_dir(&repo.root, SLUG);
    put(&flow, "plan.toml", PLAN_WITH_REQUEST);
    for name in ["granted", "denied", "open"] {
        put(&repo.root, &format!("src/{name}.txt"), "text \n");
    }

    let done = repo.check(1, &[]);
    assert_eq!(done.code, Some(0), "{}{}", done.stdout, done.stderr);
    assert_eq!(repo.read("src/granted.txt"), "text\n");
    assert_eq!(repo.read("src/denied.txt"), "text \n");
    assert_eq!(repo.read("src/open.txt"), "text \n");
    let result = repo.result(1);
    assert_eq!(check_of(&result, "format")["outcome"], json!("fixed"));
    assert_eq!(
        check_of(&result, "lint")["command"],
        json!("sh tools/lint.sh src/a.txt src/granted.txt")
    );

    let store = flow.join("tasks.toml");
    let widened = fs::read_to_string(&store).unwrap().replace(
        r#"files = ["src/a.txt", "sub/c.txt"]"#,
        r#"files = ["src/a.txt", "sub/c.txt", "src/granted.txt"]"#,
    );
    write_tasks_store(&store, &widened);
    put(
        &flow,
        "plan.toml",
        &PLAN_WITH_REQUEST.replace("applied = false", "applied = true"),
    );
    assert_eq!(
        repo.pending(1),
        Vec::<Value>::new(),
        "the result recorded before the drain is credited after it"
    );
    put(&repo.root, "src/granted.txt", "changed\n");
    assert_eq!(repo.pending(1).len(), 2, "the digest covers the grant");
}

/// A worker-owned entry 0 and a gate-owned entry 1, whose stored commands both
/// leave `old-ran` behind and fail on task 1's own file.
const STALE_ACCEPT: &str = r#"[
  { behaviour = "own", check = "sh tools/old.sh own", kind = "forward", positive = "", writes_build = false },
  { behaviour = "gate", check = "sh tools/old.sh gate", kind = "forward", positive = "", writes_build = true },
]"#;

/// A repository holding [`STALE_ACCEPT`] and a plan whose one unapplied
/// request, of task 1, holds a change item per `(accept, check, ruling)`.
fn corrected_repo(items: &[(u32, Option<&str>, &str)]) -> Option<Repo> {
    let repo = repo(STALE_ACCEPT)?;
    put(
        &repo.root,
        "tools/old.sh",
        "touch old-ran\necho 'src/a.txt:3: assertion failed'\nexit 1\n",
    );
    put(&repo.root, "tools/new.sh", "touch \"new-ran-$1\"\n");
    let mut plan = String::from(
        "schema_version = 15\n\n[[request]]\nid = \"Q1\"\nrun_id = \"wf_1\"\nmilestone = \"A\"\n\
         task = 1\nat = 2026-12-01T10:00:00Z\nstatus = \"open\"\napplied = false\n",
    );
    for (accept, check, ruling) in items {
        plan.push_str(&format!(
            "\n[[request.changes]]\nfield = \"accept\"\nwhat = \"w\"\nevidence = \"e\"\n\
             accept = {accept}\nruling = \"{ruling}\"\nby = \"\"\nreason = \"\"\n"
        ));
        if let Some(check) = check {
            plan.push_str(&format!("check = \"{check}\"\n"));
        }
    }
    put(&flow_dir(&repo.root, SLUG), "plan.toml", &plan);
    Some(repo)
}

#[test]
fn a_granted_corrected_check_runs_in_place_of_the_stored_one() {
    let Some(repo) = corrected_repo(&[
        (0, Some("sh tools/new.sh own"), "granted"),
        (1, Some("sh tools/new.sh gate"), "granted"),
    ]) else {
        return;
    };
    let before = repo.flow_files();
    let done = repo.check(1, &[]);
    assert_eq!(done.code, Some(0), "{}{}", done.stdout, done.stderr);
    assert!(!repo.root.join("old-ran").exists());
    let result = repo.result(1);
    for (kind, name) in [("accept", "own"), ("test", "gate")] {
        assert!(repo.root.join(format!("new-ran-{name}")).exists());
        let check = check_of(&result, kind);
        assert_eq!(check["command"], json!(format!("sh tools/new.sh {name}")));
        assert_eq!(check["outcome"], json!("pass"), "{result}");
    }
    assert!(!result.to_string().contains("old.sh"), "{result}");
    assert_eq!(repo.flow_files(), before, "the verb writes no flow store");

    let flow = flow_dir(&repo.root, SLUG);
    let store = flow.join("tasks.toml");
    let written = fs::read_to_string(&store)
        .unwrap()
        .replace("tools/old.sh", "tools/new.sh");
    write_tasks_store(&store, &written);
    let applied = fs::read_to_string(flow.join("plan.toml"))
        .unwrap()
        .replace("applied = false", "applied = true");
    put(&flow, "plan.toml", &applied);
    assert_eq!(
        repo.pending(1),
        Vec::<Value>::new(),
        "the result recorded before the drain is credited after it"
    );
}

#[test]
fn an_entry_left_to_the_gate_by_a_grant_without_a_command_fails_nothing() {
    let Some(repo) = corrected_repo(&[(0, None, "granted"), (1, None, "granted")]) else {
        return;
    };
    let listed = repo.check(1, &["--list"]).report();
    let left = listed["checks"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|c| c["deferred_to_gate"] == json!(true))
        .count();
    assert_eq!(left, 2, "{listed}");

    let done = repo.check(1, &[]);
    assert_eq!(done.code, Some(0), "{}{}", done.stdout, done.stderr);
    assert!(!repo.root.join("old-ran").exists());
    let result = repo.result(1);
    assert_eq!(result["outcome"], json!("pass"), "{result}");
    for kind in ["accept", "test"] {
        let check = check_of(&result, kind);
        assert_eq!(check["outcome"], json!("deferred_to_gate"), "{result}");
        assert!(check["summary"].as_str().unwrap().contains("Q1"), "{check}");
        assert!(check.get("reason").is_none(), "{check}");
    }
    assert_eq!(done.report()["counts"]["deferred_to_gate"], json!(2));
}

#[test]
fn a_listed_check_has_the_id_its_run_gives_it() {
    let accept = r#"[{ behaviour = "long", check = "sh tools/long.sh", kind = "forward", positive = "", writes_build = false, expected_s = 1000 }, { behaviour = "own", check = "sh tools/own_test.sh", kind = "forward", positive = "", writes_build = false }]"#;
    let Some(repo) = repo(accept) else {
        return;
    };
    put(&repo.root, "tools/own_test.sh", "exit 0\n");
    let listed = repo.check(1, &["--list"]).report();
    let listed = listed["checks"].as_array().unwrap();
    let done = repo.check(1, &[]);
    assert_eq!(done.code, Some(0), "{}{}", done.stdout, done.stderr);
    let result = repo.result(1);
    let ran = result["checks"].as_array().unwrap();
    assert_eq!(listed.len(), ran.len(), "{result}");
    let deferred = listed
        .iter()
        .position(|c| c["deferred_to_gate"] == json!(true))
        .unwrap();
    assert!(deferred + 1 < listed.len(), "{listed:?}");
    for (listed, ran) in listed.iter().zip(ran) {
        assert_eq!(listed["command"], ran["command"]);
        if listed["deferred_to_gate"] == json!(true) {
            assert!(listed.get("id").is_none(), "{listed}");
        } else {
            assert_eq!(listed["id"], ran["id"], "{result}");
        }
    }
}

#[test]
fn an_unruled_correction_or_a_denied_one_leaves_the_stored_command_running() {
    for ruling in ["open", "denied", "needs-user"] {
        let Some(repo) =
            corrected_repo(&[(0, Some("sh tools/new.sh own"), ruling), (1, None, ruling)])
        else {
            return;
        };
        let done = repo.check(1, &[]);
        assert_eq!(done.code, Some(1), "{ruling}: {}", done.stderr);
        let result = repo.result(1);
        for (kind, name) in [("accept", "own"), ("test", "gate")] {
            let check = check_of(&result, kind);
            assert_eq!(check["command"], json!(format!("sh tools/old.sh {name}")));
            assert_eq!(check["outcome"], json!("fail"), "{ruling}: {result}");
        }
        assert!(!repo.root.join("new-ran-own").exists(), "{ruling}");
    }
}

#[test]
fn lock_wait_a_check_past_the_lock_wait_is_not_run_and_the_call_passes() {
    let accept = r#"[{ behaviour = "own", check = "sh tools/own_test.sh", kind = "forward", positive = "", writes_build = true }]"#;
    let Some(repo) = repo(accept) else {
        return;
    };
    put(&repo.root, "tools/own_test.sh", "touch test-ran\n");
    let lock = repo
        .root
        .join(tomlctl::layout::IMPLEMENT_RUNS_DIR)
        .join("build.lock");
    fs::create_dir_all(lock.parent().unwrap()).unwrap();
    let held = File::create(&lock).unwrap();
    held.lock().unwrap();
    let done = repo.check(1, &["--lock-wait-s", "1"]);
    drop(held);
    assert_eq!(done.code, Some(0), "{}{}", done.stdout, done.stderr);
    let test = check_of(&repo.result(1), "test");
    assert_eq!(test["outcome"], json!("not_run"));
    assert_eq!(test["reason"], json!("lock"));
    assert!(!repo.root.join("test-ran").exists());
}

#[test]
fn budget_a_check_still_running_at_the_budget_is_stopped_and_the_call_passes() {
    let accept = r#"[{ behaviour = "slow", check = "sleep 60", kind = "forward", positive = "", writes_build = false }]"#;
    let Some(repo) = repo(accept) else {
        return;
    };
    let started = Instant::now();
    let done = repo.check(1, &["--budget-s", "3"]);
    assert!(started.elapsed() < Duration::from_secs(45));
    assert_eq!(done.code, Some(0), "{}{}", done.stdout, done.stderr);
    let accept = check_of(&repo.result(1), "accept");
    assert_eq!(accept["outcome"], json!("not_run"));
    assert_eq!(accept["reason"], json!("budget"));
}

#[test]
fn the_reproduce_check_is_left_to_the_gate() {
    let accept = r#"[{ behaviour = "gone", check = "tomlctl review reproduce-status --flow task-check --milestone A --expect gone", kind = "forward", positive = "", writes_build = true }]"#;
    let Some(repo) = repo(accept) else {
        return;
    };
    let listed = repo.check(1, &["--list"]);
    assert_eq!(listed.code, Some(0));
    let kinds = |report: &Value| -> Vec<Value> {
        report["checks"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| c["kind"].clone())
            .collect()
    };
    assert!(!kinds(&listed.report()).contains(&json!("test")));
    assert!(!kinds(&listed.report()).contains(&json!("accept")));
    let done = repo.check(1, &[]);
    assert_eq!(done.code, Some(0), "{}{}", done.stdout, done.stderr);
    let kinds = kinds(&repo.result(1));
    assert!(!kinds.contains(&json!("test")) && !kinds.contains(&json!("accept")));
}
