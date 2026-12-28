//! `plan gate` and `plan approve` over a flow `plan open` created, seeded with a
//! plan that `plan check` passes and committed to a throwaway repository.

use crate::common::Command;
use serde_json::Value;
use std::fs;
use std::path::{Path, PathBuf};

use crate::common;
use common::{assert_sidecar_matches, committed_fixture, git_command, hex_digest, stdout_json};
use tomlctl::layout::{LENS_SKILL_DIR, REVIEW_STORE_FILE};

const SLUG: &str = "plan-approve";

const BRIEF: &str = "## Intent\nStop the retry storm.\n\n## Non-goals\nNo new helper.\n\n\
                     ## Scope budget\nTwo files.\n\n## Success criteria\nA retry waits.\n";

const BINDING: &str = r#"schema_version = 1

[binding]
branch = "feat/retry"
scope = ["src/**"]
"#;

const ASSUMED: &str = r#"
[[decision]]
id = "D1"
decision = "Use the helper."
provenance = "agent-assumed"
door = "two-way"
binds = ["1"]
"#;

const TASKS: &str = r#"schema_version = 8
last_updated = 2026-11-05

[[specs]]
ref = "add-guard"
outcome = "the guard holds"
accept = [{ behaviour = "a retry waits", check = "cargo test retry", kind = "forward", positive = "", writes_build = false }]
executor = "lite"

[[milestones]]
id = "A"
rationale = "the store"
gates = ["cargo test"]
elaboration = "upfront"
defer_reason = ""

[[items]]
id = 1
ref = "add-guard"
title = "Add guard"
effort = "S"
status = "pending"
milestone = "A"
files = ["src/a.rs"]
"#;

struct Flow {
    _dir: tempfile::TempDir,
    root: PathBuf,
}

impl Flow {
    /// An opened draft holding `plan` and `tasks`, not yet committed.
    fn staged(plan: &str, tasks: &str, brief: &[u8]) -> Self {
        // `sandbox` copies a `git init` built once per git install; its ignore
        // rules are not this fixture's, so they go.
        let (dir, root) = common::sandbox();
        fs::remove_file(root.join(".gitignore")).expect("the sandbox's .gitignore");
        let flow = Self { _dir: dir, root };
        if !flow.root.join(".git").is_dir() {
            flow.git(&["init", "-q", "."]);
        }
        flow.tomlctl(&["plan", "open", "--slug", SLUG])
            .assert()
            .success();
        flow.write("plan.toml", plan.as_bytes());
        flow.write("tasks.toml", tasks.as_bytes());
        flow.write_authored("brief.md", brief);
        flow
    }

    fn committed(plan: &str, tasks: &str, brief: &[u8]) -> Self {
        let flow = Self::staged(plan, tasks, brief);
        committed_fixture::commit(&flow.root, "plan-approve", || flow.commit());
        flow
    }

    fn clean() -> Self {
        Self::committed(BINDING, TASKS, BRIEF.as_bytes())
    }

    fn tomlctl(&self, args: &[&str]) -> Command {
        let mut cmd = Command::cargo_bin("tomlctl").expect("the binary builds");
        cmd.env("TOMLCTL_ROOT", &self.root)
            .env("TOMLCTL_LOCK_TIMEOUT", "5")
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .args(["--error-format", "json"])
            .args(args)
            .write_stdin("");
        cmd
    }

    fn git(&self, args: &[&str]) -> String {
        let out = git_command(&self.root)
            .args(["-c", "core.autocrlf=false"])
            .args(args)
            .output()
            .expect("git runs");
        assert!(
            out.status.success(),
            "git {}: {}",
            args.join(" "),
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    fn commit(&self) {
        self.git(&["add", "-f", "."]);
        self.commit_index();
    }

    fn head(&self) -> String {
        committed_fixture::head(&self.root).unwrap_or_else(|| self.git(&["rev-parse", "HEAD"]))
    }

    fn commit_index(&self) {
        self.git(&[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.invalid",
            "-c",
            "commit.gpgsign=false",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "plan",
        ]);
    }

    fn path(&self, name: &str) -> PathBuf {
        self.root
            .join(".claude")
            .join("flows")
            .join(SLUG)
            .join(name)
    }

    fn write(&self, name: &str, bytes: &[u8]) {
        fs::write(self.path(name), bytes).expect("writable");
    }

    fn authored_path(&self, name: &str) -> PathBuf {
        self.root.join("docs").join("flows").join(SLUG).join(name)
    }

    fn write_authored(&self, name: &str, bytes: &[u8]) {
        fs::write(self.authored_path(name), bytes).expect("writable");
    }

    fn registry(&self) -> PathBuf {
        self.root.join(".claude").join("active-flow.toml")
    }

    fn backlog(&self) -> PathBuf {
        self.root.join(".claude").join("backlog.toml")
    }

    fn toml(&self, path: &Path) -> toml::Value {
        toml::from_str(&fs::read_to_string(path).expect("readable")).expect("valid TOML")
    }

    /// Every store approval writes, so a refusal can be shown to write none.
    fn stores(&self) -> Vec<Option<Vec<u8>>> {
        [
            self.path("plan.toml"),
            self.path("tasks.toml"),
            self.path("context.toml"),
            self.registry(),
            self.backlog(),
        ]
        .iter()
        .map(|path| fs::read(path).ok())
        .collect()
    }

    fn approve(&self, args: &[&str]) -> Value {
        let mut all = vec!["plan", "approve", "--slug", SLUG];
        all.extend_from_slice(args);
        let assert = self.tomlctl(&all).assert().success();
        stdout_json(&assert)
    }

    /// The refusal's message and kind, having checked that it wrote nothing.
    fn refused(&self, args: &[&str]) -> (String, String) {
        let before = self.stores();
        let mut all = vec!["plan", "approve", "--slug", SLUG];
        all.extend_from_slice(args);
        let assert = self.tomlctl(&all).assert().failure();
        assert_eq!(self.stores(), before, "a refusal must write nothing");
        let stderr = String::from_utf8_lossy(&assert.get_output().stderr).to_string();
        let error = common::parse_json_error_envelope(&stderr);
        (
            error["message"].as_str().unwrap_or_default().to_string(),
            error["kind"].as_str().unwrap_or_default().to_string(),
        )
    }

    fn gate(&self) -> Value {
        let assert = self
            .tomlctl(&["plan", "gate", "--slug", SLUG])
            .assert()
            .success();
        stdout_json(&assert)
    }
}

fn skip_args<'a>() -> [&'a str; 4] {
    ["--review", "skipped-low-risk", "--reason", "One-file fix."]
}

#[test]
fn approve_stamps_the_plan_and_activates_the_flow() {
    let flow = Flow::clean();
    let opened = fs::read_to_string(flow.path("context.toml")).expect("readable");
    let aged: Vec<String> = opened
        .lines()
        .map(|line| {
            if line.starts_with("updated") {
                "updated = 2020-01-02".to_string()
            } else {
                line.to_string()
            }
        })
        .collect();
    flow.write("context.toml", format!("{}\n", aged.join("\n")).as_bytes());
    let context_before = flow.toml(&flow.path("context.toml"));
    let head = flow.head();

    let envelope = flow.approve(&skip_args());

    assert_eq!(envelope["ok"], true);
    assert_eq!(envelope["commit"], head.as_str());
    assert_eq!(envelope["transition"]["from"], "draft");
    assert_eq!(envelope["transition"]["to"], "in-progress");

    let plan = flow.toml(&flow.path("plan.toml"));
    let approval = &plan["approval"][0];
    assert_eq!(approval["commit"].as_str(), Some(head.as_str()));
    assert_eq!(approval["by"].as_str(), Some("user"));
    assert_eq!(approval["review"].as_str(), Some("skipped-low-risk"));
    assert_eq!(approval["reason"].as_str(), Some("One-file fix."));
    assert_eq!(
        approval["brief_sha256"].as_str(),
        Some(hex_digest(BRIEF.as_bytes()).as_str())
    );
    assert!(approval["at"].is_datetime(), "{approval:?}");

    let tasks = flow.toml(&flow.path("tasks.toml"));
    assert_eq!(tasks["audit"].as_bool(), Some(true));

    let context = flow.toml(&flow.path("context.toml"));
    assert_eq!(context["status"].as_str(), Some("in-progress"));
    assert_eq!(context["branch"].as_str(), Some("feat/retry"));
    assert_eq!(context["scope"][0].as_str(), Some("src/**"));
    assert_eq!(context["created"], context_before["created"]);
    assert_ne!(context["updated"], context_before["updated"]);
    assert_eq!(context["plan_path"], context_before["plan_path"]);

    let registry = flow.toml(&flow.registry());
    let entry = registry["active"]
        .as_array()
        .expect("the array")
        .iter()
        .find(|row| row["slug"].as_str() == Some(SLUG))
        .expect("the flow is registered");
    assert_eq!(entry["binding"]["branch"].as_str(), Some("feat/retry"));
    assert_eq!(entry["binding"]["scope"][0].as_str(), Some("src/**"));

    for store in [
        flow.path("plan.toml"),
        flow.path("tasks.toml"),
        flow.path("context.toml"),
        flow.registry(),
    ] {
        assert_sidecar_matches(&store);
    }
}

/// A hook exports `GIT_DIR`, and the uncommitted-files check already reads the
/// repository at the root whatever it names. Packing the branch ref leaves
/// `.git/HEAD` nothing loose to name, so git itself is asked.
#[test]
fn approve_stamps_the_roots_head_under_an_exported_git_dir() {
    for packed in [false, true] {
        let flow = Flow::clean();
        let head = flow.head();
        if packed {
            flow.git(&["pack-refs", "--all"]);
        }
        let other = tempfile::tempdir().expect("a temp dir");
        let init = git_command(other.path())
            .args(["init", "-q", "."])
            .status()
            .expect("git runs");
        assert!(init.success());
        let elsewhere = common::empty_commit(other.path(), "elsewhere");
        assert_ne!(elsewhere, head);

        let mut args = vec!["plan", "approve", "--slug", SLUG];
        args.extend(skip_args());
        let assert = flow
            .tomlctl(&args)
            .env("GIT_DIR", other.path().join(".git"))
            .assert()
            .success();
        assert_eq!(
            stdout_json(&assert)["commit"],
            head.as_str(),
            "packed: {packed}"
        );
    }
}

#[test]
fn line_endings_alone_do_not_change_the_stamped_digest() {
    let crlf = BRIEF.replace('\n', "\r\n");
    let flow = Flow::committed(BINDING, TASKS, crlf.as_bytes());
    flow.approve(&skip_args());
    let plan = flow.toml(&flow.path("plan.toml"));
    assert_eq!(
        plan["approval"][0]["brief_sha256"].as_str(),
        Some(hex_digest(BRIEF.as_bytes()).as_str())
    );
}

#[test]
fn an_unanswered_surfaced_decision_is_refused() {
    let plan = format!("{BINDING}{ASSUMED}surfaced = true\n");
    let flow = Flow::committed(&plan, TASKS, BRIEF.as_bytes());
    let (message, kind) = flow.refused(&skip_args());
    assert_eq!(kind, "validation");
    assert!(message.contains("D1"), "{message}");
    assert!(message.contains("surfaced"), "{message}");
}

const OPEN_RUN: &str = "\n[[run]]\nstep = \"prove\"\nstarted = 2026-11-05T12:00:00Z\n\
                        finished = \"\"\n";

#[test]
fn an_open_run_is_refused_naming_the_step_and_the_choice_until_abandoned() {
    let plan = format!("{BINDING}{OPEN_RUN}");
    let flow = Flow::committed(&plan, TASKS, BRIEF.as_bytes());
    let (message, kind) = flow.refused(&skip_args());
    assert_eq!(kind, "validation");
    assert!(
        message.contains("relaunch step prove or plan run abandon --step prove"),
        "{message}"
    );

    flow.tomlctl(&[
        "plan",
        "run",
        "abandon",
        "--slug",
        SLUG,
        "--step",
        "prove",
        "--reason",
        "The session died.",
    ])
    .assert()
    .success();
    flow.commit();
    flow.approve(&skip_args());
}

#[test]
fn an_open_run_does_not_refuse_an_amendment() {
    let flow = Flow::clean();
    flow.approve(&skip_args());
    flow.tomlctl(&[
        "plan",
        "run",
        "start",
        "--slug",
        SLUG,
        "--step",
        "build",
        "--workflow",
        "w",
        "--args-hash",
        "h",
    ])
    .assert()
    .success();
    flow.commit();

    let (message, _) = flow.refused(&skip_args());
    assert!(message.contains("already approved"), "{message}");

    let mut args = skip_args().to_vec();
    args.push("--amend");
    flow.approve(&args);
    let plan = flow.toml(&flow.path("plan.toml"));
    assert_eq!(plan["approval"].as_array().map(Vec::len), Some(2));
}

#[test]
fn a_deleted_brief_refuses_an_amendment_and_the_stage_hint_restores_it() {
    let flow = Flow::clean();
    flow.approve(&skip_args());
    flow.commit();
    fs::remove_file(flow.authored_path("brief.md")).expect("the brief exists");

    let mut args = skip_args().to_vec();
    args.push("--amend");
    let (message, _) = flow.refused(&args);
    assert!(message.contains("plan/brief-missing"), "{message}");

    let stage = |flow: &Flow| {
        let assert = flow
            .tomlctl(&["plan", "stage", "--slug", SLUG])
            .assert()
            .success();
        stdout_json(&assert)
    };
    let report = stage(&flow);
    let next = report["next"].as_str().expect("a next hint");
    let words: Vec<&str> = next.split_whitespace().collect();
    assert_eq!(words[0], "git", "{report}");
    flow.git(&words[1..]);

    let report = stage(&flow);
    assert_eq!(report["next"], "none", "{report}");
    assert_eq!(report["blockers"], serde_json::json!([]), "{report}");
}

#[test]
fn an_answered_surfaced_decision_passes() {
    let plan =
        format!("{BINDING}{ASSUMED}surfaced = true\n").replace("agent-assumed", "user-confirmed");
    let flow = Flow::committed(&plan, TASKS, BRIEF.as_bytes());
    flow.approve(&skip_args());
}

#[test]
fn silent_one_way_door_is_refused_naming_it_and_held_at_prove_by_stage() {
    let plan = format!("{BINDING}{ASSUMED}").replace("two-way", "one-way");
    let flow = Flow::committed(&plan, TASKS, BRIEF.as_bytes());
    let (message, kind) = flow.refused(&skip_args());
    assert_eq!(kind, "validation");
    assert!(message.contains("never surfaced: D1"), "{message}");
    assert!(message.contains("surface"), "{message}");

    let assert = flow
        .tomlctl(&["plan", "stage", "--slug", SLUG])
        .assert()
        .success();
    let report = stdout_json(&assert);
    assert_eq!(report["stage"], "prove", "{report}");
    assert_eq!(report["next"], "plan decide", "{report}");
    let blockers = report["blockers"].to_string();
    assert!(blockers.contains("never surfaced: D1"), "{report}");
}

#[test]
fn silent_one_way_rule_passes_a_one_way_door_the_user_answered() {
    for provenance in ["user-stated", "user-confirmed"] {
        let plan = format!("{BINDING}{ASSUMED}")
            .replace("two-way", "one-way")
            .replace("agent-assumed", provenance);
        let flow = Flow::committed(&plan, TASKS, BRIEF.as_bytes());
        flow.approve(&skip_args());
    }
}

#[test]
fn silent_one_way_rule_leaves_a_surfaced_one_way_door_to_the_unanswered_rule() {
    let plan = format!("{BINDING}{ASSUMED}surfaced = true\n").replace("two-way", "one-way");
    let flow = Flow::committed(&plan, TASKS, BRIEF.as_bytes());
    let (message, _) = flow.refused(&skip_args());
    assert!(message.contains("unanswered: D1"), "{message}");
    assert!(!message.contains("never surfaced"), "{message}");
}

#[test]
fn an_unsurfaced_assumption_does_not_block_approval() {
    let plan = format!("{BINDING}{ASSUMED}");
    let flow = Flow::committed(&plan, TASKS, BRIEF.as_bytes());
    flow.approve(&skip_args());
}

#[test]
fn a_flow_with_no_plan_store_is_refused_naming_plan_open() {
    let flow = Flow::staged(BINDING, TASKS, BRIEF.as_bytes());
    fs::remove_file(flow.path("plan.toml")).expect("plan.toml exists");
    let (message, kind) = flow.refused(&skip_args());
    assert_eq!(kind, "not_found");
    assert!(
        message.contains(&format!("tomlctl plan open --slug {SLUG}")),
        "{message}"
    );
}

#[test]
fn a_plan_check_error_is_refused() {
    let brief = BRIEF.replace("Stop the retry storm.\n", "");
    let flow = Flow::committed(BINDING, TASKS, brief.as_bytes());
    let (message, kind) = flow.refused(&skip_args());
    assert_eq!(kind, "validation");
    assert!(message.contains("plan/brief-section-empty"), "{message}");
}

#[cfg(unix)]
#[test]
fn a_brief_link_leaving_the_authored_directory_is_refused() {
    let flow = Flow::clean();
    let brief = flow.authored_path("brief.md");
    let beside = flow.root.join("elsewhere.md");
    fs::rename(&brief, &beside).expect("moved");
    std::os::unix::fs::symlink(&beside, &brief).expect("link");
    flow.commit();
    let (message, kind) = flow.refused(&skip_args());
    assert_eq!(kind, "validation");
    assert!(message.contains("plan/brief-missing"), "{message}");
}

#[test]
fn a_never_committed_plan_store_is_refused_by_name() {
    let flow = Flow::staged(BINDING, TASKS, BRIEF.as_bytes());
    flow.git(&["add", "-f", ".claude/flows/plan-approve/tasks.toml"]);
    flow.git(&["add", "-f", "docs/flows/plan-approve/brief.md"]);
    flow.commit_index();
    // A repo configured to hide untracked files must not hide this one.
    flow.git(&["config", "status.showUntrackedFiles", "no"]);
    let (message, kind) = flow.refused(&skip_args());
    assert_eq!(kind, "validation");
    assert!(message.contains("plan.toml"), "{message}");
    assert!(!message.contains("brief.md"), "{message}");
}

#[test]
fn an_uncommitted_edit_is_refused_by_name() {
    let flow = Flow::clean();
    flow.write_authored("brief.md", format!("{BRIEF}\nA late thought.\n").as_bytes());
    let (message, _) = flow.refused(&skip_args());
    assert!(
        message.contains("docs/flows/plan-approve/brief.md"),
        "{message}"
    );
}

#[test]
fn an_uncommitted_design_file_is_refused_until_committed() {
    let flow = Flow::clean();
    fs::create_dir_all(flow.authored_path("design")).expect("design dir");
    flow.write_authored("design/notes.md", b"A design note.\n");
    let (message, kind) = flow.refused(&skip_args());
    assert_eq!(kind, "validation");
    assert!(
        message.contains("docs/flows/plan-approve/design/notes.md"),
        "{message}"
    );
    flow.commit();
    flow.approve(&skip_args());
}

#[test]
fn a_flow_with_no_design_directory_still_approves() {
    let flow = Flow::clean();
    assert!(!flow.authored_path("design").exists());
    flow.approve(&skip_args());
}

#[test]
fn notes_stay_out_of_the_committed_set() {
    let flow = Flow::clean();
    fs::create_dir_all(flow.authored_path("notes")).expect("notes dir");
    flow.write_authored("notes/evidence.md", b"Investigator output.\n");
    flow.approve(&skip_args());
}

#[test]
fn an_ignored_plan_store_reads_as_uncommitted() {
    let flow = Flow::staged(BINDING, TASKS, BRIEF.as_bytes());
    fs::write(
        flow.root.join(".gitignore"),
        ".claude/flows/plan-approve/plan.toml\n",
    )
    .expect("gitignore");
    flow.git(&["add", "."]);
    flow.commit_index();
    let (message, _) = flow.refused(&skip_args());
    assert!(message.contains("plan.toml"), "{message}");
}

#[test]
fn local_mode_approve_passes_with_the_plans_own_files_ignored() {
    let flow = Flow::staged(BINDING, TASKS, BRIEF.as_bytes());
    flow.tomlctl(&["flow", "tracking", "--set", "local"])
        .assert()
        .success();
    fs::write(flow.root.join("README"), "code\n").expect("README");
    flow.git(&["add", "."]);
    flow.commit_index();
    let ignored = flow.git(&[
        "status",
        "--porcelain",
        "--ignored",
        "--",
        ".claude/flows/plan-approve/plan.toml",
    ]);
    assert!(ignored.starts_with("!!"), "{ignored}");

    let out = flow.approve(&skip_args());
    assert_eq!(out["commit"], flow.head(), "{out}");
}

#[test]
fn local_mode_approve_still_refuses_an_uncommitted_tracked_plan_file() {
    let flow = Flow::clean();
    flow.tomlctl(&["flow", "tracking", "--set", "local"])
        .assert()
        .success();
    flow.write_authored("brief.md", format!("{BRIEF}\nA late thought.\n").as_bytes());
    let (message, _) = flow.refused(&skip_args());
    assert!(
        message.contains("docs/flows/plan-approve/brief.md"),
        "{message}"
    );
}

#[test]
fn the_review_vocabulary_and_reason_rules_are_validation_refusals() {
    let flow = Flow::clean();

    let (message, kind) = flow.refused(&["--review", "waved"]);
    assert_eq!(kind, "validation");
    assert!(message.contains("skipped-flag"), "{message}");

    for review in ["skipped-low-risk", "skipped-flag"] {
        let (message, kind) = flow.refused(&["--review", review]);
        assert_eq!(kind, "validation");
        assert!(message.contains("--reason"), "{message}");
        let (message, _) = flow.refused(&["--review", review, "--reason", "   "]);
        assert!(message.contains("--reason"), "{message}");
    }
}

#[test]
fn review_ran_needs_a_finished_plan_family_run() {
    let flow = Flow::clean();

    let (message, kind) = flow.refused(&["--review", "ran"]);
    assert_eq!(kind, "validation");
    assert!(message.contains(REVIEW_STORE_FILE), "{message}");

    let run = |family: &str, finished: &str| {
        format!(
            "{REVIEW_VERSION}[[runs]]\nid = \"U1\"\nfamily = \"{family}\"\ndepth = \"standard\"\n\
             finished = \"{finished}\"\n"
        )
    };
    flow.write(REVIEW_STORE_FILE, run("plan", "").as_bytes());
    flow.refused(&["--review", "ran"]);

    flow.write(
        REVIEW_STORE_FILE,
        run("code", "2026-11-05T12:00:00Z").as_bytes(),
    );
    flow.refused(&["--review", "ran"]);

    flow.write(
        REVIEW_STORE_FILE,
        run("plan", "2026-11-05T12:00:00Z").as_bytes(),
    );
    let envelope = flow.approve(&["--review", "ran"]);
    assert_eq!(envelope["ok"], true);
    let plan = flow.toml(&flow.path("plan.toml"));
    assert_eq!(plan["approval"][0]["review"].as_str(), Some("ran"));
}

/// The first line of every review store these tests write.
const REVIEW_VERSION: &str = "schema_version = 3\n\n";

const FINISHED_RUN: &str = "schema_version = 3\n\n\
                            [[runs]]\nid = \"U1\"\nfamily = \"plan\"\ndepth = \"standard\"\n\
                            finished = \"2026-11-05T12:00:00Z\"\n";

fn accept_edit_finding(check: &str) -> String {
    format!(
        "\n[[findings]]\nid = \"F1\"\nrun = \"U1\"\nfamily = \"plan\"\nkind = \"defect\"\n\
         status = \"resolved\"\ntier = \"mechanical\"\ntarget = \"task:add-guard.spec.accept[0]\"\n\
         summary = \"The check proves nothing.\"\n\
         applied = {{ at = \"2026-11-05T12:05:00Z\", tier = \"mechanical\", \
         target = \"task:add-guard.spec.accept[0]\", old = '{{\"check\":\"true\"}}', \
         new = '{{\"behaviour\":\"a retry waits\",\"check\":\"{check}\"}}', by = \"tool\" }}\n"
    )
}

#[test]
fn review_ran_is_refused_for_an_open_user_tier_finding() {
    let flow = Flow::clean();
    let store = format!(
        "{FINISHED_RUN}\n[[findings]]\nid = \"F9\"\nrun = \"U1\"\nfamily = \"plan\"\n\
         kind = \"defect\"\nstatus = \"open\"\ntier = \"user\"\ntarget = \"decision:D1.why\"\n\
         summary = \"Why is thin.\"\n"
    );
    flow.write(REVIEW_STORE_FILE, store.as_bytes());
    let (message, kind) = flow.refused(&["--review", "ran"]);
    assert_eq!(kind, "validation");
    assert!(message.contains("F9"), "{message}");
    assert!(message.contains("user-tier"), "{message}");

    flow.write(
        REVIEW_STORE_FILE,
        store
            .replace("tier = \"user\"", "tier = \"question\"")
            .replace("kind = \"defect\"", "kind = \"advisory\"")
            .as_bytes(),
    );
    let (message, _) = flow.refused(&["--review", "ran"]);
    assert!(message.contains("F9"), "{message}");
    assert!(message.contains("question-tier"), "{message}");

    flow.write(
        REVIEW_STORE_FILE,
        store
            .replace("tier = \"user\"", "tier = \"cited\"")
            .as_bytes(),
    );
    flow.approve(&["--review", "ran"]);
}

#[test]
fn review_ran_is_refused_while_another_plan_run_is_unfinished() {
    let flow = Flow::clean();
    let store = format!(
        "{FINISHED_RUN}\n[[runs]]\nid = \"U2\"\nfamily = \"plan\"\ndepth = \"quick\"\n\
         rechecks = \"U1\"\n"
    );
    flow.write(REVIEW_STORE_FILE, store.as_bytes());
    let (message, kind) = flow.refused(&["--review", "ran"]);
    assert_eq!(kind, "validation");
    assert!(message.contains("U2"), "{message}");
    assert!(message.contains("unfinished"), "{message}");
}

#[test]
fn review_ran_is_refused_for_an_applied_accept_edit_left_unprobed() {
    let flow = Flow::clean();
    flow.write(
        REVIEW_STORE_FILE,
        format!("{FINISHED_RUN}{}", accept_edit_finding("cargo test retry")).as_bytes(),
    );
    let (message, kind) = flow.refused(&["--review", "ran"]);
    assert_eq!(kind, "validation");
    assert!(message.contains("F1"), "{message}");
    assert!(message.contains("unprobed"), "{message}");

    flow.write(
        REVIEW_STORE_FILE,
        format!("{FINISHED_RUN}{}", accept_edit_finding("cargo test other")).as_bytes(),
    );
    flow.approve(&["--review", "ran"]);
}

/// Runs `tomlctl` and returns its stdout as JSON, failing on a non-zero exit.
fn ran(flow: &Flow, args: &[&str]) -> Value {
    let assert = flow.tomlctl(args).assert().success();
    stdout_json(&assert)
}

#[test]
fn review_ran_is_refused_after_review_apply_rewrites_an_accept_entry() {
    let flow = Flow::clean();
    let catalogue = tempfile::tempdir().expect("tempdir");
    let lenses = catalogue.path().join(LENS_SKILL_DIR);
    fs::create_dir_all(&lenses).expect("lens dir");
    fs::write(
        lenses.join("vocabulary.toml"),
        "[routing]\nexecutable = [\"**/*.rs\"]\n",
    )
    .expect("vocabulary");
    let builtin = lenses.to_string_lossy().replace('\\', "/");
    let started = "started = \"2026-11-05T12:00:00Z\"\n";
    flow.write(
        REVIEW_STORE_FILE,
        format!(
            "schema_version = 3\n\n[[runs]]\nid = \"U1\"\ncommand = \"review-plan\"\n\
             family = \"plan\"\ndepth = \"standard\"\n{started}\
             catalogue = {{ builtin = \"{builtin}\" }}\n\n\
             [[cells]]\nid = \"C1\"\nrun = \"U1\"\nwave = 1\nslice = [\"src/**\"]\n\
             concerns = [\"plan-structure\"]\nagent = \"review-finder\"\n\
             reason = \"proposed\"\nstatus = \"assigned\"\n"
        )
        .as_bytes(),
    );

    let tasks_file = format!(".claude/flows/{SLUG}/tasks.toml");
    let entry = serde_json::json!({
        "behaviour": "a retry waits", "check": "cargo test retry", "kind": "forward",
        "positive": "", "writes_build": false,
    });
    let mut fixed = entry.clone();
    fixed["check"] = serde_json::json!("cargo test retry_waits");
    let row = serde_json::json!({
        "kind": "defect", "lens": "plan-structure", "summary": "the check is too broad",
        "severity": "major", "failure_scenario": "an unrelated test passes it",
        "fix": "name the test", "effort": "trivial",
        "counter": "nobody reads it", "grade": "high", "evidence": ["the record shows it"],
        "target": "task:add-guard.spec.accept[0]", "file": tasks_file, "symbol": "add-guard",
        "expect": entry, "new": fixed,
    });
    let payload = flow._dir.path().join("rows.ndjson");
    fs::write(&payload, format!("{row}\n")).expect("payload");
    let added = ran(
        &flow,
        &[
            "review",
            "add",
            "--slug",
            SLUG,
            "--run",
            "U1",
            "--cell",
            "C1",
            "--ndjson",
            payload.to_str().expect("a UTF-8 path"),
        ],
    );
    let id = added["findings"][0]["id"]
        .as_str()
        .unwrap_or_else(|| panic!("no finding minted: {added}"))
        .to_string();
    ran(
        &flow,
        &[
            "review",
            "verdict",
            &id,
            "--slug",
            SLUG,
            "--verdict",
            "confirmed",
            "--by",
            "verifier",
            "--citation",
            &format!("{tasks_file}:1"),
            "--rationale",
            "checked against the record",
        ],
    );
    let applied = ran(&flow, &["review", "apply", &id, "--slug", SLUG]);
    assert_eq!(
        applied["applied"][0]["target"], "task:add-guard.spec.accept[0]",
        "{applied}"
    );

    let store = fs::read_to_string(flow.path(REVIEW_STORE_FILE)).expect("the review store");
    assert!(store.contains(started), "{store}");
    flow.write(
        REVIEW_STORE_FILE,
        store
            .replacen(
                started,
                &format!("{started}finished = \"2026-11-05T12:30:00Z\"\n"),
                1,
            )
            .as_bytes(),
    );
    let (message, kind) = flow.refused(&["--review", "ran"]);
    assert_eq!(kind, "validation");
    assert_eq!(
        message,
        format!(
            "`--review ran` refused: applied findings left a `spec.accept` entry unprobed, \
             so run `plan probes`: {id}"
        )
    );
}

#[test]
fn review_ran_ignores_an_applied_accept_edit_to_an_entry_probes_never_runs() {
    let flow = Flow::clean();
    let tasks = fs::read_to_string(flow.path("tasks.toml")).expect("the task store");
    assert!(tasks.contains("writes_build = false"), "{tasks}");
    flow.write(
        "tasks.toml",
        tasks
            .replace("writes_build = false", "writes_build = true")
            .as_bytes(),
    );
    flow.commit();
    flow.write(
        REVIEW_STORE_FILE,
        format!("{FINISHED_RUN}{}", accept_edit_finding("cargo test retry")).as_bytes(),
    );
    flow.approve(&["--review", "ran"]);
}

#[test]
fn a_flow_past_in_progress_cannot_be_approved() {
    let flow = Flow::clean();
    let context = fs::read_to_string(flow.path("context.toml")).expect("readable");
    flow.write(
        "context.toml",
        context
            .replace("status = \"draft\"", "status = \"complete\"")
            .as_bytes(),
    );
    let (message, kind) = flow.refused(&skip_args());
    assert_eq!(kind, "validation");
    assert!(message.contains("complete"), "{message}");
}

#[test]
fn amend_without_a_prior_approval_is_refused() {
    let flow = Flow::clean();
    let mut args = skip_args().to_vec();
    args.push("--amend");
    let (message, kind) = flow.refused(&args);
    assert_eq!(kind, "validation");
    assert!(message.contains("prior approval"), "{message}");
}

#[test]
fn a_second_approval_needs_amend_and_keeps_the_first_stamp() {
    let flow = Flow::clean();
    flow.approve(&skip_args());
    let first = flow.toml(&flow.path("plan.toml"))["approval"][0].clone();
    flow.commit();

    let (message, kind) = flow.refused(&skip_args());
    assert_eq!(kind, "validation");
    assert!(message.contains("--amend"), "{message}");

    // The changed brief is what `--amend` exists for, so it must not refuse it.
    let revised = format!("{BRIEF}\nA user-agreed change.\n");
    flow.write_authored("brief.md", revised.as_bytes());
    let approved = fs::read_to_string(flow.path("tasks.toml")).expect("the task store");
    let aged: Vec<&str> = approved
        .lines()
        .map(|line| {
            if line.starts_with("last_updated") {
                "last_updated = 2020-01-02"
            } else {
                line
            }
        })
        .collect();
    flow.write("tasks.toml", format!("{}\n", aged.join("\n")).as_bytes());
    flow.commit();
    let head = flow.head();
    let registry = fs::read(flow.registry()).expect("the registry");
    let tasks = fs::read(flow.path("tasks.toml")).expect("the task store");
    let context = fs::read(flow.path("context.toml")).expect("the context");

    let mut args = skip_args().to_vec();
    args.push("--amend");
    let envelope = flow.approve(&args);

    assert_eq!(envelope["commit"], head.as_str());
    assert_eq!(envelope["transition"]["from"], "in-progress");
    assert_eq!(envelope["transition"]["to"], "in-progress");

    let plan = flow.toml(&flow.path("plan.toml"));
    let approvals = plan["approval"].as_array().expect("the array");
    assert_eq!(approvals.len(), 2);
    assert_eq!(approvals[0], first);
    assert_eq!(approvals[1]["commit"].as_str(), Some(head.as_str()));
    assert_eq!(
        approvals[1]["brief_sha256"].as_str(),
        Some(hex_digest(revised.as_bytes()).as_str())
    );
    assert_eq!(
        fs::read(flow.registry()).expect("the registry"),
        registry,
        "an amendment leaves the registry entry alone"
    );
    assert_eq!(fs::read(flow.path("tasks.toml")).expect("the store"), tasks);
    assert_eq!(
        fs::read(flow.path("context.toml")).expect("the context"),
        context
    );
}

/// Approval stamps last, so a run that failed after moving `status` leaves a
/// flow already `in-progress` with no approval, which must stay approvable.
#[test]
fn a_run_that_failed_before_stamping_can_be_rerun() {
    let flow = Flow::clean();
    let context = fs::read_to_string(flow.path("context.toml")).expect("readable");
    flow.write(
        "context.toml",
        context
            .replace("status = \"draft\"", "status = \"in-progress\"")
            .as_bytes(),
    );
    let envelope = flow.approve(&skip_args());
    assert_eq!(envelope["transition"]["from"], "in-progress");
    assert_eq!(envelope["transition"]["to"], "in-progress");
    let plan = flow.toml(&flow.path("plan.toml"));
    assert_eq!(plan["approval"].as_array().map(Vec::len), Some(1));
}

#[test]
fn another_check_error_still_refuses_an_amendment() {
    let flow = Flow::clean();
    flow.approve(&skip_args());
    flow.write_authored(
        "brief.md",
        BRIEF.replace("Stop the retry storm.\n", "").as_bytes(),
    );
    flow.commit();
    let mut args = skip_args().to_vec();
    args.push("--amend");
    let (message, _) = flow.refused(&args);
    assert!(message.contains("plan/brief-section-empty"), "{message}");
    assert!(!message.contains("plan/brief-changed"), "{message}");
}

#[test]
fn closed_backlog_items_are_promoted_and_the_rest_reported() {
    let tasks = format!(
        "{TASKS}\n[[backlog_links]]\nref = \"add-guard\"\n\
         closes = [\"B-0aaaaaaa\", \"B-0bbbbbbb\"]\n\
         refs = [\"B-0ccccccc\"]\n\n\
         [[backlog_links]]\nref = \"no-such-row\"\ncloses = [\"B-0ddddddd\"]\n"
    );
    let row = |id: &str, status: &str, extra: &str| {
        format!(
            "\n[[backlog]]\nid = \"{id}\"\nkind = \"bug\"\nsummary = \"item {id}\"\n\
             area = \"\"\nstatus = \"{status}\"\ncreated = 2026-08-01\n\
             last_seen = 2026-08-01\nseen_count = 1\n{extra}"
        )
    };
    let backlog = format!(
        "schema_version = 1\nlast_updated = 2026-08-01\n{}{}{}{}",
        row("B-0aaaaaaa", "open", ""),
        row(
            "B-0bbbbbbb",
            "dismissed",
            "dismissed = 2026-08-02\ndismiss_reason = \"wontfix\"\n"
        ),
        row("B-0ccccccc", "open", ""),
        row("B-0ddddddd", "open", ""),
    );
    let flow = Flow::staged(BINDING, &tasks, BRIEF.as_bytes());
    fs::write(flow.backlog(), backlog).expect("the backlog");
    flow.commit();

    let envelope = flow.approve(&skip_args());

    assert_eq!(envelope["promoted"], serde_json::json!(["B-0aaaaaaa"]));
    let skipped = envelope["skipped_stale"].as_array().expect("the skips");
    assert_eq!(skipped.len(), 1, "{skipped:?}");
    assert_eq!(skipped[0]["id"], "B-0bbbbbbb");
    assert_eq!(skipped[0]["found"], "dismissed");

    let store = flow.toml(&flow.backlog());
    let rows = store["backlog"].as_array().expect("the rows");
    let status = |id: &str| {
        rows.iter()
            .find(|row| row["id"].as_str() == Some(id))
            .map(|row| {
                (
                    row["status"].as_str().unwrap_or_default().to_string(),
                    row.get("promoted_to")
                        .and_then(toml::Value::as_str)
                        .unwrap_or_default()
                        .to_string(),
                )
            })
            .expect("the row")
    };
    assert_eq!(
        status("B-0aaaaaaa"),
        ("promoted".to_string(), SLUG.to_string())
    );
    assert_eq!(status("B-0bbbbbbb").0, "dismissed");
    assert_eq!(status("B-0ccccccc").0, "open", "`refs` closes nothing");
    assert_eq!(status("B-0ddddddd").0, "open", "no row carries that ref");
}

#[test]
fn an_approval_with_no_links_never_reads_the_backlog() {
    let flow = Flow::clean();
    fs::write(flow.backlog(), "not [[ toml").expect("the backlog");
    let envelope = flow.approve(&skip_args());
    assert_eq!(envelope["promoted"], serde_json::json!([]));
    assert_eq!(envelope["skipped_stale"], serde_json::json!([]));
}

const GATE_PLAN: &str = r#"schema_version = 1

[[decision]]
id = "D1"
decision = "Narrow."
provenance = "agent-assumed"
door = "two-way"
binds = ["1"]
revisit_if = "It widens."

[[decision]]
id = "D2"
decision = "Wide."
provenance = "agent-assumed"
door = "one-way"
binds = ["1", "2", "src/a.rs"]

[[decision]]
id = "D3"
decision = "Stated."
provenance = "user-stated"
door = "one-way"
binds = []

[[run]]
step = "review"
started = 2026-11-05T12:00:00Z
skip_reason = "Low risk."

[[run]]
step = "investigate"
started = 2026-11-05T12:00:00Z
skip_reason = "No unknowns."

[[handover]]
id = "H1"
reason = "restart"
action = "Restart open sessions."
when = "After the run."
done_when = "The new command is listed."
source_task = 1
done = false

[[handover]]
id = "H2"
reason = "attended"
action = "already run"
when = "Earlier."
done_when = "Already true."
source_task = 1
done = true
"#;

const GATE_TASKS: &str = r#"schema_version = 8

[[specs]]
ref = "one"
outcome = "x"
executor = "lite"

[[specs]]
ref = "two"
outcome = "x"
executor = "lite"

[[specs]]
ref = "three"
outcome = "x"
executor = "deep"

[[milestones]]
id = "A"
gates = ["cargo test"]
elaboration = "upfront"
defer_reason = ""

[[milestones]]
id = "B"
gates = []
elaboration = "deferred"
defer_reason = "Depends on A."

[[items]]
id = 1
ref = "one"
title = "One"
effort = "S"
status = "pending"
files = ["a"]

[[items]]
id = 2
ref = "two"
title = "Two"
effort = "S"
status = "pending"
files = ["a", "b", "c"]

[[items]]
id = 3
ref = "three"
title = "Three"
effort = "S"
status = "pending"
files = ["a", "b", "c", "d"]

[[items]]
id = 4
ref = "four"
title = "Four"
effort = "S"
status = "pending"
files = ["a"]
"#;

const GATE_REVIEW: &str = r#"schema_version = 3

[[runs]]
id = "U1"
family = "plan"
depth = "standard"
finished = "2026-11-09T10:00:00Z"

[[runs]]
id = "U2"
family = "plan"
depth = "quick"
rechecks = "U1"
finished = "2026-11-09T11:00:00Z"

[[findings]]
id = "F1"
run = "U1"
family = "plan"
kind = "defect"
status = "resolved"
tier = "mechanical"
target = "task:one.files"
summary = "A path is missing."
applied = { at = "2026-11-09T10:05:00Z", tier = "mechanical", target = "task:one.files", old = '["a"]', new = '["b"]', by = "tool" }

[[findings]]
id = "F2"
run = "U1"
family = "plan"
kind = "defect"
status = "resolved"
tier = "user"
target = "decision:D1.decision"
summary = "The decision is vague."
applied = { at = "2026-11-09T10:06:00Z", tier = "user", target = "decision:D1.decision", old = '"Narrow."', new = '"Narrow, stated."', by = "user" }

[[findings]]
id = "F3"
run = "U1"
family = "plan"
kind = "cleanup"
status = "resolved"
tier = "cited"
target = "task:two.spec.outcome"
summary = "The outcome is loose."
applied = { at = "2026-11-09T10:07:00Z", tier = "user", target = "task:two.spec.outcome", old = '"x"', new = '"y"', by = "user" }

[[findings]]
id = "F4"
run = "U1"
family = "plan"
kind = "defect"
severity = "critical"
status = "open"
tier = "advisory"
target = "task:three.files"
summary = "Four files is too many."

[[findings]]
id = "F5"
run = "U1"
family = "plan"
kind = "defect"
severity = "minor"
status = "open"
target = "task:one.files"
summary = "A minor, not a gate risk."

[[findings]]
id = "F6"
run = "U2"
family = "plan"
kind = "cleanup"
status = "open"
summary = "Raised by the re-check."

[[findings]]
id = "F7"
run = "U1"
family = "code"
kind = "defect"
severity = "critical"
status = "open"
summary = "Not a plan finding."
"#;

#[test]
fn gate_lists_applied_edits_and_review_findings_as_risks() {
    let flow = Flow::staged(GATE_PLAN, GATE_TASKS, BRIEF.as_bytes());
    flow.write(REVIEW_STORE_FILE, GATE_REVIEW.as_bytes());

    let report = flow.gate();

    assert_eq!(
        report["review_edits"],
        serde_json::json!([
            { "id": "F2", "target": "decision:D1.decision", "tier": "user", "by": "user",
              "summary": "The decision is vague." },
            { "id": "F3", "target": "task:two.spec.outcome", "tier": "user", "by": "user",
              "summary": "The outcome is loose." },
            { "id": "F1", "target": "task:one.files", "tier": "mechanical", "by": "tool",
              "summary": "A path is missing." },
        ])
    );
    assert_eq!(
        report["risks"],
        serde_json::json!([
            { "kind": "skip-reason", "detail": "Low risk." },
            { "kind": "review-finding", "id": "F4", "severity": "critical",
              "target": "task:three.files", "summary": "Four files is too many." },
            { "kind": "review-finding", "id": "F6", "severity": "", "target": "",
              "summary": "Raised by the re-check." },
        ])
    );
}

const GATE_VERDICTS: &str = r#"
[[verdicts]]
finding = "F4"
run = "U1"
by = "verifier"
verdict = "confirmed"
severity = "minor"

[[verdicts]]
finding = "F5"
run = "U1"
by = "panel"
verdict = "confirmed"
severity = "minor"

[[verdicts]]
finding = "F5"
run = "U1"
by = "verifier"
verdict = "confirmed"
severity = "critical"

[[verdicts]]
finding = "F5"
run = "U1"
by = "audit"
verdict = "confirmed"
"#;

#[test]
fn gate_risks_take_the_latest_severity_a_verdict_reassessed() {
    let flow = Flow::staged(GATE_PLAN, GATE_TASKS, BRIEF.as_bytes());
    flow.write(
        REVIEW_STORE_FILE,
        format!("{GATE_REVIEW}{GATE_VERDICTS}").as_bytes(),
    );

    let report = flow.gate();

    assert_eq!(
        report["risks"],
        serde_json::json!([
            { "kind": "skip-reason", "detail": "Low risk." },
            { "kind": "review-finding", "id": "F5", "severity": "critical",
              "target": "task:one.files", "summary": "A minor, not a gate risk." },
            { "kind": "review-finding", "id": "F6", "severity": "", "target": "",
              "summary": "Raised by the re-check." },
        ]),
        "a lowered critical drops out and a raised minor joins"
    );
}

#[test]
fn gate_reports_each_item_in_the_screens_order() {
    let flow = Flow::staged(GATE_PLAN, GATE_TASKS, BRIEF.as_bytes());
    let before = flow.stores();

    let report = flow.gate();

    assert_eq!(flow.stores(), before, "the gate writes nothing");
    let keys: Vec<&str> = report
        .as_object()
        .expect("an object")
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        keys,
        [
            "ok",
            "assumptions",
            "one_way_doors",
            "risks",
            "task_mix",
            "review_edits",
            "milestones",
            "deferred_milestones",
            "stops",
            "handovers",
            "gate_lists",
        ]
    );

    let ids = |key: &str| -> Vec<String> {
        report[key]
            .as_array()
            .expect("an array")
            .iter()
            .map(|row| row["id"].as_str().unwrap_or_default().to_string())
            .collect()
    };
    assert_eq!(ids("assumptions"), ["D2", "D1"], "ranked by what they bind");
    assert_eq!(report["assumptions"][1]["revisit_if"], "It widens.");
    assert_eq!(ids("one_way_doors"), ["D2", "D3"]);

    assert_eq!(
        report["risks"],
        serde_json::json!([{ "kind": "skip-reason", "detail": "Low risk." }])
    );
    assert_eq!(
        report["task_mix"],
        serde_json::json!([
            { "files": "1", "executor": "", "tasks": 1 },
            { "files": "1", "executor": "lite", "tasks": 1 },
            { "files": "2-3", "executor": "lite", "tasks": 1 },
            { "files": "4+", "executor": "deep", "tasks": 1 },
        ])
    );
    assert_eq!(report["review_edits"], serde_json::json!([]));
    assert_eq!(
        report["deferred_milestones"],
        serde_json::json!([{ "id": "B", "reason": "Depends on A." }])
    );
    assert_eq!(
        report["stops"],
        serde_json::json!([{ "kind": "gate", "milestone": "A", "command": "cargo test" }])
    );
    assert_eq!(
        report["gate_lists"],
        serde_json::json!([
            { "milestone": "A", "commands": 1, "proofs": 0 },
            { "milestone": "B", "commands": 0, "proofs": 0 },
        ])
    );
    assert_eq!(
        report["handovers"],
        serde_json::json!([{
            "id": "H1",
            "reason": "restart",
            "action": "Restart open sessions.",
            "when": "After the run.",
            "done_when": "The new command is listed.",
            "source_task": 1,
            "blocks": []
        }])
    );
}

#[test]
fn the_gate_shows_what_milestones_serve() {
    let tasks = format!(
        "{}\n{}",
        TASKS.replace(
            "rationale = \"the store\"",
            "rationale = \"the store\"\nserves = [\"S1\", \"S3\"]"
        ),
        r#"
[[milestones]]
id = "B"
rationale = "the sweep"
support = "cleanup"
elaboration = "deferred"
defer_reason = "Depends on A."

[[milestones]]
id = "C"
rationale = "the reader"
elaboration = "elaborated"
defer_reason = "Waited on A."
"#
    );
    let flow = Flow::staged(BINDING, &tasks, BRIEF.as_bytes());
    assert_eq!(
        flow.gate()["milestones"],
        serde_json::json!([
            { "id": "A", "goal": "the store", "serves": ["S1", "S3"], "support": "",
              "state": "upfront", "reason": "" },
            { "id": "B", "goal": "the sweep", "serves": [], "support": "cleanup",
              "state": "deferred", "reason": "Depends on A." },
            { "id": "C", "goal": "the reader", "serves": [], "support": "",
              "state": "elaborated", "reason": "" },
        ])
    );
}

#[test]
fn the_gate_leaves_out_a_dropped_milestone() {
    let tasks = format!(
        "{TASKS}{}",
        r#"
[[milestones]]
id = "B"
rationale = "the deploy"
gates = ["cargo test b", "npm run deploy-b"]
elaboration = "upfront"
defer_reason = ""
"#
    );
    let flow = Flow::staged(BINDING, &tasks, BRIEF.as_bytes());
    let named = || -> Vec<Vec<String>> {
        let report = flow.gate();
        [
            ("milestones", "id"),
            ("stops", "milestone"),
            ("gate_lists", "milestone"),
        ]
        .map(|(key, field)| {
            let rows = report[key].as_array().expect("an array");
            rows.iter()
                .map(|row| row[field].as_str().expect("an id").to_string())
                .collect()
        })
        .to_vec()
    };
    assert_eq!(
        named(),
        [vec!["A", "B"], vec!["A", "B", "B"], vec!["A", "B"]]
    );

    flow.tomlctl(&[
        "plan",
        "milestone",
        "drop",
        "--slug",
        SLUG,
        "--id",
        "B",
        "--reason",
        "not wanted",
    ])
    .assert()
    .success();
    assert_eq!(named(), [["A"], ["A"], ["A"]]);

    flow.tomlctl(&[
        "tasks",
        "add",
        "--slug",
        SLUG,
        "--title",
        "Back in B",
        "--milestone",
        "B",
        "--effort",
        "S",
    ])
    .assert()
    .failure();
    assert_eq!(named(), [["A"], ["A"], ["A"]]);
}

const CLASSED_PLAN: &str = r#"schema_version = 4

[[decision]]
id = "D1"
decision = "Unclassed and wide."
provenance = "agent-assumed"
door = "two-way"
binds = ["1", "2", "3"]

[[decision]]
id = "D2"
decision = "A compromise."
provenance = "agent-assumed"
door = "two-way"
class = "compromise"
binds = ["1"]

[[decision]]
id = "D3"
decision = "A narrow look."
provenance = "agent-assumed"
door = "two-way"
class = "look"
binds = ["1"]

[[decision]]
id = "D4"
decision = "A wide look."
provenance = "agent-assumed"
door = "two-way"
class = "look"
binds = ["1", "2"]
"#;

#[test]
fn gate_groups_assumptions_by_class_in_vocabulary_order_with_unclassed_last() {
    let flow = Flow::staged(CLASSED_PLAN, TASKS, BRIEF.as_bytes());
    let report = flow.gate();
    let rows = report["assumptions"].as_array().expect("an array");
    let ids: Vec<&str> = rows.iter().filter_map(|row| row["id"].as_str()).collect();
    assert_eq!(ids, ["D4", "D3", "D2", "D1"], "{report}");
    assert_eq!(rows[0]["class"], "look");
    assert_eq!(rows[3]["class"], Value::Null);
}

#[test]
fn gate_on_a_plan_with_no_records_reports_empty_arrays() {
    let flow = Flow::staged(BINDING, TASKS, BRIEF.as_bytes());
    let report = flow.gate();
    for key in [
        "assumptions",
        "one_way_doors",
        "risks",
        "review_edits",
        "deferred_milestones",
    ] {
        assert_eq!(report[key], serde_json::json!([]), "{key}");
    }
}

const EDITED_TARGET: &str = "task:add-guard.files";

/// A flow whose plan-family review runs start through `review run start`, so
/// each records the plan digest a real run would.
struct Reviewed {
    flow: Flow,
    _catalogue: tempfile::TempDir,
    builtin: String,
}

impl Reviewed {
    fn new() -> Self {
        let catalogue = tempfile::tempdir().expect("tempdir");
        let lenses = catalogue.path().join(LENS_SKILL_DIR);
        fs::create_dir_all(&lenses).expect("lens dir");
        fs::write(
            lenses.join("vocabulary.toml"),
            "[routing]\nexecutable = [\"**/*.rs\"]\n",
        )
        .expect("vocabulary");
        Self {
            flow: Flow::clean(),
            builtin: lenses.to_string_lossy().replace('\\', "/"),
            _catalogue: catalogue,
        }
    }

    /// Starts a plan-family run with `set` as `--set` pairs and returns its id.
    fn start(&self, set: &[&str]) -> String {
        let mut args = vec![
            "review",
            "run",
            "start",
            "--slug",
            SLUG,
            "--command",
            "review-plan",
            "--family",
            "plan",
            "--depth",
            "quick",
            "--base",
            "HEAD",
            "--builtin",
            self.builtin.as_str(),
        ];
        for pair in set {
            args.extend(["--set", *pair]);
        }
        ran(&self.flow, &args)["run"]
            .as_str()
            .expect("start names its run")
            .to_string()
    }

    fn finish(&self, run: &str) {
        ran(
            &self.flow,
            &[
                "review",
                "run",
                "finish",
                run,
                "--slug",
                SLUG,
                "--incomplete",
                "a fixture run with no cells",
            ],
        );
    }

    fn reviewed(&self, set: &[&str]) -> String {
        let run = self.start(set);
        self.finish(&run);
        run
    }

    /// Moves the row's file list, the edit no finding made, and commits it.
    fn edit_by_hand(&self) {
        let tasks = fs::read_to_string(self.flow.path("tasks.toml")).expect("the task store");
        assert!(tasks.contains("files = [\"src/a.rs\"]"), "{tasks}");
        self.flow.write(
            "tasks.toml",
            tasks
                .replace("files = [\"src/a.rs\"]", "files = [\"src/b.rs\"]")
                .as_bytes(),
        );
        self.flow.commit();
    }

    fn delta(&self) -> Value {
        ran(&self.flow, &["plan", "stage", "--slug", SLUG])["review_delta"].clone()
    }

    /// Opens a run holding one cell and a confirmed, cited finding on it that
    /// adds `src/c.rs` to the row's files; returns the run and the finding.
    fn confirmed_files_fix(&self) -> (String, String) {
        let run = self.start(&[]);
        let store = fs::read_to_string(self.flow.path(REVIEW_STORE_FILE)).expect("the store");
        self.flow.write(
            REVIEW_STORE_FILE,
            format!(
                "{store}\n[[cells]]\nid = \"C1\"\nrun = \"{run}\"\nwave = 1\n\
                 slice = [\"src/**\"]\nconcerns = [\"plan-structure\"]\n\
                 agent = \"review-finder\"\nreason = \"proposed\"\nstatus = \"assigned\"\n"
            )
            .as_bytes(),
        );
        let tasks_file = format!(".claude/flows/{SLUG}/tasks.toml");
        let row = serde_json::json!({
            "kind": "defect", "lens": "plan-structure", "summary": "a file is missing",
            "severity": "major", "failure_scenario": "the worker cannot edit src/c.rs",
            "fix": "add the file", "effort": "trivial",
            "counter": "nobody edits it", "grade": "high", "evidence": ["the record shows it"],
            "target": EDITED_TARGET, "file": tasks_file, "symbol": "add-guard",
            "expect": ["src/a.rs"], "new": ["src/a.rs", "src/c.rs"],
        });
        let payload = self.flow._dir.path().join("rows.ndjson");
        fs::write(&payload, format!("{row}\n")).expect("payload");
        let added = ran(
            &self.flow,
            &[
                "review",
                "add",
                "--slug",
                SLUG,
                "--run",
                &run,
                "--cell",
                "C1",
                "--ndjson",
                payload.to_str().expect("a UTF-8 path"),
            ],
        );
        let id = added["findings"][0]["id"]
            .as_str()
            .unwrap_or_else(|| panic!("no finding minted: {added}"))
            .to_string();
        ran(
            &self.flow,
            &[
                "review",
                "verdict",
                &id,
                "--slug",
                SLUG,
                "--verdict",
                "confirmed",
                "--by",
                "verifier",
                "--citation",
                &format!("{tasks_file}:1"),
                "--rationale",
                "checked against the record",
            ],
        );
        (run, id)
    }

    fn apply(&self, id: &str) -> Value {
        ran(&self.flow, &["review", "apply", id, "--slug", SLUG])
    }

    /// The `plan_digest` entry for the edited target on run `run`.
    fn digest_entry(&self, run: &str) -> Option<String> {
        let store = self.flow.toml(&self.flow.path(REVIEW_STORE_FILE));
        store["runs"]
            .as_array()
            .expect("the runs")
            .iter()
            .find(|row| row["id"].as_str() == Some(run))
            .and_then(|row| row.get("plan_digest"))
            .and_then(|digest| digest.get(EDITED_TARGET))
            .and_then(|hash| hash.as_str())
            .map(str::to_string)
    }

    /// Replaces `from` with `to` in the task store, an edit no finding made.
    fn retype_files(&self, from: &str, to: &str) {
        let tasks = fs::read_to_string(self.flow.path("tasks.toml")).expect("the task store");
        assert!(tasks.contains(from), "{tasks}");
        self.flow
            .write("tasks.toml", tasks.replace(from, to).as_bytes());
    }

    fn delta_risks(&self) -> Vec<Value> {
        self.flow.gate()["risks"]
            .as_array()
            .expect("risks")
            .iter()
            .filter(|risk| risk["kind"] == "review-delta")
            .cloned()
            .collect()
    }
}

#[test]
fn an_unchanged_plan_approves_after_a_digested_run() {
    let review = Reviewed::new();
    review.reviewed(&[]);
    let store = review.flow.toml(&review.flow.path(REVIEW_STORE_FILE));
    let digest = store["runs"][0]["plan_digest"]
        .as_table()
        .expect("a plan-family run records its digest");
    assert!(digest.contains_key(EDITED_TARGET), "{digest:?}");
    assert_eq!(review.delta(), serde_json::json!([]));
    assert!(review.delta_risks().is_empty());

    review.flow.approve(&["--review", "ran"]);
    let plan = review.flow.toml(&review.flow.path("plan.toml"));
    assert!(plan["approval"][0].get("delta_waiver").is_none(), "{plan}");
}

#[test]
fn an_edit_after_the_review_run_refuses_approval_until_waived() {
    let review = Reviewed::new();
    review.reviewed(&[]);
    review.edit_by_hand();

    assert_eq!(review.delta(), serde_json::json!([EDITED_TARGET]));
    assert_eq!(
        review.delta_risks(),
        [serde_json::json!({ "kind": "review-delta", "targets": [EDITED_TARGET] })]
    );
    let (message, kind) = review.flow.refused(&["--review", "ran"]);
    assert_eq!(kind, "validation");
    assert!(message.contains(EDITED_TARGET), "{message}");
    assert!(message.contains("--waive-review-delta"), "{message}");
    review
        .flow
        .refused(&["--review", "ran", "--waive-review-delta", "  "]);

    let why = "Only the file list moved, which the gate rereads.";
    review
        .flow
        .approve(&["--review", "ran", "--waive-review-delta", why]);
    let plan = review.flow.toml(&review.flow.path("plan.toml"));
    assert_eq!(plan["approval"][0]["delta_waiver"].as_str(), Some(why));
}

#[test]
fn a_full_run_finished_after_the_edit_clears_the_delta() {
    let review = Reviewed::new();
    review.reviewed(&[]);
    review.edit_by_hand();

    let open = review.start(&[]);
    assert_eq!(
        review.delta(),
        serde_json::json!([EDITED_TARGET]),
        "a started run covers nothing until it finishes"
    );
    review.finish(&open);
    assert_eq!(review.delta(), serde_json::json!([]));
    assert!(review.delta_risks().is_empty());
    review.flow.approve(&["--review", "ran"]);
}

#[test]
fn only_a_delta_scoped_recheck_clears_a_hand_edit() {
    let review = Reviewed::new();
    let full = review.reviewed(&[]);
    review.edit_by_hand();

    let rechecks = format!("rechecks={full}");
    let plain = review.reviewed(&[&rechecks]);
    let store = review.flow.toml(&review.flow.path(REVIEW_STORE_FILE));
    let digest = store["runs"][1]["plan_digest"]
        .as_table()
        .expect("a re-check records the digest of what it re-checks");
    assert!(
        digest.is_empty(),
        "{plain} re-checks no applied edit: {digest:?}"
    );
    assert_eq!(review.delta(), serde_json::json!([EDITED_TARGET]));
    review.flow.refused(&["--review", "ran"]);

    review.reviewed(&[&rechecks, "recheck_scope=delta"]);
    let store = review.flow.toml(&review.flow.path(REVIEW_STORE_FILE));
    let digest = store["runs"][2]["plan_digest"]
        .as_table()
        .expect("a digest");
    assert_eq!(
        digest.keys().collect::<Vec<_>>(),
        [EDITED_TARGET],
        "a delta-scoped re-check digests the delta at its start"
    );
    assert_eq!(review.delta(), serde_json::json!([]));
    review.flow.approve(&["--review", "ran"]);
}

#[test]
fn apply_refreshes_digest_so_an_applied_record_leaves_review_delta() {
    let review = Reviewed::new();
    let (run, id) = review.confirmed_files_fix();
    let started = review
        .digest_entry(&run)
        .expect("a full run digests the target");

    let applied = review.apply(&id);
    assert_eq!(applied["applied"][0]["target"], EDITED_TARGET, "{applied}");
    let refreshed = review.digest_entry(&run).expect("the entry stays");
    assert_ne!(
        refreshed, started,
        "the applied record is digested as written"
    );
    review.finish(&run);

    assert_eq!(review.delta(), serde_json::json!([]));
    assert!(review.delta_risks().is_empty());
}

#[test]
fn apply_refreshes_digest_but_a_hand_edit_after_the_apply_is_listed_again() {
    let review = Reviewed::new();
    let (run, id) = review.confirmed_files_fix();
    review.apply(&id);
    review.finish(&run);
    assert_eq!(review.delta(), serde_json::json!([]));

    review.retype_files("\"src/c.rs\"", "\"src/d.rs\"");
    assert_eq!(review.delta(), serde_json::json!([EDITED_TARGET]));
    assert_eq!(review.delta_risks().len(), 1);
}

#[test]
fn apply_refreshes_digest_never_when_the_apply_changes_nothing() {
    let review = Reviewed::new();
    let (run, id) = review.confirmed_files_fix();
    review.retype_files(
        "files = [\"src/a.rs\"]",
        "files = [\"src/a.rs\", \"src/c.rs\"]",
    );
    let started = review.digest_entry(&run);

    let applied = review.apply(&id);
    assert_eq!(applied["already"], serde_json::json!([id]), "{applied}");
    assert_eq!(review.digest_entry(&run), started);
    review.finish(&run);
    assert_eq!(
        review.delta(),
        serde_json::json!([EDITED_TARGET]),
        "an edit made by hand stays in the delta even when an apply finds it made"
    );
}

#[test]
fn an_amendment_reports_the_delta_and_never_refuses_it() {
    let review = Reviewed::new();
    review.reviewed(&[]);
    review.flow.approve(&["--review", "ran"]);
    review.flow.commit();
    review.edit_by_hand();

    assert_eq!(review.delta(), serde_json::json!([EDITED_TARGET]));
    assert_eq!(review.delta_risks().len(), 1);
    review.flow.approve(&["--review", "ran", "--amend"]);
    let plan = review.flow.toml(&review.flow.path("plan.toml"));
    let approvals = plan["approval"].as_array().expect("the approvals");
    assert_eq!(approvals.len(), 2);
    assert!(approvals[1].get("delta_waiver").is_none(), "{plan}");
}

#[test]
fn apply_refreshes_a_later_run_that_digested_the_same_record() {
    let review = Reviewed::new();
    let (first, id) = review.confirmed_files_fix();
    let later = review.start(&[]);
    let started = review
        .digest_entry(&later)
        .expect("the later run digests the target");

    review.apply(&id);
    assert_ne!(review.digest_entry(&later), Some(started));
    review.finish(&first);
    review.finish(&later);

    assert_eq!(review.delta(), serde_json::json!([]));
    assert!(review.delta_risks().is_empty());
}
