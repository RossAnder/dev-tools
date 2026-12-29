//! `tomlctl review run start|update` and `review schema` against a sandbox
//! repo. Every start passes `--builtin` so no test reads the developer's
//! claude dir.

use crate::common;

use std::fs;
use std::path::{Path, PathBuf};

use common::{cli, git_available, git_command, refresh_sidecar, sandbox, sign_commits};
use serde_json::{Value as JsonValue, json};

const SCOPE: &str = "t";

const VOCABULARY: &str = r#"
[signals."lang:rust"]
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

struct Repo {
    _dir: tempfile::TempDir,
    _catalogue: tempfile::TempDir,
    root: PathBuf,
    builtin: PathBuf,
    /// The first commit: `src/a.rs` with three lines.
    first: String,
}

fn git(root: &Path, args: &[&str]) -> String {
    let out = git_command(root)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "-c",
            "commit.gpgsign=false",
        ])
        .args(args)
        .output()
        .expect("git runs");
    assert!(
        out.status.success(),
        "git {args:?}: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

/// A repo with two commits: the second changes `src/a.rs` (+2 −1) and adds a
/// five-line `docs/x.md`.
fn repo() -> Option<Repo> {
    if !git_available() {
        eprintln!("skipping: git is not available");
        return None;
    }
    let (dir, root) = sandbox();
    fs::create_dir_all(root.join("src")).unwrap();
    fs::write(root.join("src/a.rs"), "one\ntwo\nthree\n").unwrap();
    git(&root, &["add", "src/a.rs"]);
    git(&root, &["commit", "-q", "-m", "first"]);
    let first = git(&root, &["rev-parse", "HEAD"]);
    fs::write(root.join("src/a.rs"), "one\nTWO\nthree\nfour\n").unwrap();
    fs::create_dir_all(root.join("docs")).unwrap();
    fs::write(root.join("docs/x.md"), "1\n2\n3\n4\n5\n").unwrap();
    git(&root, &["add", "src/a.rs", "docs/x.md"]);
    git(&root, &["commit", "-q", "-m", "second"]);

    let catalogue = tempfile::tempdir().unwrap();
    let builtin = catalogue.path().join(tomlctl::layout::LENS_SKILL_DIR);
    fs::create_dir_all(builtin.join("lenses")).unwrap();
    fs::write(builtin.join("vocabulary.toml"), VOCABULARY).unwrap();
    fs::write(builtin.join("lenses/correctness.md"), CORRECTNESS).unwrap();
    Some(Repo {
        _dir: dir,
        _catalogue: catalogue,
        root,
        builtin,
        first,
    })
}

impl Repo {
    fn tomlctl(&self) -> common::Command {
        let mut cmd = cli(&self.root);
        cmd.env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE");
        cmd
    }

    /// `--base=<rev>`, so an option-shaped rev reaches tomlctl as the value.
    fn start_args(&self, base: &str) -> Vec<String> {
        [
            "review",
            "run",
            "start",
            "--scope",
            SCOPE,
            "--command",
            "review",
            "--family",
            "code",
            "--depth",
            "quick",
            &format!("--base={base}"),
            "--builtin",
        ]
        .iter()
        .map(|s| s.to_string())
        .chain(std::iter::once(self.builtin.display().to_string()))
        .collect()
    }

    /// The project lens layer as an absolute `--project` value.
    fn project(&self) -> String {
        self.root
            .join(".claude/review-lenses")
            .display()
            .to_string()
    }

    fn start(&self, base: &str, extra: &[&str]) -> JsonValue {
        let out = self
            .tomlctl()
            .args(self.start_args(base))
            .args(extra)
            .assert()
            .success();
        serde_json::from_slice(&out.get_output().stdout).expect("start prints JSON")
    }

    fn start_fails(&self, base: &str, extra: &[&str]) -> String {
        let out = self
            .tomlctl()
            .args(self.start_args(base))
            .args(extra)
            .assert()
            .failure();
        String::from_utf8_lossy(&out.get_output().stderr).to_string()
    }

    fn update(&self, run: &str, set_json: &str) -> assert_cmd::assert::Assert {
        self.tomlctl()
            .args([
                "review",
                "run",
                "update",
                run,
                "--scope",
                SCOPE,
                "--set-json",
            ])
            .arg(set_json)
            .assert()
    }

    fn store(&self) -> PathBuf {
        common::scope_review_store_path(&self.root, SCOPE)
    }

    fn runs_root(&self) -> PathBuf {
        self.root.join(tomlctl::layout::REVIEW_RUNS_DIR)
    }

    fn runs_dir(&self) -> PathBuf {
        common::review_runs_dir(&self.root, &format!("scope-{SCOPE}"))
    }

    fn read_store(&self) -> toml::Value {
        toml::from_str(&fs::read_to_string(self.store()).unwrap()).expect("the store parses")
    }

    fn run(&self, index: usize) -> toml::Value {
        self.read_store()["runs"][index].clone()
    }
}

#[test]
fn run_start_mints_sequential_ids_and_creates_run_dir() {
    let Some(repo) = repo() else { return };
    let one = repo.start(&repo.first, &[]);
    let two = repo.start(&repo.first, &[]);
    assert_eq!(one["run"], "U1");
    assert_eq!(two["run"], "U2");
    assert_eq!(one["dir"], ".review-runs/scope-t/U1");
    assert!(
        !repo.root.join(".claude/review-runs").exists(),
        "nothing lands under .claude/"
    );
    for run in ["U1", "U2"] {
        assert!(
            repo.runs_dir().join(run).join("payloads").is_dir(),
            "{run} has its run directory"
        );
    }
    let store = repo.read_store();
    let runs = store["runs"].as_array().unwrap();
    assert_eq!(runs.len(), 2);
    let started = runs[0]["started"].as_str().unwrap();
    assert!(
        started.ends_with('Z') && started.len() == 20,
        "started is a UTC second stamp: {started}"
    );
    assert_eq!(runs[0]["command"].as_str(), Some("review"));
    assert_eq!(runs[0]["depth"].as_str(), Some("quick"));
}

#[test]
fn run_start_records_catalogue_and_changed_lines() {
    let Some(repo) = repo() else { return };
    fs::create_dir_all(repo.root.join(".claude/review-lenses")).unwrap();
    fs::write(
        repo.root.join(".claude/review-lenses/config.toml"),
        "enable = []\n",
    )
    .unwrap();

    let printed = repo.start(
        &repo.first,
        &[
            "--set-json",
            r#"scope=["src/**"]"#,
            "--set",
            "substrate=workflow",
            "--project",
            &repo.project(),
        ],
    );
    assert_eq!(
        printed["changed_lines"], 3,
        "src/a.rs +2 -1; docs/ is out of scope"
    );
    assert_eq!(printed["base"], repo.first.as_str());

    let run = repo.run(0);
    assert_eq!(
        run["base"].as_str(),
        Some(repo.first.as_str()),
        "stored as the sha"
    );
    assert_eq!(run["changed_lines"].as_integer(), Some(3));
    assert_eq!(run["substrate"].as_str(), Some("workflow"));
    let catalogue = &run["catalogue"];
    let builtin = catalogue["builtin"].as_str().unwrap();
    assert!(
        Path::new(builtin).is_absolute() && builtin.ends_with(tomlctl::layout::LENS_SKILL_DIR),
        "builtin is recorded absolute: {builtin}"
    );
    assert_eq!(catalogue["project"].as_str(), Some(".claude/review-lenses"));
    for sha in ["tree_sha", "config_sha"] {
        let value = catalogue[sha].as_str().unwrap_or_default();
        assert_eq!(value.len(), 64, "{sha} is a sha256: {value:?}");
    }

    let project = repo.project();
    let accept = ["--project", project.as_str()];
    let unchanged = repo.start(
        "HEAD",
        &["--set-json", r#"scope=["src/**"]"#, accept[0], accept[1]],
    );
    assert_eq!(
        unchanged["changed_lines"], 4,
        "no diff falls back to the scope's tracked line count"
    );
    let whole = repo.start(&repo.first, &accept);
    assert_eq!(whole["changed_lines"], 8, "no scope is the whole repo");
}

#[test]
fn run_start_ignores_the_runs_root() {
    let Some(repo) = repo() else { return };
    let ignore = repo.runs_root().join(".gitignore");
    repo.start(&repo.first, &[]);
    assert_eq!(fs::read_to_string(&ignore).unwrap(), "*\n");

    fs::write(&ignore, "custom\n").unwrap();
    repo.start(&repo.first, &[]);
    assert_eq!(
        fs::read_to_string(&ignore).unwrap(),
        "custom\n",
        "an existing ignore file is kept"
    );
}

/// Commits a project lens layer on top of `repo`, so `repo.first..HEAD`
/// changes it.
fn commit_project_layer(repo: &Repo) {
    fs::create_dir_all(repo.root.join(".claude/review-lenses")).unwrap();
    fs::write(
        repo.root.join(".claude/review-lenses/config.toml"),
        "enable = []\n",
    )
    .unwrap();
    git(&repo.root, &["add", ".claude/review-lenses/config.toml"]);
    git(&repo.root, &["commit", "-q", "-m", "project layer"]);
}

#[test]
fn run_start_refuses_a_project_layer_the_range_changes() {
    let Some(repo) = repo() else { return };
    commit_project_layer(&repo);
    let stderr = repo.start_fails(&repo.first, &[]);
    assert!(
        stderr.contains(".claude/review-lenses/config.toml") && stderr.contains("--project"),
        "names the changed path and the way to accept it: {stderr}"
    );
    assert!(!repo.store().exists(), "no run is minted");

    repo.start(&repo.first, &["--project", &repo.project()]);
    let catalogue = &repo.run(0)["catalogue"];
    assert_eq!(
        catalogue["project_layer_changed"],
        toml::Value::Array(vec![".claude/review-lenses/config.toml".into()]),
        "an accepted layer is recorded: {catalogue}"
    );

    let unchanged = repo.start("HEAD", &[]);
    assert_eq!(
        unchanged["run"], "U2",
        "a range that leaves the layer alone starts"
    );
    assert!(
        repo.run(1)["catalogue"]
            .get("project_layer_changed")
            .is_none()
    );
}

#[test]
fn run_start_refuses_a_project_layer_changed_after_head() {
    let Some(repo) = repo() else { return };
    let head = git(&repo.root, &["rev-parse", "HEAD"]);
    commit_project_layer(&repo);
    let stderr = repo.start_fails(&repo.first, &["--head", &head]);
    assert!(
        stderr.contains(".claude/review-lenses/config.toml") && stderr.contains("--project"),
        "a layer committed past --head is still the one loaded: {stderr}"
    );
    assert!(!repo.store().exists(), "no run is minted");

    repo.start(
        &repo.first,
        &["--head", &head, "--project", &repo.project()],
    );
    assert_eq!(
        repo.run(0)["catalogue"]["project_layer_changed"],
        toml::Value::Array(vec![".claude/review-lenses/config.toml".into()]),
    );
}

#[test]
fn run_start_refuses_an_uncommitted_project_layer() {
    let Some(repo) = repo() else { return };
    commit_project_layer(&repo);
    let layer = repo.root.join(".claude/review-lenses");
    fs::write(layer.join("config.toml"), "enable = []\n# edited\n").unwrap();
    let stderr = repo.start_fails("HEAD", &[]);
    assert!(
        stderr.contains(".claude/review-lenses/config.toml") && stderr.contains("--project"),
        "an unstaged edit is refused: {stderr}"
    );

    git(
        &repo.root,
        &["checkout", "--", ".claude/review-lenses/config.toml"],
    );
    fs::create_dir_all(layer.join("lenses")).unwrap();
    fs::write(layer.join("lenses/extra.md"), "untracked\n").unwrap();
    let stderr = repo.start_fails("HEAD", &[]);
    assert!(
        stderr.contains(".claude/review-lenses/lenses/extra.md"),
        "an untracked file is refused: {stderr}"
    );
    assert!(!repo.store().exists(), "no run is minted");

    fs::remove_file(layer.join("lenses/extra.md")).unwrap();
    fs::write(layer.join("config.toml"), "enable = []\n# edited\n").unwrap();
    repo.start("HEAD", &["--project", &repo.project()]);
    assert_eq!(
        repo.run(0)["catalogue"]["project_layer_changed"],
        toml::Value::Array(vec![".claude/review-lenses/config.toml".into()]),
        "an explicit --project accepts the edited layer"
    );
}

#[test]
fn run_catalogue_refuses_drift_since_start() {
    let Some(repo) = repo() else { return };
    repo.start(&repo.first, &[]);
    let survey = || {
        repo.tomlctl()
            .args(["review", "survey", "--scope", SCOPE, "--run", "U1"])
            .assert()
    };
    survey().success();

    fs::write(
        repo.builtin.join("lenses/correctness.md"),
        CORRECTNESS.replace("off-by-one", "off-by-two"),
    )
    .unwrap();
    let out = survey().failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(
        stderr.contains("tree_sha") && stderr.contains("start a new run"),
        "{stderr}"
    );
}

#[test]
fn run_start_leaves_a_default_builtin_root_unrecorded() {
    let Some(repo) = repo() else { return };
    let claude = tempfile::tempdir().unwrap();
    let builtin = claude
        .path()
        .join("skills")
        .join(tomlctl::layout::LENS_SKILL_DIR);
    fs::create_dir_all(builtin.join("lenses")).unwrap();
    fs::write(builtin.join("vocabulary.toml"), VOCABULARY).unwrap();
    fs::write(builtin.join("lenses/correctness.md"), CORRECTNESS).unwrap();
    let with_claude_dir = || {
        let mut cmd = repo.tomlctl();
        cmd.env("CLAUDE_CONFIG_DIR", claude.path());
        cmd
    };
    with_claude_dir()
        .args([
            "review",
            "run",
            "start",
            "--scope",
            SCOPE,
            "--command",
            "review",
            "--family",
            "code",
            "--depth",
            "quick",
        ])
        .arg(format!("--base={}", repo.first))
        .assert()
        .success();
    let catalogue = &repo.run(0)["catalogue"];
    assert!(
        catalogue.get("builtin").is_none(),
        "no machine-specific path in the store: {catalogue}"
    );
    with_claude_dir()
        .args(["review", "survey", "--scope", SCOPE, "--run", "U1"])
        .assert()
        .success();
}

#[test]
fn run_start_halts_on_invalid_project_catalogue() {
    let Some(repo) = repo() else { return };
    fs::create_dir_all(repo.root.join(".claude/review-lenses")).unwrap();
    fs::write(
        repo.root.join(".claude/review-lenses/config.toml"),
        "disable = [\"no-such-lens\"]\n",
    )
    .unwrap();
    let stderr = repo.start_fails(&repo.first, &["--project", &repo.project()]);
    assert!(
        stderr.contains("config.toml") && stderr.contains("no-such-lens"),
        "names the offending file and id: {stderr}"
    );
    assert!(!repo.store().exists(), "no run is minted");
    assert!(!repo.runs_dir().exists(), "no run directory is made");
}

#[cfg(unix)]
#[test]
fn run_start_refuses_a_runs_root_linked_outside_the_repo() {
    let Some(repo) = repo() else { return };
    let outside = tempfile::tempdir().unwrap();
    std::os::unix::fs::symlink(outside.path(), repo.runs_root()).unwrap();
    let stderr = repo.start_fails(&repo.first, &[]);
    assert!(stderr.contains(".review-runs/"), "{stderr}");
    assert_eq!(fs::read_dir(outside.path()).unwrap().count(), 0);
    assert!(!repo.store().exists(), "no run is minted");
}

#[cfg(unix)]
#[test]
fn run_start_refuses_a_dangling_runs_root_link() {
    let Some(repo) = repo() else { return };
    let outside = tempfile::tempdir().unwrap();
    let absent = outside.path().join("absent");
    std::os::unix::fs::symlink(&absent, repo.runs_root()).unwrap();
    repo.start_fails(&repo.first, &[]);
    assert!(!absent.exists());
    assert!(!repo.store().exists(), "no run is minted");
}

#[cfg(unix)]
#[test]
fn run_start_refuses_a_store_key_directory_linked_outside_the_repo() {
    let Some(repo) = repo() else { return };
    let outside = tempfile::tempdir().unwrap();
    fs::create_dir_all(repo.runs_dir().parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(outside.path(), repo.runs_dir()).unwrap();
    repo.start_fails(&repo.first, &[]);
    assert_eq!(fs::read_dir(outside.path()).unwrap().count(), 0);
}

#[cfg(unix)]
#[test]
fn run_start_never_writes_through_a_dangling_ignore_link() {
    let Some(repo) = repo() else { return };
    let outside = tempfile::tempdir().unwrap();
    let absent = outside.path().join("absent");
    fs::create_dir_all(repo.runs_root()).unwrap();
    std::os::unix::fs::symlink(&absent, repo.runs_root().join(".gitignore")).unwrap();
    repo.start(&repo.first, &[]);
    assert!(!absent.exists());
}

#[test]
fn run_start_refuses_option_shaped_base() {
    let Some(repo) = repo() else { return };
    for base in ["--output=leak.txt", "-h", "--all"] {
        let stderr = repo.start_fails(base, &[]);
        assert!(
            stderr.contains("does not name a commit"),
            "{base}: {stderr}"
        );
    }
    assert!(
        !repo.root.join("leak.txt").exists(),
        "git never saw an option"
    );
    assert!(!repo.store().exists(), "no run is minted");
}

#[test]
fn run_start_records_head_and_measures_to_it() {
    let Some(repo) = repo() else { return };
    let second = git(&repo.root, &["rev-parse", "HEAD"]);
    fs::write(
        repo.root.join("src/a.rs"),
        "one\nTWO\nthree\nfour\nfive\nsix\n",
    )
    .unwrap();
    git(&repo.root, &["add", "src/a.rs"]);
    git(&repo.root, &["commit", "-q", "-m", "third"]);
    let scope = ["--set-json", r#"scope=["src/**"]"#];

    let bounded = repo.start(
        &repo.first,
        &[&scope[..], &["--head", "HEAD~1"][..]].concat(),
    );
    assert_eq!(bounded["head"], second.as_str(), "printed as the sha");
    assert_eq!(
        bounded["changed_lines"], 3,
        "the commit after head is not measured"
    );
    assert_eq!(repo.run(0)["head"].as_str(), Some(second.as_str()));

    let open = repo.start(&repo.first, &scope);
    assert!(open["head"].is_null(), "no --head prints null: {open}");
    assert_eq!(
        open["changed_lines"], 5,
        "without head the run measures to HEAD"
    );
    assert!(
        repo.run(1).get("head").is_none(),
        "no --head stores no head"
    );
}

#[test]
fn run_start_refuses_head_not_descended_from_base() {
    let Some(repo) = repo() else { return };
    let stderr = repo.start_fails("HEAD", &["--head", &repo.first]);
    assert!(stderr.contains("does not descend"), "{stderr}");
    assert!(!repo.store().exists(), "no run is minted");

    let stderr = repo.start_fails(&repo.first, &["--head=--all"]);
    assert!(
        stderr.contains("--head") && stderr.contains("does not name a commit"),
        "{stderr}"
    );
}

#[test]
fn run_ids_never_reuse_a_removed_id() {
    let Some(repo) = repo() else { return };
    repo.start(&repo.first, &[]);
    repo.start(&repo.first, &[]);
    let mut store = repo.read_store();
    store["runs"]
        .as_array_mut()
        .unwrap()
        .retain(|run| run["id"].as_str() != Some("U2"));
    fs::write(repo.store(), toml::to_string(&store).unwrap()).unwrap();
    refresh_sidecar(&repo.store());
    assert_eq!(repo.start(&repo.first, &[])["run"], "U3");

    fs::remove_file(repo.store()).unwrap();
    assert_eq!(
        repo.start(&repo.first, &[])["run"],
        "U4",
        "a run directory left on disk retires its id"
    );
}

/// Starts U1 and records a detector signal on it, as `review survey` would.
fn run_with_detector_signal(repo: &Repo) {
    repo.start(&repo.first, &[]);
    let mut store = repo.read_store();
    let run = store["runs"][0].as_table_mut().unwrap();
    let signal: toml::Value =
        toml::from_str("name = \"lang:rust\"\nsource = \"detector\"\nroots = [\"src\"]\n").unwrap();
    run.insert("signals".into(), toml::Value::Array(vec![signal]));
    fs::write(repo.store(), toml::to_string(&store).unwrap()).unwrap();
}

#[test]
fn run_update_refuses_detector_signal_edits() {
    let Some(repo) = repo() else { return };
    run_with_detector_signal(&repo);
    let before = fs::read(repo.store()).unwrap();
    for payload in [
        r#"signals=[{"name":"lang:rust","accepted":false}]"#,
        r#"signals=[{"name":"lang:rust","source":"detector","roots":["lib"]}]"#,
        r#"signals=[{"name":"lang:ts","source":"detector","roots":["web"]}]"#,
    ] {
        let out = repo.update("U1", payload).failure();
        let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
        assert!(stderr.contains("detector"), "{payload}: {stderr}");
    }
    assert_eq!(
        fs::read(repo.store()).unwrap(),
        before,
        "a refused update writes nothing"
    );
}

#[test]
fn run_update_upserts_signals_by_name() {
    let Some(repo) = repo() else { return };
    run_with_detector_signal(&repo);
    let candidate =
        r#"signals=[{"name":"trust-boundary","source":"judged","evidence":["src/a.rs"]}]"#;
    repo.update("U1", candidate).success();
    repo.update("U1", candidate).success();
    repo.update(
        "U1",
        r#"signals=[{"name":"trust-boundary","accepted":true}]"#,
    )
    .success();

    let signals = repo.run(0)["signals"].as_array().unwrap().clone();
    assert_eq!(
        signals.len(),
        2,
        "a retried candidate is one entry: {signals:?}"
    );
    assert_eq!(signals[0]["source"].as_str(), Some("detector"));
    let judged = &signals[1];
    assert_eq!(judged["name"].as_str(), Some("trust-boundary"));
    assert_eq!(judged["accepted"].as_bool(), Some(true));
    assert_eq!(
        judged["evidence"][0].as_str(),
        Some("src/a.rs"),
        "evidence kept"
    );

    repo.update(
        "U1",
        r#"signals=[{"name":"trust-boundary","evidence":["src/b.rs"]}]"#,
    )
    .failure();
    repo.update("U1", r#"models={"finder":"opus"}"#).failure();
}

#[test]
fn run_update_merges_baselines_and_waivers() {
    let Some(repo) = repo() else { return };
    repo.start(&repo.first, &[]);
    repo.update("U1", r#"baselines={"lint-baseline":"logs/lint.txt"}"#)
        .success();
    repo.update(
        "U1",
        r#"baselines={"profile-baseline":"none — no profiler"}"#,
    )
    .success();
    repo.update(
        "U1",
        r#"waivers=[{"concern":"security","reason":"no input handling"}]"#,
    )
    .success();
    repo.update(
        "U1",
        r#"waivers=[{"concern":"security","reason":"read-only change"},{"file":"docs/x.md","reason":"prose"}]"#,
    )
    .success();
    repo.update("U1", r#"waivers=[{"reason":"names nothing"}]"#)
        .failure();

    let run = repo.run(0);
    let baselines = run["baselines"].as_table().unwrap();
    assert_eq!(
        baselines.len(),
        2,
        "each update adds its check: {baselines:?}"
    );
    let waivers = run["waivers"].as_array().unwrap();
    assert_eq!(waivers.len(), 2, "{waivers:?}");
    assert_eq!(waivers[0]["reason"].as_str(), Some("read-only change"));
}

#[test]
fn run_list_orders_by_id_and_filters_open_and_finished() {
    let Some(repo) = repo() else { return };
    for _ in 0..10 {
        repo.start(&repo.first, &[]);
    }
    repo.update("U2", "agents=4").success();
    repo.tomlctl()
        .args([
            "review",
            "run",
            "finish",
            "U2",
            "--scope",
            SCOPE,
            "--incomplete",
            "fixture",
        ])
        .assert()
        .success();
    let list = |extra: &[&str]| -> JsonValue {
        let out = repo
            .tomlctl()
            .args(["review", "run", "list", "--scope", SCOPE])
            .args(extra)
            .assert()
            .success();
        serde_json::from_slice(&out.get_output().stdout).expect("run list prints JSON")
    };
    let ids = |report: &JsonValue| -> Vec<String> {
        report["runs"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| r["id"].as_str().unwrap().to_string())
            .collect()
    };

    let all = list(&[]);
    assert_eq!(all["ok"], true);
    let expected: Vec<String> = (1..=10).map(|n| format!("U{n}")).collect();
    assert_eq!(ids(&all), expected, "ordered by id number, not as text");
    let u2 = &all["runs"][1];
    assert_eq!(u2["command"], "review");
    assert_eq!(u2["family"], "code");
    assert_eq!(u2["depth"], "quick");
    assert_eq!(u2["base"].as_str(), Some(repo.first.as_str()));
    assert_eq!(u2["agents"], 4);
    assert_eq!(u2["incomplete"], "fixture");
    assert!(u2["finished"].is_string(), "{u2}");
    assert!(
        all["runs"][0]["finished"].is_null(),
        "an open run reads null"
    );

    let finished = list(&["--finished"]);
    assert_eq!(ids(&finished), ["U2"]);
    let open = list(&["--open"]);
    assert_eq!(ids(&open).len(), 9);
    assert!(!ids(&open).contains(&"U2".to_string()));

    repo.tomlctl()
        .args([
            "review",
            "run",
            "list",
            "--scope",
            SCOPE,
            "--open",
            "--finished",
        ])
        .assert()
        .failure();
}

#[test]
fn run_list_reports_waves_from_cells() {
    let Some(repo) = repo() else { return };
    repo.start(&repo.first, &[]);
    repo.start(&repo.first, &[]);
    let mut store = repo.read_store();
    let cell = |id: &str, run: &str, wave: i64| -> toml::Value {
        toml::from_str(&format!(
            "id = \"{id}\"\nrun = \"{run}\"\nwave = {wave}\nslice = [\"src/a.rs\"]\nstatus = \"assigned\"\n"
        ))
        .unwrap()
    };
    let table = store.as_table_mut().unwrap();
    table.insert(
        "cells".into(),
        toml::Value::Array(vec![
            cell("C1", "U1", 1),
            cell("C2", "U1", 3),
            cell("C3", "U2", 2),
        ]),
    );
    table["runs"][0]
        .as_table_mut()
        .unwrap()
        .insert("waves".into(), toml::Value::Integer(9));
    fs::write(repo.store(), toml::to_string(&store).unwrap()).unwrap();

    let out = repo
        .tomlctl()
        .args(["review", "run", "list", "--scope", SCOPE])
        .assert()
        .success();
    let report: JsonValue = serde_json::from_slice(&out.get_output().stdout).unwrap();
    let waves: Vec<&JsonValue> = report["runs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| &r["waves"])
        .collect();
    assert_eq!(
        waves,
        [&json!(3), &json!(2)],
        "the highest wave among each run's cells"
    );
    assert!(
        report["runs"][0]["head"].is_null(),
        "every row carries head"
    );
}

#[test]
fn run_list_refuses_a_missing_store() {
    let Some(repo) = repo() else { return };
    let out = repo
        .tomlctl()
        .args(["--error-format", "json"])
        .args(["review", "run", "list", "--scope", SCOPE])
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr);
    assert!(stderr.contains("not_found"), "{stderr}");
}

#[test]
fn schema_defect_requires_failure_scenario() {
    let (_dir, root) = sandbox();
    let schema = |extra: &[&str]| -> JsonValue {
        let out = cli(&root)
            .args(["review", "schema", "finding"])
            .args(extra)
            .assert()
            .success();
        serde_json::from_slice(&out.get_output().stdout).expect("schema prints JSON")
    };
    let required = |value: &JsonValue| -> Vec<String> {
        value
            .as_array()
            .unwrap()
            .iter()
            .map(|v| v.as_str().unwrap().to_string())
            .collect()
    };

    let defect = schema(&["--kind", "defect"]);
    assert!(required(&defect["required"]).contains(&"failure_scenario".to_string()));
    assert_eq!(defect["additionalProperties"], json!(false));
    let advisory = schema(&["--kind", "advisory"]);
    assert!(!required(&advisory["required"]).contains(&"failure_scenario".to_string()));
    assert!(advisory["properties"].get("failure_scenario").is_none());

    let any = schema(&[]);
    let branch = any["allOf"]
        .as_array()
        .unwrap()
        .iter()
        .find(|b| b["if"]["properties"]["kind"]["const"] == "defect")
        .expect("a defect branch");
    assert!(required(&branch["then"]["required"]).contains(&"failure_scenario".to_string()));

    cli(&root)
        .args(["review", "schema", "cell-return", "--kind", "defect"])
        .assert()
        .failure();
}

const FLOW: &str = "digested";

const FLOW_TASKS: &str = r#"schema_version = 8
last_updated = 2026-11-05

[[milestones]]
id = "A"
rationale = "the guard"

[[items]]
id = 1
ref = "add-guard"
title = "Add guard"
effort = "S"
status = "pending"
milestone = "A"
files = ["src/a.rs"]
action = "guard the retry"
"#;

impl Repo {
    /// A flow `plan open` created, with one task row.
    fn open_flow(&self) {
        self.tomlctl()
            .args(["plan", "open", "--slug", FLOW])
            .assert()
            .success();
        fs::write(common::flow_tasks_path(&self.root, FLOW), FLOW_TASKS).unwrap();
    }

    fn start_on_flow(&self, family: &str, set: &[&str]) -> assert_cmd::assert::Assert {
        let base = format!("--base={}", self.first);
        let mut cmd = self.tomlctl();
        cmd.args([
            "review",
            "run",
            "start",
            "--slug",
            FLOW,
            "--command",
            "review-plan",
            "--family",
            family,
            "--depth",
            "quick",
            base.as_str(),
            "--builtin",
        ])
        .arg(&self.builtin);
        for pair in set {
            cmd.args(["--set", *pair]);
        }
        cmd.assert()
    }

    fn flow_run(&self, index: usize) -> toml::Value {
        let path = common::flow_review_store_path(&self.root, FLOW);
        let store: toml::Value = toml::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        store["runs"][index].clone()
    }

    fn digest_keys(&self, index: usize) -> Vec<String> {
        let run = self.flow_run(index);
        let digest = run["plan_digest"].as_table().expect("a digest");
        digest.keys().cloned().collect()
    }

    /// The targets `review recheck-targets --milestone` prints for the flow.
    fn milestone_targets(&self, id: &str) -> Vec<String> {
        let out = self
            .tomlctl()
            .args(["review", "recheck-targets", "--slug", FLOW])
            .args(["--milestone", id])
            .assert()
            .success();
        serde_json::from_value(printed(&out)["targets"].clone()).expect("a list of targets")
    }
}

#[test]
fn a_plan_family_start_on_a_flow_records_its_plan_digest() {
    let Some(repo) = repo() else { return };
    repo.open_flow();
    repo.start_on_flow("plan", &[]).success();
    let run = repo.flow_run(0);
    let digest = run["plan_digest"]
        .as_table()
        .unwrap_or_else(|| panic!("no plan_digest on {run}"));
    for key in [
        "task:add-guard.action",
        "task:add-guard.files",
        "task:add-guard.spec.accept",
        "milestone:A.goal",
    ] {
        let sha = digest
            .get(key)
            .and_then(toml::Value::as_str)
            .unwrap_or_else(|| panic!("{key} missing from {digest:?}"));
        assert_eq!(sha.len(), 64, "{key} holds a SHA-256: {sha}");
    }
    assert!(
        !digest.keys().any(|key| key.contains('[')),
        "no entry-level key: {digest:?}"
    );
}

#[test]
fn a_code_run_or_a_scope_store_records_no_plan_digest() {
    let Some(repo) = repo() else { return };
    repo.open_flow();
    repo.start_on_flow("code", &[]).success();
    assert!(repo.flow_run(0).get("plan_digest").is_none());

    let mut args = repo.start_args(&repo.first);
    let family = args.iter().position(|a| a == "code").expect("the family");
    args[family] = "plan".to_string();
    repo.tomlctl().args(args).assert().success();
    assert!(repo.run(0).get("plan_digest").is_none());
}

#[test]
fn recheck_scope_needs_rechecks_and_a_known_value() {
    let Some(repo) = repo() else { return };
    repo.open_flow();
    let out = repo
        .start_on_flow("plan", &["recheck_scope=delta"])
        .failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(stderr.contains("recheck_scope"), "{stderr}");

    let out = repo
        .start_on_flow("plan", &["rechecks=U1", "recheck_scope=all"])
        .failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(stderr.contains("recheck_scope"), "{stderr}");

    let out = repo.start_on_flow("plan", &["plan_digest={}"]).failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(stderr.contains("set by tomlctl"), "{stderr}");
}

#[test]
fn recheck_milestone_digests_the_targets_printed_for_it() {
    let Some(repo) = repo() else { return };
    repo.open_flow();
    let later = format!(
        "{FLOW_TASKS}\n[[items]]\nid = 2\nref = \"later\"\ntitle = \"Later\"\neffort = \"S\"\n\
         status = \"pending\"\nmilestone = \"B\"\naction = \"tune it\"\n\n\
         [[milestones]]\nid = \"B\"\nrationale = \"the tuning\"\n"
    );
    fs::write(common::flow_tasks_path(&repo.root, FLOW), later).unwrap();
    let targets = repo.milestone_targets("B");

    repo.start_on_flow("plan", &["recheck_milestone=B"])
        .success();
    let digest = repo.digest_keys(0);
    assert_eq!(digest, targets);
    assert!(digest.iter().any(|key| key == "task:later.action"));
    assert!(!digest.iter().any(|key| key.contains("add-guard")));

    let out = repo
        .tomlctl()
        .args(["review", "run", "list", "--slug", FLOW])
        .assert()
        .success();
    let row = &printed(&out)["runs"][0];
    assert_eq!(row["recheck_milestone"], "B");
    assert!(row["rechecks"].is_null(), "{row}");
}

#[test]
fn recheck_milestone_is_refused_where_it_names_no_milestone_of_a_plan() {
    let Some(repo) = repo() else { return };
    repo.open_flow();
    let refused = |family: &str, set: &[&str]| {
        let out = repo.start_on_flow(family, set).failure();
        String::from_utf8_lossy(&out.get_output().stderr).to_string()
    };
    let stderr = refused("code", &["recheck_milestone=A"]);
    assert!(stderr.contains("--family plan"), "{stderr}");
    let stderr = refused("plan", &["recheck_milestone=A", "rechecks=U1"]);
    assert!(stderr.contains("beside `rechecks`"), "{stderr}");
    let stderr = refused("plan", &["recheck_milestone=A", "recheck_scope=delta"]);
    assert!(stderr.contains("beside `recheck_scope`"), "{stderr}");
    for unknown in ["recheck_milestone=Z", "recheck_milestone="] {
        let stderr = refused("plan", &[unknown]);
        assert!(stderr.contains("no milestone `"), "{unknown}: {stderr}");
    }
    assert!(
        !common::flow_review_store_path(&repo.root, FLOW).exists(),
        "a refused start left a store"
    );

    let mut args = repo.start_args(&repo.first);
    let family = args.iter().position(|a| a == "code").expect("the family");
    args[family] = "plan".to_string();
    let out = repo
        .tomlctl()
        .args(args)
        .args(["--set", "recheck_milestone=A"])
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(stderr.contains("--slug"), "{stderr}");
}

#[test]
fn rechecks_is_refused_for_a_run_on_one_milestone() {
    let Some(repo) = repo() else { return };
    repo.open_flow();
    repo.start_on_flow("plan", &["recheck_milestone=A"])
        .success();
    let path = common::flow_review_store_path(&repo.root, FLOW);
    let before = fs::read(&path).unwrap();

    let out = repo.start_on_flow("plan", &["rechecks=U1"]).failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(stderr.contains("one milestone alone"), "{stderr}");
    assert!(stderr.contains("`recheck_milestone`"), "{stderr}");
    assert_eq!(fs::read(&path).unwrap(), before, "a refused start wrote");

    repo.start_on_flow("plan", &[]).success();
    repo.start_on_flow("plan", &["rechecks=U2"]).success();
    assert_eq!(repo.flow_run(2)["rechecks"].as_str(), Some("U2"));
}

#[test]
fn removing_a_last_surface_is_in_the_delta_until_a_run_covering_it_finishes() {
    let Some(repo) = repo() else { return };
    repo.open_flow();
    let plan = |args: &[&str], stdin: &str| {
        let out = repo
            .tomlctl()
            .arg("plan")
            .args(args)
            .args(["--slug", FLOW])
            .write_stdin(stdin.to_string())
            .assert()
            .success();
        printed(&out)
    };
    let delta = || plan(&["stage"], "")["review_delta"].clone();
    let add = || {
        let row = json!({
            "milestone": "A", "id": "library", "job": "find a book",
            "states": [{"name": "library-01", "shows": "the shelf"}],
        });
        plan(&["surface", "set", "--ndjson", "-"], &row.to_string());
    };
    let remove = || {
        plan(&["surface", "remove", "library", "--milestone", "A"], "");
    };
    let review = |set: &[&str]| {
        let started = printed(&repo.start_on_flow("plan", set).success());
        let run = started["run"].as_str().expect("a run id");
        repo.tomlctl()
            .args(["review", "run", "finish", run, "--slug", FLOW])
            .args(["--incomplete", "a fixture run with no cells"])
            .assert()
            .success();
    };

    add();
    review(&[]);
    let clearing: [&[&str]; 3] = [
        &["rechecks=U1", "recheck_scope=delta"],
        &[],
        &["recheck_milestone=A"],
    ];
    for set in clearing {
        remove();
        assert_eq!(delta(), json!(["milestone:A.surfaces"]), "{set:?}");
        review(set);
        assert_eq!(delta(), json!([]), "{set:?}");
        add();
        assert_eq!(delta(), json!(["milestone:A.surfaces"]), "{set:?}");
        review(&[]);
    }

    remove();
    let targets = repo.milestone_targets("A");
    assert!(
        targets.iter().any(|key| key == "milestone:A.surfaces"),
        "{targets:?}"
    );
    review(&["recheck_milestone=A"]);
    assert_eq!(repo.digest_keys(1 + 2 * clearing.len()), targets);
}

/// A cell's run id, slice, status and whether it is sealed.
type SeedCell<'a> = (&'a str, &'a [&'a str], &'a str, bool);

impl Repo {
    /// Gives the opened flow one row per stamp, the first on its own row.
    fn stamp_flow(&self, stamps: &[&str]) {
        let mut tasks = format!("{FLOW_TASKS}commit = \"{}\"\n", stamps[0]);
        for (i, stamp) in stamps.iter().enumerate().skip(1) {
            let id = i + 1;
            tasks.push_str(&format!(
                "\n[[items]]\nid = {id}\nref = \"more-{id}\"\ntitle = \"More\"\neffort = \"S\"\nstatus = \"done\"\nmilestone = \"A\"\nfiles = [\"src/m{id}.rs\"]\naction = \"more\"\ncommit = \"{stamp}\"\n"
            ));
        }
        fs::write(common::flow_tasks_path(&self.root, FLOW), tasks).unwrap();
    }

    /// Commits `body` as `file` and returns the commit's sha.
    fn commit(&self, file: &str, body: &str) -> String {
        fs::write(self.root.join(file), body).unwrap();
        git(&self.root, &["add", file]);
        git(&self.root, &["commit", "-q", "-m", file]);
        git(&self.root, &["rev-parse", "HEAD"])
    }

    fn start_unreviewed(&self, family: &str) -> assert_cmd::assert::Assert {
        self.tomlctl()
            .args(self.flow_bounds_args(family))
            .arg("--unreviewed")
            .assert()
    }

    /// Starts a flow run on the given range and finishes it clean.
    fn finish_ranged(&self, range: &[&str]) {
        let mut args = self.flow_bounds_args("code");
        args.retain(|a| a != "--flow-bounds");
        let out = self.tomlctl().args(args).args(range).assert().success();
        self.finish_on_flow(&printed(&out));
    }

    /// Waives all the run would have to read, so it finishes clean.
    fn finish_on_flow(&self, started: &JsonValue) {
        let run = started["run"].as_str().expect("a run id");
        let waivers = json!([
            { "concern": "correctness", "reason": "bounds only" },
            { "file": "**", "reason": "bounds only" },
        ]);
        self.tomlctl()
            .args(["review", "run", "update", run, "--slug", FLOW])
            .args(["--set-json", &format!("waivers={waivers}")])
            .assert()
            .success();
        self.tomlctl()
            .args(["review", "run", "finish", run, "--slug", FLOW])
            .assert()
            .success();
    }

    /// Replaces the flow store's cells with `cells`.
    fn seed_cells(&self, cells: &[SeedCell]) {
        let path = common::flow_review_store_path(&self.root, FLOW);
        let mut store: toml::Table = toml::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        let rows: Vec<JsonValue> = (1..)
            .zip(cells)
            .map(|(n, (run, slice, status, sealed))| {
                json!({
                    "id": format!("C{n}"), "run": run, "wave": 1, "slice": slice,
                    "concerns": ["correctness"], "agent": "review-finder",
                    "status": status, "sealed": sealed,
                })
            })
            .collect();
        store.insert("cells".into(), toml::Value::try_from(rows).unwrap());
        fs::write(&path, toml::to_string(&store).unwrap()).unwrap();
        refresh_sidecar(&path);
    }

    fn flow_bounds_args(&self, family: &str) -> Vec<String> {
        [
            "review",
            "run",
            "start",
            "--slug",
            FLOW,
            "--command",
            "review",
            "--family",
            family,
            "--depth",
            "quick",
            "--flow-bounds",
            "--builtin",
        ]
        .iter()
        .map(|s| s.to_string())
        .chain(std::iter::once(self.builtin.display().to_string()))
        .collect()
    }
}

fn printed(out: &assert_cmd::assert::Assert) -> JsonValue {
    serde_json::from_slice(&out.get_output().stdout).expect("start prints JSON")
}

#[test]
fn flow_bounds_stores_the_stamped_range_and_prints_stamps_and_follow_ups() {
    let Some(repo) = repo() else { return };
    repo.open_flow();
    let second = git(&repo.root, &["rev-parse", "HEAD"]);
    fs::write(repo.root.join("src/b.rs"), "b\n").unwrap();
    git(&repo.root, &["add", "src/b.rs"]);
    git(&repo.root, &["commit", "-q", "-m", "third"]);
    let third = git(&repo.root, &["rev-parse", "HEAD"]);
    repo.stamp_flow(&[&second, &third]);

    let out = repo
        .tomlctl()
        .args(repo.flow_bounds_args("code"))
        .assert()
        .success();
    let printed: JsonValue = serde_json::from_slice(&out.get_output().stdout).unwrap();
    assert_eq!(
        printed["base"],
        repo.first.as_str(),
        "the oldest stamp's parent"
    );
    assert_eq!(printed["head"], third.as_str());
    assert_eq!(printed["stamps"], json!([second, third]));
    assert_eq!(printed["follow_ups"], json!([]));
    let mut scope: Vec<String> = printed["scope"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap().to_string())
        .collect();
    scope.sort();
    assert_eq!(scope, ["docs/x.md", "src/a.rs", "src/b.rs"]);

    let run = repo.flow_run(0);
    assert_eq!(run["base"].as_str(), Some(repo.first.as_str()));
    assert_eq!(run["head"].as_str(), Some(third.as_str()));
    assert_eq!(
        run["stamps"],
        toml::Value::from(vec![second.clone(), third.clone()])
    );
    let mut stored: Vec<&str> = run["scope"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    stored.sort();
    assert_eq!(stored, ["docs/x.md", "src/a.rs", "src/b.rs"]);

    fs::write(repo.root.join("src/b.rs"), "b\nc\n").unwrap();
    git(&repo.root, &["add", "src/b.rs"]);
    git(&repo.root, &["commit", "-q", "-m", "follow up"]);
    let fourth = git(&repo.root, &["rev-parse", "HEAD"]);
    let out = repo
        .tomlctl()
        .args(repo.flow_bounds_args("code"))
        .assert()
        .success();
    let printed: JsonValue = serde_json::from_slice(&out.get_output().stdout).unwrap();
    assert_eq!(
        printed["follow_ups"],
        json!([{"sha": fourth, "subject": "follow up"}])
    );
    assert!(
        printed["head"].is_null(),
        "a follow-up leaves the head open"
    );
}

#[test]
fn flow_bounds_scope_holds_the_files_a_merge_stamp_brought_in() {
    let Some(repo) = repo() else { return };
    repo.open_flow();
    let ordinary = repo.commit("src/b.rs", "b\n");
    git(&repo.root, &["checkout", "-q", "-b", "side"]);
    repo.commit("src/side.rs", "x\n");
    git(&repo.root, &["checkout", "-q", "-"]);
    git(&repo.root, &["merge", "-q", "--no-ff", "-m", "m", "side"]);
    let merge = git(&repo.root, &["rev-parse", "HEAD"]);
    repo.stamp_flow(&[&ordinary, &merge]);

    let out = repo
        .tomlctl()
        .args(repo.flow_bounds_args("code"))
        .assert()
        .success();
    let printed = printed(&out);
    let mut scope: Vec<&str> = printed["scope"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    scope.sort();
    assert_eq!(scope, ["src/b.rs", "src/side.rs"]);
}

#[test]
fn flow_bounds_reads_no_signature_text_as_a_file() {
    let Some(repo) = repo() else { return };
    let Some(_keys) = sign_commits(&repo.root, "t@example.com") else {
        return;
    };
    git(&repo.root, &["config", "log.showSignature", "true"]);
    let signed = |file: &str| {
        fs::write(repo.root.join(file), "x\n").unwrap();
        git(&repo.root, &["add", file]);
        git(&repo.root, &["commit", "-q", "-S", "-m", file]);
        git(&repo.root, &["rev-parse", "HEAD"])
    };
    repo.open_flow();
    let one = signed("src/b.rs");
    let two = signed("src/c.rs");
    signed("docs/y.md");
    signed("docs/z.md");
    let shown = git(&repo.root, &["log", "-1", "--format=%H"]);
    assert!(shown.contains("Good \"git\" signature"), "{shown}");
    repo.stamp_flow(&[&one, &two]);

    let out = repo
        .tomlctl()
        .args(repo.flow_bounds_args("code"))
        .assert()
        .success();
    let printed = printed(&out);
    let mut scope: Vec<&str> = printed["scope"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_str().unwrap())
        .collect();
    scope.sort();
    assert_eq!(scope, ["src/b.rs", "src/c.rs"]);
    assert_eq!(printed["head"], two.as_str());
    assert_eq!(printed["follow_ups"], json!([]));
}

#[test]
fn flow_bounds_refuses_a_plan_run_a_supplied_scope_and_a_scope_store() {
    let Some(repo) = repo() else { return };
    repo.open_flow();
    let head = git(&repo.root, &["rev-parse", "HEAD"]);
    repo.stamp_flow(&[&head, &head]);

    let out = repo
        .tomlctl()
        .args(repo.flow_bounds_args("plan"))
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(stderr.contains("plan-family"), "{stderr}");

    let out = repo
        .tomlctl()
        .args(repo.flow_bounds_args("code"))
        .args(["--set-json", r#"scope=["src/**"]"#])
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(stderr.contains("scope"), "{stderr}");

    let out = repo
        .tomlctl()
        .args([
            "review",
            "run",
            "start",
            "--scope",
            SCOPE,
            "--command",
            "review",
            "--family",
            "code",
            "--depth",
            "quick",
            "--flow-bounds",
            "--builtin",
        ])
        .arg(&repo.builtin)
        .assert()
        .failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(stderr.contains("--flow-bounds"), "{stderr}");
}

#[test]
fn unreviewed_bounds_skip_covered_stamps() {
    let Some(repo) = repo() else { return };
    repo.open_flow();
    let second = git(&repo.root, &["rev-parse", "HEAD"]);
    repo.stamp_flow(&[&second]);

    let one = printed(&repo.start_unreviewed("code").success());
    assert_eq!(one["stamps"], json!([second]), "no finished run yet");
    assert_eq!(one["uncounted_runs"], json!([]));

    let third = repo.commit("src/b.rs", "b\n");
    repo.stamp_flow(&[&second, &third]);
    let open = printed(&repo.start_unreviewed("code").success());
    assert_eq!(
        open["stamps"],
        json!([second, third]),
        "an open run covers nothing"
    );

    repo.finish_on_flow(&one);
    let later = printed(&repo.start_unreviewed("code").success());
    assert_eq!(later["stamps"], json!([third]));
    assert_eq!(later["base"], second.as_str());
    assert_eq!(later["head"], third.as_str());
    assert_eq!(later["scope"], json!(["src/b.rs"]));
    assert_eq!(
        repo.flow_run(2)["stamps"],
        toml::Value::from(vec![third.clone()])
    );

    let out = repo
        .tomlctl()
        .args(repo.flow_bounds_args("code"))
        .assert()
        .success();
    let whole = printed(&out);
    assert_eq!(
        whole["stamps"],
        json!([second, third]),
        "--flow-bounds alone measures every stamp"
    );
    assert!(whole.get("uncounted_runs").is_none());
}

#[test]
fn older_runs_count_by_head() {
    let Some(repo) = repo() else { return };
    repo.open_flow();
    let second = git(&repo.root, &["rev-parse", "HEAD"]);
    let third = repo.commit("src/b.rs", "b\n");
    // Touches the second commit's file, so it would read as a follow-up to it.
    let fourth = repo.commit("src/a.rs", "four\n");
    repo.stamp_flow(&[&second, &third, &fourth]);

    repo.finish_ranged(&["--base", &repo.first]);
    let none = printed(&repo.start_unreviewed("code").success());
    assert_eq!(none["uncounted_runs"], json!(["U1"]), "U1 holds no head");
    assert_eq!(none["stamps"], json!([second, third, fourth]));

    repo.finish_ranged(&["--base", &second, "--head", &third]);
    let around = printed(&repo.start_unreviewed("code").success());
    assert_eq!(
        around["stamps"],
        json!([second, fourth]),
        "the stamp at the run's base and the one past its head stay unreviewed"
    );
    assert_eq!(around["uncounted_runs"], json!(["U1"]));

    repo.finish_ranged(&["--base", &third, "--head", &fourth]);
    let oldest = printed(&repo.start_unreviewed("code").success());
    assert_eq!(oldest["stamps"], json!([second]));
    assert_eq!(
        oldest["follow_ups"],
        json!([]),
        "a covered stamp is no follow-up"
    );
    assert_eq!(oldest["head"], second.as_str());
}

#[test]
fn nothing_unreviewed_is_refused() {
    let Some(repo) = repo() else { return };
    repo.open_flow();
    let second = git(&repo.root, &["rev-parse", "HEAD"]);
    repo.stamp_flow(&[&second]);
    let one = printed(&repo.start_unreviewed("code").success());
    repo.finish_on_flow(&one);

    let out = repo.start_unreviewed("code").failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(stderr.contains("nothing is left to review"), "{stderr}");
    let store = fs::read_to_string(common::flow_review_store_path(&repo.root, FLOW)).unwrap();
    assert_eq!(store.matches("[[runs]]").count(), 1, "no run was minted");
}

#[test]
fn unreviewed_beside_a_given_range_is_refused() {
    let Some(repo) = repo() else { return };
    for extra in [
        &["--unreviewed"][..],
        &["--unreviewed", "--head", "HEAD"][..],
    ] {
        let stderr = repo.start_fails("HEAD", extra);
        assert!(stderr.contains("cannot be used with"), "{stderr}");
        assert!(stderr.contains("--unreviewed"), "{stderr}");
    }
    assert!(!repo.store().exists(), "no run was minted");
}

#[test]
fn a_scoped_run_covers_only_commits_within_its_scope() {
    let Some(repo) = repo() else { return };
    repo.open_flow();
    // Touches `src/a.rs` and `docs/x.md`.
    let second = git(&repo.root, &["rev-parse", "HEAD"]);
    fs::write(repo.root.join("src/b.rs"), "b\n").unwrap();
    let record = format!("docs/flows/{FLOW}/notes/run/x.md");
    fs::create_dir_all(repo.root.join(&record).parent().unwrap()).unwrap();
    fs::write(repo.root.join(&record), "note\n").unwrap();
    git(&repo.root, &["add", "src/b.rs", &record]);
    git(&repo.root, &["commit", "-q", "-m", "third"]);
    let third = git(&repo.root, &["rev-parse", "HEAD"]);
    repo.stamp_flow(&[&second, &third]);

    let finish_scoped = |scope: &str| {
        let range = ["--base", &repo.first, "--head", &third];
        repo.finish_ranged(&[&range[..], &["--set-json", scope]].concat());
    };
    finish_scoped(r#"scope=["src"]"#);
    let left = printed(&repo.start_unreviewed("code").success());
    assert_eq!(
        left["stamps"],
        json!([second]),
        "docs/x.md was never read, and a flow record needs no reading"
    );
    assert_eq!(left["uncounted_runs"], json!([]));

    finish_scoped(r#"scope=["src/*.rs","docs/x.md"]"#);
    let out = repo.start_unreviewed("code").failure();
    let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
    assert!(stderr.contains("nothing is left to review"), "{stderr}");
}

#[test]
fn a_scoped_run_leaves_a_merge_beyond_its_scope_whatever_the_diff_config() {
    let Some(repo) = repo() else { return };
    repo.open_flow();
    git(&repo.root, &["checkout", "-q", "-b", "side"]);
    repo.commit("src/outside.rs", "x\n");
    git(&repo.root, &["checkout", "-q", "-"]);
    git(&repo.root, &["merge", "-q", "--no-ff", "-m", "m", "side"]);
    let merge = git(&repo.root, &["rev-parse", "HEAD"]);
    repo.stamp_flow(&[&merge]);
    repo.finish_ranged(&[
        "--base",
        &repo.first,
        "--head",
        &merge,
        "--set-json",
        r#"scope=["src/a.rs"]"#,
    ]);
    for format in ["remerge", "cc", "combined", "off", "separate"] {
        git(&repo.root, &["config", "log.diffMerges", format]);
        let left = printed(&repo.start_unreviewed("code").success());
        assert_eq!(left["stamps"], json!([merge]), "{format}");
    }
}

#[test]
fn an_incomplete_run_covers_only_when_its_cells_read_it_all() {
    let Some(repo) = repo() else { return };
    repo.open_flow();
    let second = git(&repo.root, &["rev-parse", "HEAD"]);
    repo.stamp_flow(&[&second]);
    let one = printed(&repo.start_unreviewed("code").success());
    let run = one["run"].as_str().unwrap();
    repo.tomlctl()
        .args(["review", "run", "finish", run, "--slug", FLOW])
        .args(["--incomplete", "stopped early"])
        .assert()
        .success();

    let all: &[&str] = &["src", "docs/x.md"];
    let unread: [(&str, &[SeedCell]); 5] = [
        ("no cell", &[]),
        ("another run's cell", &[("U9", all, "covered", true)]),
        ("an unsealed cell", &[(run, all, "covered", false)]),
        (
            "an uncovered cell",
            &[
                (run, all, "covered", true),
                (run, &["src"], "uncovered", true),
            ],
        ),
        ("an unsliced file", &[(run, &["src"], "covered", true)]),
    ];
    for (what, cells) in unread {
        repo.seed_cells(cells);
        let next = printed(&repo.start_unreviewed("code").success());
        assert_eq!(next["stamps"], json!([second]), "{what}");
        assert_eq!(next["uncounted_runs"], json!([run]), "{what}");
    }

    let nothing_left = || {
        let out = repo.start_unreviewed("code").failure();
        let stderr = String::from_utf8_lossy(&out.get_output().stderr).to_string();
        assert!(stderr.contains("nothing is left to review"), "{stderr}");
    };
    repo.seed_cells(&[
        (run, &["src"], "thin", true),
        (run, &["docs/x.md"], "covered", true),
    ]);
    nothing_left();

    repo.seed_cells(&[(run, &["src"], "covered", true)]);
    repo.tomlctl()
        .args(["review", "run", "update", run, "--slug", FLOW])
        .arg("--set-json")
        .arg(r#"waivers=[{"file":"docs/x.md","reason":"prose"}]"#)
        .assert()
        .success();
    nothing_left();
}

#[test]
fn an_abbreviated_stamp_is_covered() {
    let Some(repo) = repo() else { return };
    repo.open_flow();
    let second = git(&repo.root, &["rev-parse", "HEAD"]);
    repo.stamp_flow(&[&second[..8]]);
    let one = printed(&repo.start_unreviewed("code").success());
    assert_eq!(one["stamps"], json!([second]));
    repo.finish_on_flow(&one);

    let third = repo.commit("src/b.rs", "b\n");
    repo.stamp_flow(&[&second[..8], &third]);
    let next = printed(&repo.start_unreviewed("code").success());
    assert_eq!(next["stamps"], json!([third]));
    assert_eq!(next["base"], second.as_str());
}

#[test]
fn another_family_covers_nothing() {
    let Some(repo) = repo() else { return };
    repo.open_flow();
    let second = git(&repo.root, &["rev-parse", "HEAD"]);
    repo.stamp_flow(&[&second]);
    let perf = printed(&repo.start_unreviewed("perf").success());
    repo.finish_on_flow(&perf);

    let code = printed(&repo.start_unreviewed("code").success());
    assert_eq!(code["stamps"], json!([second]));
    repo.start_unreviewed("perf").failure();
}
