//! `cargo xtask migrate` end to end: each test lays fixture repositories from
//! `tests/fixtures/` into a temporary folder, commits them in a fresh git
//! repository, runs the built binary over the folder and reads the report and
//! the tree it leaves.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use toml::{Table, Value};
use tomlctl::layout;

fn fixture(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("fixtures")
        .join(name)
}

/// Copies `from` into `to`, folding CRLF to LF so the committed sidecars match
/// the stores whatever line endings the checkout wrote.
fn lay(from: &Path, to: &Path) {
    fs::create_dir_all(to).unwrap();
    for entry in fs::read_dir(from).unwrap() {
        let entry = entry.unwrap();
        let target = to.join(entry.file_name());
        if entry.file_type().unwrap().is_dir() {
            lay(&entry.path(), &target);
        } else {
            let bytes = fs::read(entry.path()).unwrap();
            let text = String::from_utf8(bytes).unwrap().replace("\r\n", "\n");
            fs::write(target, text).unwrap();
        }
    }
}

fn put(root: &Path, rel: &str, text: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}

fn git(root: &Path, args: &[&str]) {
    let status = Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@t",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.autocrlf=false",
        ])
        .args(args)
        .status()
        .unwrap();
    assert!(status.success(), "git {args:?}");
}

/// Lays fixture `name` at `folder/repo`, writes `extra` over it and commits
/// the lot, ignored files included, in a fresh repository.
fn repo(folder: &Path, repo: &str, name: &str, extra: &[(&str, &str)]) -> PathBuf {
    let root = folder.join(repo);
    lay(&fixture(name), &root);
    for (rel, text) in extra {
        put(&root, rel, text);
    }
    git(&root, &["init", "-q"]);
    git(&root, &["add", "-A", "--force"]);
    git(&root, &["commit", "-q", "-m", "seed"]);
    root
}

fn migrate(folder: &Path, flags: &[&str], env: &[(&str, &Path)]) -> (Output, String) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_xtask"));
    command.arg("migrate").arg(folder).args(flags);
    for (key, value) in env {
        command.env(key, value);
    }
    let output = command.output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout).into_owned();
    (output, stdout)
}

fn migrate_ok(folder: &Path, flags: &[&str]) -> String {
    let (output, stdout) = migrate(folder, flags, &[]);
    assert!(
        output.status.success(),
        "{stdout}\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    stdout
}

/// Every file under `root` but its git directory, `/`-separated, with its bytes.
fn snapshot(root: &Path) -> BTreeMap<String, Vec<u8>> {
    let mut out = BTreeMap::new();
    files(root, root, &mut out, &[".git"]);
    out
}

fn files(root: &Path, dir: &Path, out: &mut BTreeMap<String, Vec<u8>>, skip: &[&str]) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.map(Result::unwrap) {
        let path = entry.path();
        if skip.iter().any(|s| entry.file_name() == *s) {
            continue;
        }
        if path.is_dir() {
            files(root, &path, out, skip);
        } else {
            let rel = path.strip_prefix(root).unwrap().to_string_lossy();
            out.insert(rel.replace('\\', "/"), fs::read(&path).unwrap());
        }
    }
}

fn backups(root: &Path) -> Vec<PathBuf> {
    let Ok(entries) = fs::read_dir(root.join(".git").join("migrate-backup")) else {
        return Vec::new();
    };
    entries.map(|e| e.unwrap().path()).collect()
}

fn read(root: &Path, rel: &str) -> String {
    fs::read_to_string(root.join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn table(root: &Path, rel: &str) -> Table {
    toml::from_str(&read(root, rel)).unwrap()
}

fn rows<'a>(doc: &'a Table, key: &str) -> Vec<&'a Table> {
    doc.get(key)
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_table)
        .collect()
}

fn str_of<'a>(row: &'a Table, key: &str) -> Option<&'a str> {
    row.get(key).and_then(Value::as_str)
}

/// The `ready` fixture with the one plan document git would ignore in this
/// repository, written here instead of committed under `tests/fixtures/`.
fn ready(folder: &Path) -> PathBuf {
    repo(
        folder,
        "ready",
        "ready",
        &[("docs/plans/old.premerge.md", "# The old plan, premerge\n")],
    )
}

#[test]
fn a_report_writes_nothing_and_tomlctl_refuses_the_repo_until_it_is_migrated() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ready(tmp.path());
    let refusal = layout::require_migrated(&root).unwrap_err().to_string();
    assert!(refusal.contains("cargo xtask migrate"), "{refusal}");

    let before = snapshot(&root);
    let report = migrate_ok(tmp.path(), &[]);
    assert!(report.contains("report only, nothing written"), "{report}");
    assert!(
        report.contains(&format!("== {}: ready", root.display())),
        "{report}"
    );
    assert!(report.contains("flows: 1 v2 (new), 1 v1"), "{report}");
    for line in [
        ".claude/flows/old/ (v1 flow)",
        "docs/plans/old.md (plan document of a v1 flow)",
        ".claude/reviews/ (v1 ledger)",
        ".claude/flows/new/execution-record.toml (v1 execution record)",
        ".claude/active-flow.toml entry `old` (names no v2 flow)",
        ".claude/settings.json `plansDirectory` (v1 plan directory)",
        ".claude/inputs.toml record I1 (targets the v1 `review` ledger)",
        "docs/plans/Notes.md",
        ".claude/review-v2/ -> .claude/review/",
        ".implement-v2-runs/ -> .implement-runs/ (merged into it)",
        "2 [[checkpoints]] merged into [[milestones]]",
        "row 1 drops `deps_note` = \"after the schema lands\"",
        "1 ready, 0 blocked, 0 already migrated",
    ] {
        assert!(report.contains(line), "missing `{line}`:\n{report}");
    }
    assert_eq!(snapshot(&root), before);
    assert!(backups(&root).is_empty());
    assert!(layout::require_migrated(&root).is_err());
}

#[test]
fn apply_discards_v1_keeps_unnamed_plan_documents_and_renames_v2() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ready(tmp.path());
    let report = migrate_ok(tmp.path(), &["--apply"]);
    assert!(
        report.contains(&format!("== {}: migrated", root.display())),
        "{report}"
    );
    layout::require_migrated(&root).unwrap();
    assert_eq!(
        read(&root, layout::LAYOUT_STAMP),
        layout::LAYOUT_STAMP_CONTENT
    );

    for gone in [
        ".claude/flows/old",
        "docs/plans/old.md",
        "docs/plans/old.premerge.md",
        "docs/plans/old.revised.md",
        ".claude/reviews",
        ".claude/review-ledger.toml",
        ".claude/flows/new/execution-record.toml",
        ".claude/flows/new/PROGRESS-LOG.md",
        ".claude/flows/new/review-v2.toml",
        ".claude/flows/new/review-v2.toml.sha256",
        ".claude/review-v2",
        ".review-v2-runs",
        ".implement-v2-runs",
    ] {
        assert!(!root.join(gone).exists(), "{gone} is still there");
    }
    for kept in ["docs/plans/Notes.md", "docs/plans/archive/kept.md"] {
        assert!(root.join(kept).is_file(), "{kept} was removed");
    }

    let flow_review = format!(".claude/flows/new/{}", layout::REVIEW_STORE_FILE);
    let review = table(&root, &flow_review);
    assert_eq!(str_of(rows(&review, "runs")[0], "command"), Some("review"));
    let finding = rows(&review, "findings")[0];
    for field in ["exported", "exported_as", "export_ledger"] {
        assert!(!finding.contains_key(field), "{field} survived");
    }
    assert!(root.join(format!("{flow_review}.sha256")).is_file());
    let scope = table(
        &root,
        &format!(".claude/{}/whole.toml", layout::REVIEW_SCOPE_DIR),
    );
    assert_eq!(str_of(rows(&scope, "runs")[0], "command"), Some("optimise"));

    for (rel, text) in [
        (
            format!("{}/U1/report.md", layout::REVIEW_RUNS_DIR),
            "a review run artifact\n",
        ),
        (
            format!("{}/new/gate.log", layout::IMPLEMENT_RUNS_DIR),
            "a gate log of the new flow\n",
        ),
        (
            format!("{}/other/gate.log", layout::IMPLEMENT_RUNS_DIR),
            "a gate log already under the current name\n",
        ),
    ] {
        assert_eq!(read(&root, &rel), text, "{rel}");
    }

    let registry = table(&root, ".claude/active-flow.toml");
    let slugs: Vec<&str> = rows(&registry, "active")
        .into_iter()
        .filter_map(|r| str_of(r, "slug"))
        .collect();
    assert_eq!(slugs, ["new"]);
    let inputs = table(&root, ".claude/inputs.toml");
    let ids: Vec<&str> = rows(&inputs, "inputs")
        .into_iter()
        .filter_map(|r| str_of(r, "id"))
        .collect();
    assert_eq!(ids, ["I2"]);
    let settings = read(&root, ".claude/settings.json");
    assert!(!settings.contains("plansDirectory"), "{settings}");
    assert!(settings.contains("Bash(git status)"), "{settings}");
    assert_eq!(read(&root, ".claude/backlog.toml"), "schema_version = 1\n");
}

#[test]
fn apply_merges_checkpoints_into_milestones_and_strips_the_old_schema() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ready(tmp.path());
    migrate_ok(tmp.path(), &["--apply"]);
    let tasks = table(&root, ".claude/flows/new/tasks.toml");

    assert_eq!(tasks["schema_version"].as_integer(), Some(8));
    for key in ["plan_path", "minted_refs", "policy", "checkpoints"] {
        assert!(!tasks.contains_key(key), "{key} survived");
    }
    let milestones: Vec<(&str, &str)> = rows(&tasks, "milestones")
        .into_iter()
        .map(|m| (str_of(m, "id").unwrap(), str_of(m, "rationale").unwrap()))
        .collect();
    assert_eq!(milestones, [("B", "its own goal"), ("A", "the store")]);
    let a = rows(&tasks, "milestones")[1];
    assert_eq!(a["gates"].as_array().map(Vec::len), Some(1));

    let items = rows(&tasks, "items");
    let assigned: Vec<Option<&str>> = items.iter().map(|r| str_of(r, "milestone")).collect();
    assert_eq!(assigned, [Some("A"), Some("B")]);
    for row in &items {
        for field in ["checkpoint", "phase", "phase_depth", "deps_note"] {
            assert!(!row.contains_key(field), "row field {field} survived");
        }
    }
    assert_eq!(
        str_of(rows(&tasks, "changes")[0], "field"),
        Some("milestone")
    );
    assert_eq!(
        str_of(rows(&tasks, "finding_links")[0], "store"),
        Some(format!(".claude/flows/new/{}", layout::REVIEW_STORE_FILE).as_str())
    );
}

#[test]
fn the_report_names_a_timestamped_backup_of_the_pre_run_stores() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ready(tmp.path());
    let before = snapshot(&root);
    let report = migrate_ok(tmp.path(), &["--apply"]);

    let named = report
        .lines()
        .find_map(|line| line.trim().strip_prefix("backup: "))
        .unwrap_or_else(|| panic!("no backup line:\n{report}"));
    let backup = PathBuf::from(named);
    assert_eq!(backups(&root), std::slice::from_ref(&backup));
    let stamp = backup.file_name().unwrap().to_string_lossy().into_owned();
    let shape: Vec<bool> = stamp.chars().map(|c| c.is_ascii_digit()).collect();
    assert_eq!(stamp.len(), 16, "{stamp}");
    assert!(
        shape[..8].iter().all(|d| *d)
            && &stamp[8..9] == "T"
            && shape[9..15].iter().all(|d| *d)
            && stamp.ends_with('Z'),
        "{stamp}"
    );

    let mut saved = BTreeMap::new();
    files(&backup, &backup, &mut saved, &[]);
    let flows: BTreeMap<&String, &Vec<u8>> = before
        .iter()
        .filter(|(rel, _)| rel.starts_with(".claude/flows/"))
        .collect();
    let saved_flows: BTreeMap<&String, &Vec<u8>> = saved
        .iter()
        .filter(|(rel, _)| rel.starts_with(".claude/flows/"))
        .collect();
    assert_eq!(saved_flows, flows);
    for store in ["active-flow.toml", "backlog.toml", "inputs.toml"] {
        for rel in [
            format!(".claude/{store}"),
            format!(".claude/{store}.sha256"),
        ] {
            assert_eq!(saved.get(&rel), before.get(&rel), "{rel}");
            assert_eq!(saved[&rel], fs::read(fixture("ready").join(&rel)).unwrap());
        }
    }
}

#[test]
fn a_second_apply_finds_the_repo_migrated_and_changes_nothing() {
    let tmp = tempfile::tempdir().unwrap();
    let root = ready(tmp.path());
    migrate_ok(tmp.path(), &["--apply"]);
    let after_first = snapshot(&root);
    let first_backups = backups(&root);

    let report = migrate_ok(tmp.path(), &["--apply"]);
    assert!(
        report.contains(&format!("== {}: already migrated", root.display())),
        "{report}"
    );
    assert!(
        report.contains("0 ready, 0 blocked, 1 already migrated"),
        "{report}"
    );
    assert_eq!(snapshot(&root), after_first);
    assert_eq!(backups(&root), first_backups);
}

#[test]
fn each_blocker_leaves_its_repo_with_neither_backup_nor_rewrite() {
    let tmp = tempfile::tempdir().unwrap();
    let folder = tmp.path();
    let mut cases: Vec<(PathBuf, &str)> = vec![
        (
            repo(folder, "open-run", "open-run", &[]),
            "open plan run: flow live, step implement:A",
        ),
        (
            repo(folder, "review-run", "review-run", &[]),
            "unfinished review run U1 in .claude/flows/new/review-v2.toml",
        ),
        (
            repo(folder, "integrity", "integrity", &[]),
            "integrity failure: .claude/backlog.toml:",
        ),
        (
            repo(folder, "clash", "clash", &[]),
            "rename target exists: .claude/flows/new/review-v2.toml -> .claude/flows/new/review.toml",
        ),
        (
            repo(folder, "checkpoints", "checkpoints", &[]),
            ".claude/flows/new/tasks.toml: checkpoints with no milestone row to merge into: Z",
        ),
        (
            repo(folder, "stamp", "stamp", &[]),
            "layout stamp this tomlctl does not read: version 99",
        ),
        (
            repo(
                folder,
                "unreadable",
                "minimal",
                &[(".claude/flows/new/tasks.toml", "schema_version = = 5\n")],
            ),
            "unreadable store: .claude/flows/new/tasks.toml:",
        ),
    ];
    let dirty = repo(folder, "dirty", "minimal", &[]);
    put(
        &dirty,
        ".claude/flows/new/plan.toml",
        "schema_version = 9\n\n",
    );
    cases.push((
        dirty,
        "uncommitted changes to paths it would touch: .claude/flows/new/plan.toml",
    ));
    let no_git = folder.join("no-git");
    lay(&fixture("minimal"), &no_git);
    fs::create_dir_all(no_git.join(".git")).unwrap();
    cases.push((no_git, "cannot read git status:"));

    let before: Vec<BTreeMap<String, Vec<u8>>> =
        cases.iter().map(|(root, _)| snapshot(root)).collect();
    let (output, report) = migrate(folder, &["--apply"], &[("GIT_CEILING_DIRECTORIES", folder)]);
    assert!(output.status.success(), "{report}");
    assert!(
        report.contains(&format!(
            "{} flow-using repositories: 0 ready, {} blocked",
            cases.len(),
            cases.len()
        )),
        "{report}"
    );
    for ((root, line), before) in cases.iter().zip(&before) {
        assert!(
            report.contains(&format!("== {}: blocked\n", root.display())),
            "{}:\n{report}",
            root.display()
        );
        assert!(report.contains(line), "missing `{line}`:\n{report}");
        assert!(
            report.contains(&format!("== {}: blocked, nothing written", root.display())),
            "{report}"
        );
        assert_eq!(&snapshot(root), before, "{} changed", root.display());
        assert!(backups(root).is_empty(), "{} got a backup", root.display());
    }
}

#[test]
fn a_dirty_repo_is_blocked_though_the_environment_names_a_clean_one() {
    let tmp = tempfile::tempdir().unwrap();
    let elsewhere = tempfile::tempdir().unwrap();
    let clean = repo(elsewhere.path(), "clean", "minimal", &[]);
    let dirty = repo(tmp.path(), "dirty", "minimal", &[]);
    put(
        &dirty,
        ".claude/flows/new/plan.toml",
        "schema_version = 9\n\n",
    );
    let before = snapshot(&dirty);

    let (output, report) = migrate(
        tmp.path(),
        &["--apply"],
        &[("GIT_DIR", &clean.join(".git")), ("GIT_WORK_TREE", &clean)],
    );
    assert!(output.status.success(), "{report}");
    assert!(
        report.contains(&format!("== {}: blocked, nothing written", dirty.display())),
        "{report}"
    );
    assert!(
        report.contains("uncommitted changes to paths it would touch: .claude/flows/new/plan.toml"),
        "{report}"
    );
    assert_eq!(snapshot(&dirty), before);
    assert!(backups(&dirty).is_empty());
}

#[test]
fn abandon_open_runs_clears_an_open_plan_run_and_nothing_else() {
    let tmp = tempfile::tempdir().unwrap();
    let open = repo(tmp.path(), "open-run", "open-run", &[]);
    let review = repo(tmp.path(), "review-run", "review-run", &[]);
    let review_before = snapshot(&review);

    let report = migrate_ok(tmp.path(), &["--apply", "--abandon-open-runs"]);
    assert!(
        report.contains("abandoned first under --abandon-open-runs"),
        "{report}"
    );
    assert!(
        report.contains(&format!("== {}: migrated", open.display())),
        "{report}"
    );
    assert!(
        report.contains("abandoned the open run of flow live, step implement:A"),
        "{report}"
    );
    let plan = table(&open, ".claude/flows/live/plan.toml");
    let run = rows(&plan, "run")[0];
    assert_eq!(str_of(run, "outcome"), Some("abandoned"));
    assert!(
        str_of(run, "reason").is_some_and(|r| r.contains("cargo xtask migrate")),
        "{run:?}"
    );
    layout::require_migrated(&open).unwrap();
    assert_eq!(backups(&open).len(), 1);

    assert!(
        report.contains(&format!("== {}: blocked", review.display())),
        "{report}"
    );
    assert_eq!(snapshot(&review), review_before);
    assert!(backups(&review).is_empty());
}
