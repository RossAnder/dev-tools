//! One flow driven end to end through the verbs that write flow and tomlctl
//! files, in a fresh repository set first to local and then to tracked mode,
//! asserting what `git status` lists afterwards: in local mode nothing a flow
//! wrote, in tracked mode no lock or implement run file.

use std::fs::{self, File};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

use serde_json::Value;

use crate::common::{git_available, git_bash, git_command, sandbox};

const SLUG: &str = "flow-e2e";
const GATE: &str = "sh tools/ok.sh";
const RUN_DIR: &str = ".implement-v2-runs/flow-e2e/gate-A-0-1";
const BOUND: Duration = Duration::from_secs(120);

const GATES: &str = r#"[[gate]]
match = '^sh tools/ok\.sh$'
tier = "cheap"
files = "sh tools/ok.sh {files}"
paths = ["src/*.rs"]
"#;

const BRIEF: &str = "# flow-e2e\n\n## Intent\nKeep git status clean.\n\n\
                     ## Non-goals\nNone.\n\n## Scope budget\nOne file.\n\n\
                     ## Success criteria\nThe gate passes.\n";

const DECISION: &str = r#"{"decision":"Use the tool.","provenance":"agent-assumed","door":"two-way","binds":["1"]}
"#;

const TASK_RECORDS: &str = r#"[[record]]
title = "Do the work"
effort = "S"
checkpoint = "A"
files = ["src/a.rs"]

[record.spec]
outcome = "It works."
executor = "lite"

[[record.spec.accept]]
behaviour = "it passes"
check = "sh tools/ok.sh"
kind = "forward"
writes_build = false
"#;

const VOCABULARY: &str = r#"[signals."lang:rust"]
kind = "stack"
meaning = "Rust sources"
[signals."lang:rust".detect]
files = ["**/Cargo.toml"]

[concerns.logic]
meaning = "wrong output for a nameable input"
families = ["code"]

[routing]
executable = ["**/*.rs"]
tests = ["**/tests/**"]
"#;

const CORRECTNESS: &str = r#"+++
id = "correctness"
status = "stable"
families = ["code"]
mode = "judgement"
produces = ["defect", "cleanup", "advisory"]
owns = ["logic"]
activation = "floor"
slice = "per-subsystem"
v1_category = "quality"
+++
## Question
Does it compute the right thing?

## Owns
`logic` — wrong output.

## Probes — code
- off-by-one in ranges

## Does not flag
- confirmations
"#;

/// Every path a flow writes that a local-mode repository must not list.
const LOCAL_HIDDEN: &[&str] = &[
    ".claude/",
    "docs/flows/",
    ".implement-v2-runs/",
    ".review-v2-runs/",
];

/// What a tracked-mode repository must still never list.
const TRACKED_HIDDEN: &[&str] = &[".claude/.locks/", ".implement-v2-runs/"];

struct Repo {
    _dir: tempfile::TempDir,
    root: PathBuf,
    /// Payloads and the lens catalogue, kept outside the repository so they
    /// never reach its status.
    outside: tempfile::TempDir,
    bash: PathBuf,
}

impl Repo {
    /// A committed base holding the gates config, the tool it names and one
    /// source file; `None` where git or bash does not run, which skips.
    fn new() -> Option<Self> {
        if !git_available() {
            eprintln!("skipping: git is not available");
            return None;
        }
        let Some(bash) = git_bash() else {
            eprintln!("skipping: no bash found");
            return None;
        };
        let (dir, root) = sandbox();
        let repo = Self {
            _dir: dir,
            root,
            outside: tempfile::tempdir().unwrap(),
            bash,
        };
        repo.put(".claude/gates.toml", GATES);
        repo.put("tools/ok.sh", "exit 0\n");
        repo.put("src/a.rs", "fn a() {}\n");
        repo.commit("base");
        let catalogue = repo.catalogue();
        fs::create_dir_all(catalogue.join("lenses")).unwrap();
        fs::write(catalogue.join("vocabulary.toml"), VOCABULARY).unwrap();
        fs::write(catalogue.join("lenses/correctness.md"), CORRECTNESS).unwrap();
        Some(repo)
    }

    fn put(&self, rel: &str, text: &str) {
        let path = self.root.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn catalogue(&self) -> PathBuf {
        self.outside.path().join("review-v2-lenses")
    }

    fn payload(&self, name: &str, body: &str) -> String {
        let path = self.outside.path().join(name);
        fs::write(&path, body).unwrap();
        path.to_string_lossy().into_owned()
    }

    fn git(&self, args: &[&str]) -> String {
        let out = git_command(&self.root)
            .args([
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.invalid",
                "-c",
                "commit.gpgsign=false",
                "-c",
                "core.autocrlf=false",
            ])
            .args(args)
            .output()
            .expect("git runs");
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    /// Stages what git does not ignore, so a self-ignoring directory stays
    /// out of the commit as it would in a user's `git add -A`.
    fn commit(&self, message: &str) {
        self.git(&["add", "-A"]);
        self.git(&["commit", "-q", "--allow-empty", "-m", message]);
    }

    /// The JSON a call printed, having required it to exit 0. Each call runs
    /// the built binary from the root, so a relative run directory resolves
    /// there, and is stopped at [`BOUND`].
    fn ok(&self, args: &[&str]) -> Value {
        let out = self.outside.path().join("call.stdout");
        let err = self.outside.path().join("call.stderr");
        let mut child = Command::new(env!("CARGO_BIN_EXE_tomlctl"))
            .env("TOMLCTL_ROOT", &self.root)
            .env("TOMLCTL_LOCK_TIMEOUT", "5")
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .current_dir(&self.root)
            .stdin(Stdio::null())
            .stdout(File::create(&out).unwrap())
            .stderr(File::create(&err).unwrap())
            .args(args)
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
                panic!("tomlctl {args:?} did not finish within {BOUND:?}");
            }
            std::thread::sleep(Duration::from_millis(50));
        };
        let stdout = fs::read_to_string(&out).unwrap();
        let stderr = fs::read_to_string(&err).unwrap();
        assert!(
            status.success(),
            "tomlctl {args:?} exited {status}\nstdout: {stdout}\nstderr: {stderr}"
        );
        serde_json::from_str(stdout.trim())
            .unwrap_or_else(|e| panic!("tomlctl {args:?}: {e}; stdout:\n{stdout}"))
    }

    /// Every flow-writing verb in the order a run calls them. In tracked mode
    /// the plan is committed before approval, which refuses an uncommitted
    /// plan there; in local mode the plan's own files are ignored.
    fn run_flow(&self, mode: &str) {
        let set = self.ok(&["flow", "tracking", "--set", mode]);
        assert_eq!(set["mode"], mode, "{set}");
        self.ok(&["plan", "open", "--slug", SLUG]);
        self.put(&format!("docs/flows/{SLUG}/brief.md"), BRIEF);
        let decision = self.payload("decision.ndjson", DECISION);
        self.ok(&["plan", "decide", "--slug", SLUG, "--ndjson", &decision]);
        self.ok(&[
            "plan",
            "milestone",
            "add",
            "--slug",
            SLUG,
            "--id",
            "A",
            "--goal",
            "The work",
            "--gate",
            GATE,
        ]);
        let records = self.payload("tasks.toml", TASK_RECORDS);
        self.ok(&["tasks", "add-many", "--slug", SLUG, "--ndjson", &records]);
        if mode == "tracked" {
            self.commit("plan");
        }
        let approved = self.ok(&[
            "plan",
            "approve",
            "--slug",
            SLUG,
            "--review",
            "skipped-low-risk",
            "--reason",
            "One file.",
        ]);
        assert_eq!(approved["ok"], true, "{approved}");

        let bash = self.bash.to_string_lossy().into_owned();
        self.ok(&[
            "tasks",
            "update",
            "1",
            "--slug",
            SLUG,
            "--status",
            "in-progress",
            "--agent",
            "plan-worker-lite",
        ]);
        let checked = self.ok(&[
            "plan",
            "task-check",
            "--slug",
            SLUG,
            "--task",
            "1",
            "--shell",
            &bash,
        ]);
        assert_eq!(checked["counts"]["fail"], 0, "{checked}");
        self.ok(&[
            "tasks",
            "update",
            "1",
            "--slug",
            SLUG,
            "--status",
            "done",
            "--agent",
            "plan-worker-lite",
        ]);
        let list = self.ok(&[
            "plan",
            "emit",
            "gate-list",
            "--slug",
            SLUG,
            "--milestone",
            "A",
            "--run-dir",
            RUN_DIR,
        ]);
        assert_eq!(list["commands"][0]["command"], GATE, "{list}");
        let ran = self.ok(&["gate", "run-list", "--run-dir", RUN_DIR, "--shell", &bash]);
        assert_eq!(ran["counts"]["pass"], 1, "{ran}");
        let blocks = format!("{RUN_DIR}/blocks.txt");
        let recorded = self.ok(&[
            "plan",
            "run",
            "gate",
            "--slug",
            SLUG,
            "--milestone",
            "A",
            "--round",
            "0",
            "--blocks",
            &blocks,
        ]);
        assert_eq!(recorded["gate_passed"], true, "{recorded}");
        let progress = self.ok(&["plan", "progress", "--slug", SLUG]);
        assert_eq!(progress["slug"], SLUG, "{progress}");
        self.ok(&[
            "backlog",
            "add",
            "--summary",
            "A thing seen on the way",
            "--kind",
            "debt",
            "--area",
            "src",
            "--context",
            "Seen while running the flow.",
        ]);
        let head = self.git(&["rev-parse", "HEAD"]);
        let base = format!("--base={}", head.trim());
        let catalogue = self.catalogue().to_string_lossy().into_owned();
        self.ok(&[
            "review",
            "run",
            "start",
            "--slug",
            SLUG,
            "--command",
            "review-v2",
            "--family",
            "code",
            "--depth",
            "quick",
            &base,
            "--builtin",
            &catalogue,
        ]);

        for written in [
            ".claude/.locks",
            ".implement-v2-runs/flow-e2e/progress.json",
            ".implement-v2-runs/flow-e2e/checks/task-1",
            RUN_DIR,
            ".claude/backlog.toml",
            ".claude/flows/flow-e2e/review-v2.toml",
            ".review-v2-runs",
        ] {
            assert!(
                self.root.join(written).exists(),
                "the flow never wrote {written}, so its status proves nothing"
            );
        }
    }

    /// The paths `git status` lists, an untracked directory file by file.
    fn status(&self) -> Vec<String> {
        self.git(&[
            "status",
            "--porcelain",
            "--ignored=no",
            "--untracked-files=all",
        ])
        .lines()
        .map(|line| line.get(3..).unwrap_or_default().to_string())
        .collect()
    }
}

fn listed_under(status: &[String], prefixes: &[&str]) -> Vec<String> {
    status
        .iter()
        .filter(|path| prefixes.iter().any(|prefix| path.starts_with(prefix)))
        .cloned()
        .collect()
}

#[test]
fn local_mode_leaves_no_flow_or_tomlctl_file_in_git_status() {
    let Some(repo) = Repo::new() else {
        return;
    };
    repo.run_flow("local");
    let status = repo.status();
    assert_eq!(
        listed_under(&status, LOCAL_HIDDEN),
        Vec::<String>::new(),
        "git status lists: {status:?}"
    );
}

#[test]
fn tracked_mode_leaves_no_lock_or_run_file_in_git_status() {
    let Some(repo) = Repo::new() else {
        return;
    };
    repo.run_flow("tracked");
    let status = repo.status();
    assert_eq!(
        listed_under(&status, TRACKED_HIDDEN),
        Vec::<String>::new(),
        "git status lists: {status:?}"
    );
    assert!(
        status.iter().any(|path| path == ".claude/backlog.toml"),
        "a tracked-mode store shows as untracked: {status:?}"
    );
}
