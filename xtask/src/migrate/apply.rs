//! `--apply` over one classified repository: back up its flow data, then
//! discard, rename and rewrite as its [`RepoPlan`] says, verify every store
//! through tomlctl's schema code and write the layout stamp last. A repository
//! that is blocked or already stamped is left untouched, and a failure part
//! way leaves no stamp, so tomlctl keeps refusing the repository until a
//! rerun finishes the migration.

use std::collections::BTreeSet;
use std::fmt::Write as _;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use toml::{Table, Value};
use tomlctl::layout;
use tomlctl::migrate_support::{self, ReviewStoreAt};

use super::classify::{Blocker, Discard, RepoPlan};
use super::{
    EXCLUDE_BLOCK_END, OLD_REVIEW_SCOPE_DIR, OLD_REVIEW_STORE_FILE, RUN_DIR_RENAMES,
    block_patterns, discard, rewrite,
};

/// Where each repository's backup goes, under its git directory, so it is
/// never committed and never swept.
pub(crate) const BACKUP_DIR: &str = "migrate-backup";
/// The reason an abandoned plan run records.
pub(crate) const ABANDON_REASON: &str = "abandoned by cargo xtask migrate --abandon-open-runs";
const SETTINGS: &str = ".claude/settings.json";
const EXCLUDE: &str = ".git/info/exclude";

#[derive(Debug)]
pub(crate) enum Outcome {
    AlreadyMigrated,
    Blocked,
    Migrated {
        backup: PathBuf,
        done: Vec<String>,
    },
    Failed {
        backup: Option<PathBuf>,
        done: Vec<String>,
        /// The files this run added under the flow and scope directories,
        /// repo-relative and sorted: what to delete before copying `backup`
        /// back.
        created: Vec<String>,
        error: String,
    },
}

/// Migrates the repository `plan` describes. `stamp` names this run's backup
/// directory.
pub(crate) fn apply(plan: &RepoPlan, abandon_open_runs: bool, stamp: &str) -> Outcome {
    if plan.migrated {
        return Outcome::AlreadyMigrated;
    }
    if plan.blocked(abandon_open_runs) {
        return Outcome::Blocked;
    }
    let backup = match back_up(plan, stamp) {
        Ok(backup) => backup,
        Err(error) => {
            return Outcome::Failed {
                backup: None,
                done: Vec::new(),
                created: Vec::new(),
                error: format!("backing up: {error}"),
            };
        }
    };
    let mut done = Vec::new();
    match migrate(plan, abandon_open_runs, &mut done) {
        Ok(()) => Outcome::Migrated { backup, done },
        Err(mut error) => {
            if let Err(e) = restore_exclude(&plan.root, &backup, &mut done) {
                let _ = write!(error, "; restoring {EXCLUDE}: {e}");
            }
            // The run starts with no stamp, and the first store write into a
            // repository holding no flow data adds one.
            match fs::remove_file(plan.root.join(layout::LAYOUT_STAMP)) {
                Ok(()) => {}
                Err(e) if e.kind() == io::ErrorKind::NotFound => {}
                Err(e) => {
                    let _ = write!(error, "; removing {}: {e}", layout::LAYOUT_STAMP);
                }
            }
            let created = created_files(&plan.root, &backup).unwrap_or_else(|e| {
                let _ = write!(error, "; listing the files this run created: {e}");
                Vec::new()
            });
            Outcome::Failed {
                backup: Some(backup),
                done,
                created,
                error,
            }
        }
    }
}

/// The regular files under the flow and scope directories that `backup` does
/// not hold. A directory that is itself a symbolic link is passed over, as
/// [`copy_tree`] backs none of it up.
fn created_files(root: &Path, backup: &Path) -> io::Result<Vec<String>> {
    let mut pending = Vec::new();
    for dir in [
        layout::store_name(layout::FLOWS_DIR),
        layout::REVIEW_SCOPE_DIR,
    ] {
        let rel = format!(".claude/{dir}");
        match fs::symlink_metadata(root.join(&rel)) {
            Ok(meta) if meta.is_dir() => pending.push(rel),
            Ok(_) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(e),
        }
    }
    let mut created = Vec::new();
    while let Some(dir) = pending.pop() {
        for entry in fs::read_dir(root.join(&dir))? {
            let entry = entry?;
            let kind = entry.file_type()?;
            let rel = format!("{dir}/{}", entry.file_name().to_string_lossy());
            if kind.is_dir() {
                pending.push(rel);
            } else if kind.is_file() && !backup.join(&rel).is_file() {
                created.push(rel);
            }
        }
    }
    created.sort();
    Ok(created)
}

/// Writes the backed-up exclude file back with the patterns of the current
/// block added to its own, so a failed run leaves local-only stores hidden
/// under both their old and their new names.
fn restore_exclude(root: &Path, backup: &Path, done: &mut Vec<String>) -> io::Result<()> {
    let saved = backup.join(EXCLUDE);
    if !saved.is_file() {
        return Ok(());
    }
    let mut text = fs::read_to_string(saved)?;
    let current = fs::read_to_string(root.join(EXCLUDE)).unwrap_or_default();
    let held: BTreeSet<&str> = block_patterns(&text).collect();
    let added: String = block_patterns(&current)
        .filter(|pattern| !held.contains(pattern))
        .map(|pattern| format!("{pattern}\n"))
        .collect();
    if !added.is_empty() {
        let end = text.find(EXCLUDE_BLOCK_END).unwrap_or(text.len());
        if end > 0 && !text[..end].ends_with('\n') {
            text.insert(end, '\n');
            text.insert_str(end + 1, &added);
        } else {
            text.insert_str(end, &added);
        }
    }
    fs::write(root.join(EXCLUDE), text)?;
    done.retain(|line| *line != rewrote_exclude());
    Ok(())
}

fn rewrote_exclude() -> String {
    format!("rewrote the local-mode block of {EXCLUDE}")
}

fn migrate(plan: &RepoPlan, abandon_open_runs: bool, done: &mut Vec<String>) -> Result<(), String> {
    let root = plan.root.as_path();
    if abandon_open_runs {
        abandon(root, &plan.blockers, done)?;
    }
    done.extend(discard::apply(root, &plan.discard)?);
    if plan.rewrites.iter().any(|r| r.path == EXCLUDE)
        && migrate_support::rewrite_exclude_block(root)
            .map_err(|e| format!("rewriting {EXCLUDE}: {e:#}"))?
    {
        done.push(rewrote_exclude());
    }
    for slug in &plan.v2_flows {
        flow_review_store(root, slug, done)?;
        tasks_store(root, slug, done)?;
    }
    scope_stores(root, done)?;
    run_dirs(root, done)?;
    verify(root, &plan.v2_flows)?;
    migrate_support::write_layout_stamp(root)
        .map_err(|e| format!("writing {}: {e:#}", layout::LAYOUT_STAMP))?;
    done.push(format!("wrote {}", layout::LAYOUT_STAMP));
    Ok(())
}

/// Closes each open plan run the blockers name, once per flow and step.
fn abandon(root: &Path, blockers: &[Blocker], done: &mut Vec<String>) -> Result<(), String> {
    let steps: BTreeSet<(&str, &str)> = blockers
        .iter()
        .filter_map(|b| match b {
            Blocker::OpenRun { slug, step, .. } => Some((slug.as_str(), step.as_str())),
            _ => None,
        })
        .collect();
    for (slug, step) in steps {
        migrate_support::abandon_runs(root, slug, step, ABANDON_REASON)
            .map_err(|e| format!("abandoning flow {slug} step {step}: {e:#}"))?;
        done.push(format!(
            "abandoned the open run of flow {slug}, step {step}"
        ));
    }
    Ok(())
}

/// Rewrites flow `slug`'s old review store under its current name, then
/// removes the old store and its sidecar.
fn flow_review_store(root: &Path, slug: &str, done: &mut Vec<String>) -> Result<(), String> {
    let rel = format!("{}/{OLD_REVIEW_STORE_FILE}", layout::flow_rel(slug));
    let Some(doc) = read_table(root, &rel)? else {
        return Ok(());
    };
    let at = ReviewStoreAt::Flow(slug.to_string());
    migrate_support::write_review_store(root, &at, &Value::Table(rewrite::review_store(&doc)))
        .map_err(|e| format!("writing the review store of flow {slug}: {e:#}"))?;
    remove_with_sidecar(root, &rel)?;
    done.push(format!(
        "{rel} -> {}/{}",
        layout::flow_rel(slug),
        layout::REVIEW_STORE_FILE
    ));
    Ok(())
}

fn tasks_store(root: &Path, slug: &str, done: &mut Vec<String>) -> Result<(), String> {
    let rel = format!("{}/tasks.toml", layout::flow_rel(slug));
    let Some(doc) = read_table(root, &rel)? else {
        return Ok(());
    };
    let rewritten = rewrite::tasks_store(&doc);
    if rewritten == doc && root.join(format!("{rel}.sha256")).is_file() {
        return Ok(());
    }
    migrate_support::write_tasks_store(root, slug, &Value::Table(rewritten))
        .map_err(|e| format!("writing {rel}: {e:#}"))?;
    done.push(format!("rewrote {rel}"));
    Ok(())
}

/// Rewrites each flow-less review store into the current scope directory,
/// moves anything else the old directory holds across, and removes it.
fn scope_stores(root: &Path, done: &mut Vec<String>) -> Result<(), String> {
    let old_rel = format!(".claude/{OLD_REVIEW_SCOPE_DIR}");
    let old = root.join(&old_rel);
    if !old.is_dir() {
        return Ok(());
    }
    let new_rel = format!(".claude/{}", layout::REVIEW_SCOPE_DIR);
    for name in entry_names(&old)? {
        let Some(scope) = name.strip_suffix(".toml") else {
            continue;
        };
        if !old.join(&name).is_file() {
            continue;
        }
        let rel = format!("{old_rel}/{name}");
        let Some(doc) = read_table(root, &rel)? else {
            continue;
        };
        let at = ReviewStoreAt::Scope(scope.to_string());
        migrate_support::write_review_store(root, &at, &Value::Table(rewrite::review_store(&doc)))
            .map_err(|e| format!("writing the review store of scope {scope}: {e:#}"))?;
        remove_with_sidecar(root, &rel)?;
        done.push(format!("{rel} -> {new_rel}/{name}"));
    }
    move_entries(&old, &root.join(&new_rel))
        .map_err(|e| format!("moving {old_rel}/ into {new_rel}/: {e}"))?;
    done.push(format!("{old_rel}/ -> {new_rel}/"));
    Ok(())
}

/// Renames each old run directory, or merges it into a current one already
/// there; a `.gitignore` both hold is kept from the current one.
fn run_dirs(root: &Path, done: &mut Vec<String>) -> Result<(), String> {
    for (old, new) in RUN_DIR_RENAMES {
        let from = root.join(old);
        if !from.is_dir() {
            continue;
        }
        let to = root.join(new);
        let moved = if to.exists() {
            move_entries(&from, &to)
        } else {
            fs::rename(&from, &to)
        };
        moved.map_err(|e| format!("moving {old}/ to {new}/: {e}"))?;
        done.push(format!("{old}/ -> {new}/"));
    }
    Ok(())
}

/// Moves every entry of `from` into `to`, creating it, then removes `from`.
/// A `.gitignore` already in `to` wins; any other clash fails before moving.
fn move_entries(from: &Path, to: &Path) -> io::Result<()> {
    fs::create_dir_all(to)?;
    let names = entry_names(from).map_err(io::Error::other)?;
    if let Some(name) = names
        .iter()
        .find(|name| *name != ".gitignore" && to.join(name).exists())
    {
        return Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            format!("{name} exists in both"),
        ));
    }
    for name in names {
        if name == ".gitignore" && to.join(&name).exists() {
            fs::remove_file(from.join(&name))?;
        } else {
            fs::rename(from.join(&name), to.join(&name))?;
        }
    }
    fs::remove_dir(from)
}

/// Every store the migrated repository holds, verified against its sidecar
/// and, for the plan, tasks and review stores, parsed by tomlctl's schema.
fn verify(root: &Path, flows: &[String]) -> Result<(), String> {
    fn fail(what: &str, e: impl std::fmt::Display) -> String {
        format!("verifying {what}: {e:#}")
    }
    for slug in flows {
        let dir = layout::flow_rel(slug);
        let has = |file: &str| root.join(&dir).join(file).is_file();
        if has("plan.toml.sha256") {
            migrate_support::verify_plan_store(root, slug)
                .map_err(|e| fail(&format!("{dir}/plan.toml"), e))?;
        } else {
            migrate_support::open_runs(root, slug)
                .map_err(|e| fail(&format!("{dir}/plan.toml"), e))?;
        }
        if has("tasks.toml") {
            migrate_support::verify_tasks_store(root, slug)
                .map_err(|e| fail(&format!("{dir}/tasks.toml"), e))?;
        }
        if has(layout::REVIEW_STORE_FILE) {
            migrate_support::verify_review_store(root, &ReviewStoreAt::Flow(slug.clone()))
                .map_err(|e| fail(&format!("{dir}/{}", layout::REVIEW_STORE_FILE), e))?;
        }
        for name in entry_names(&root.join(&dir))? {
            let checked = ["plan.toml", "tasks.toml", layout::REVIEW_STORE_FILE];
            if name.ends_with(".toml")
                && !checked.contains(&name.as_str())
                && has(&format!("{name}.sha256"))
            {
                let path = root.join(&dir).join(&name);
                migrate_support::verify_integrity(&path)
                    .map_err(|e| fail(&format!("{dir}/{name}"), e))?;
            }
        }
    }
    let scope_dir = root.join(".claude").join(layout::REVIEW_SCOPE_DIR);
    if scope_dir.is_dir() {
        for name in entry_names(&scope_dir)? {
            if let Some(scope) = name.strip_suffix(".toml")
                && scope_dir.join(&name).is_file()
            {
                migrate_support::verify_review_store(
                    root,
                    &ReviewStoreAt::Scope(scope.to_string()),
                )
                .map_err(|e| fail(&format!(".claude/{}/{name}", layout::REVIEW_SCOPE_DIR), e))?;
            }
        }
    }
    for store in layout::REPO_STORES {
        let path = root.join(store);
        if path.is_file() && root.join(format!("{store}.sha256")).is_file() {
            migrate_support::verify_integrity(&path).map_err(|e| fail(store, e))?;
        }
    }
    Ok(())
}

/// Copies the repository's flow data, and every other file the migration
/// removes or rewrites outside `.claude/flows/`, to a fresh directory under
/// the git directory, keeping each path relative to the root.
fn back_up(plan: &RepoPlan, stamp: &str) -> Result<PathBuf, String> {
    let root = plan.root.as_path();
    let mut rels: Vec<String> = vec![
        layout::FLOWS_DIR.to_string(),
        format!(".claude/{OLD_REVIEW_SCOPE_DIR}"),
        format!(".claude/{}", layout::REVIEW_SCOPE_DIR),
        EXCLUDE.to_string(),
    ];
    for file in layout::REPO_STORES.into_iter().chain([SETTINGS]) {
        rels.push(file.to_string());
        rels.push(format!("{file}.sha256"));
    }
    for item in &plan.discard {
        if let Discard::Path { path, .. } = item
            && !path.starts_with(&format!("{}/", layout::FLOWS_DIR))
        {
            rels.push(path.trim_end_matches('/').to_string());
        }
    }
    back_up_paths(root, stamp, &rels)
}

/// Copies each repo-relative path of `rels` that exists, file or directory
/// tree, to a fresh `<git dir>/migrate-backup/<stamp>/`, keeping each path
/// relative to the root, and returns that directory. Fails when it exists
/// already; a path that is not plainly relative is passed over.
pub(crate) fn back_up_paths(root: &Path, stamp: &str, rels: &[String]) -> Result<PathBuf, String> {
    let backup = root.join(".git").join(BACKUP_DIR).join(stamp);
    if backup.exists() {
        return Err(format!("{} exists already", backup.display()));
    }
    fs::create_dir_all(&backup).map_err(|e| format!("creating {}: {e}", backup.display()))?;
    for rel in rels {
        if !discard::plain_relative(rel) {
            continue;
        }
        copy_tree(&root.join(rel), &backup.join(rel)).map_err(|e| format!("copying {rel}: {e}"))?;
    }
    Ok(backup)
}

/// Copies a file or directory tree; a missing source copies nothing, and a
/// symbolic link to a directory is not followed.
fn copy_tree(from: &Path, to: &Path) -> io::Result<()> {
    let Ok(meta) = fs::symlink_metadata(from) else {
        return Ok(());
    };
    if meta.is_dir() {
        fs::create_dir_all(to)?;
        for entry in fs::read_dir(from)? {
            let entry = entry?;
            copy_tree(&entry.path(), &to.join(entry.file_name()))?;
        }
        return Ok(());
    }
    if meta.file_type().is_symlink() && !from.is_file() {
        return Ok(());
    }
    if let Some(parent) = to.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::copy(from, to).map(|_| ())
}

fn remove_with_sidecar(root: &Path, rel: &str) -> Result<(), String> {
    for path in [root.join(rel), root.join(format!("{rel}.sha256"))] {
        match fs::remove_file(&path) {
            Ok(()) => {}
            Err(e) if e.kind() == io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("removing {}: {e}", path.display())),
        }
    }
    Ok(())
}

/// The TOML at `rel` as a table; `None` when there is no such file.
fn read_table(root: &Path, rel: &str) -> Result<Option<Table>, String> {
    let path = root.join(rel);
    if !path.is_file() {
        return Ok(None);
    }
    let text = fs::read_to_string(&path).map_err(|e| format!("reading {rel}: {e}"))?;
    toml::from_str::<Table>(&text)
        .map(Some)
        .map_err(|e| format!("parsing {rel}: {}", e.message()))
}

fn entry_names(dir: &Path) -> Result<Vec<String>, String> {
    let mut names: Vec<String> = fs::read_dir(dir)
        .map_err(|e| format!("reading {}: {e}", dir.display()))?
        .filter_map(Result::ok)
        .map(|e| e.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    Ok(names)
}

/// The current UTC time as `YYYYMMDDTHHMMSSZ`.
pub(crate) fn utc_stamp() -> String {
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs());
    stamp_of(secs)
}

fn stamp_of(secs: u64) -> String {
    let days = i64::try_from(secs / 86_400).unwrap_or(0);
    let rem = secs % 86_400;
    // Howard Hinnant's days-to-civil, for the proleptic Gregorian calendar.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1_460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!(
        "{year:04}{month:02}{day:02}T{:02}{:02}{:02}Z",
        rem / 3_600,
        rem % 3_600 / 60,
        rem % 60
    )
}

/// One repository's lines of the apply summary.
pub(crate) fn summary(out: &mut String, plan: &RepoPlan, outcome: &Outcome) {
    let root = plan.root.display();
    match outcome {
        Outcome::AlreadyMigrated => {
            let _ = writeln!(out, "== {root}: already migrated, left alone");
        }
        Outcome::Blocked => {
            let _ = writeln!(
                out,
                "== {root}: blocked, nothing written (see its report above)"
            );
        }
        Outcome::Migrated { backup, done } => {
            let _ = writeln!(out, "== {root}: migrated");
            let _ = writeln!(out, "  backup: {}", backup.display());
            for line in done {
                let _ = writeln!(out, "    {line}");
            }
        }
        Outcome::Failed {
            backup,
            done,
            created,
            error,
        } => {
            let _ = writeln!(out, "== {root}: FAILED, not stamped: {error}");
            match backup {
                Some(backup) => {
                    let _ = writeln!(out, "  backup: {}", backup.display());
                }
                None => {
                    let _ = writeln!(out, "  nothing was written");
                }
            }
            for line in done {
                let _ = writeln!(out, "    {line}");
            }
            if backup.is_some() {
                let _ = writeln!(out, "  fix the cause and run again");
                if created.is_empty() {
                    let _ = writeln!(
                        out,
                        "  or, to go back, copy the backup's contents over the repository"
                    );
                } else {
                    let _ = writeln!(
                        out,
                        "  or, to go back, delete these files, then copy the backup's contents over the repository:"
                    );
                    for file in created {
                        let _ = writeln!(out, "    {file}");
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    use std::process::Command;

    use super::super::classify::classify;
    use super::super::{EXCLUDE_BLOCK_END, EXCLUDE_BLOCK_START};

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
            ])
            .args(args)
            .status()
            .unwrap();
        assert!(status.success(), "git {args:?}");
    }

    fn repo(seed: impl FnOnce(&Path)) -> (tempfile::TempDir, PathBuf) {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().to_path_buf();
        git(&root, &["init", "-q"]);
        fs::create_dir_all(root.join(".claude/flows")).unwrap();
        seed(&root);
        git(&root, &["add", "-A"]);
        git(&root, &["commit", "-q", "--allow-empty", "-m", "seed"]);
        (tmp, root)
    }

    const PLAN: &str = "schema_version = 9\n";
    const OPEN_PLAN: &str = "schema_version = 9\n\n[[run]]\nstep = \"implement:A\"\n\
        started = 2026-11-06T09:00:00Z\nfinished = \"\"\n";

    const TASKS: &str = r#"schema_version = 5
plan_path = ""

[policy]
max_parallel = 2

[[checkpoints]]
id = "A"
rationale = "the store"

[[milestones]]
id = "A"

[[finding_links]]
ref = "seed-the-store"
store = ".claude/flows/new/review-v2.toml"
fixes = ["F1"]

[[changes]]
ref = "seed-the-store"
field = "checkpoint"
old = ""
new = "A"

[[items]]
id = 1
ref = "seed-the-store"
title = "Seed the store"
effort = "S"
status = "pending"
checkpoint = "A"
phase = "Phase 1"
files = ["src/a.rs"]
needs = []
action = "Seed it."
"#;

    const REVIEW: &str = r#"schema_version = 1

[[runs]]
id = "U1"
command = "review-v2"
family = "code"
depth = "standard"
started = "2026-10-12T10:00:00Z"
finished = "2026-10-12T11:00:00Z"
base = "e23b918"
scope = ["src/**"]

[[findings]]
id = "F1"
run = "U1"
family = "code"
kind = "defect"
lens = "correctness"
route = "verifier"
file = "src/a.rs"
summary = "a summary"
severity = "major"
status = "open"
first_seen = 2026-10-12
exported = true
"#;

    fn seeded(root: &Path) {
        put(root, ".claude/flows/new/plan.toml", PLAN);
        put(root, ".claude/flows/new/tasks.toml", TASKS);
        put(root, ".claude/flows/new/review-v2.toml", REVIEW);
        put(root, ".claude/flows/new/execution-record.toml", "");
        put(
            root,
            ".claude/flows/old/context.toml",
            "plan_path = \"docs/plans/old.md\"\n",
        );
        put(root, "docs/plans/old.md", "x\n");
        put(root, "docs/plans/Notes.md", "x\n");
        put(root, ".claude/review-v2/whole.toml", REVIEW);
        put(root, ".claude/reviews/a.toml", "");
    }

    #[test]
    fn a_ready_repo_is_backed_up_migrated_verified_and_stamped() {
        let (_tmp, root) = repo(seeded);
        put(&root, ".review-v2-runs/U1/a.md", "");
        let plan = classify(&root);
        assert!(!plan.blocked(false), "{:?}", plan.blockers);
        let outcome = apply(&plan, false, "20260101T000000Z");
        let Outcome::Migrated { backup, .. } = &outcome else {
            panic!("{outcome:?}");
        };

        assert!(backup.join(".claude/flows/old/context.toml").is_file());
        assert!(backup.join(".claude/flows/new/review-v2.toml").is_file());
        assert!(backup.join("docs/plans/old.md").is_file());

        assert!(root.join(layout::LAYOUT_STAMP).is_file());
        assert!(!root.join(".claude/flows/old").exists());
        assert!(
            !root
                .join(".claude/flows/new/execution-record.toml")
                .exists()
        );
        assert!(!root.join(".claude/reviews").exists());
        assert!(!root.join("docs/plans/old.md").exists());
        assert!(root.join("docs/plans/Notes.md").is_file());
        assert!(!root.join(".claude/flows/new/review-v2.toml").exists());
        let review = root.join(format!(".claude/flows/new/{}", layout::REVIEW_STORE_FILE));
        assert!(review.is_file());
        let text = fs::read_to_string(&review).unwrap();
        assert!(text.contains("command = \"review\""), "{text}");
        assert!(!text.contains("exported"), "{text}");
        assert!(!root.join(".claude/review-v2").exists());
        assert!(
            root.join(format!(".claude/{}/whole.toml", layout::REVIEW_SCOPE_DIR))
                .is_file()
        );
        assert!(
            root.join(format!("{}/U1/a.md", layout::REVIEW_RUNS_DIR))
                .is_file()
        );
        let tasks = fs::read_to_string(root.join(".claude/flows/new/tasks.toml")).unwrap();
        assert!(tasks.starts_with("schema_version = 8"), "{tasks}");
        assert!(tasks.contains("milestone = \"A\""), "{tasks}");
        assert!(tasks.contains("field = \"milestone\""), "{tasks}");
        assert!(!tasks.contains("checkpoint"), "{tasks}");
        assert!(!tasks.contains("phase"), "{tasks}");
        assert!(
            tasks.contains(&format!("new/{}", layout::REVIEW_STORE_FILE)),
            "{tasks}"
        );
        layout::require_migrated(&root).unwrap();
    }

    #[test]
    fn the_backup_holds_the_owner_record() {
        let owners = ".claude/owners.toml";
        let (_tmp, root) = repo(|root| {
            seeded(root);
            put(root, owners, "schema_version = 1\n");
        });
        let outcome = apply(&classify(&root), false, "20260101T000000Z");
        let Outcome::Migrated { backup, .. } = &outcome else {
            panic!("{outcome:?}");
        };
        assert_eq!(
            fs::read_to_string(backup.join(owners)).unwrap(),
            "schema_version = 1\n"
        );
    }

    #[test]
    fn migrating_reports_the_rewritten_local_exclude_block() {
        let (_tmp, root) = repo(|root| {
            put(root, ".claude/flows/new/plan.toml", PLAN);
            put(root, ".claude/review-v2/whole.toml", REVIEW);
        });
        git(&root, &["config", "--local", "tomlctl.flowStores", "local"]);
        put(
            &root,
            EXCLUDE,
            &format!(
                "mine/\n{EXCLUDE_BLOCK_START}\n/.claude/review-v2/\n/.review-v2-runs/\n{EXCLUDE_BLOCK_END}\n"
            ),
        );
        let outcome = apply(&classify(&root), false, "20260101T000000Z");
        let Outcome::Migrated { done, .. } = &outcome else {
            panic!("{outcome:?}");
        };
        let line = format!("rewrote the local-mode block of {EXCLUDE}");
        assert!(done.contains(&line), "{done:?}");
        let text = fs::read_to_string(root.join(EXCLUDE)).unwrap();
        assert!(text.lines().any(|l| l == "mine/"), "{text}");
        assert!(!text.contains(OLD_REVIEW_SCOPE_DIR), "{text}");
        assert!(!text.contains(".review-v2-runs"), "{text}");
    }

    #[test]
    fn running_twice_changes_nothing_the_second_time() {
        let (_tmp, root) = repo(seeded);
        let first = apply(&classify(&root), false, "20260101T000000Z");
        assert!(matches!(first, Outcome::Migrated { .. }), "{first:?}");
        let before = snapshot(&root);
        let second = apply(&classify(&root), false, "20260101T000001Z");
        assert!(matches!(second, Outcome::AlreadyMigrated), "{second:?}");
        assert_eq!(snapshot(&root), before);
        assert!(
            !root
                .join(".git")
                .join(BACKUP_DIR)
                .join("20260101T000001Z")
                .exists()
        );
    }

    fn snapshot(root: &Path) -> Vec<(String, Vec<u8>)> {
        let mut out = Vec::new();
        let mut pending = vec![root.to_path_buf()];
        while let Some(dir) = pending.pop() {
            for entry in fs::read_dir(&dir).unwrap().filter_map(Result::ok) {
                let path = entry.path();
                if entry.file_name() == ".git" {
                    continue;
                }
                if path.is_dir() {
                    pending.push(path);
                } else {
                    let rel = path.strip_prefix(root).unwrap().display().to_string();
                    out.push((rel, fs::read(&path).unwrap()));
                }
            }
        }
        out.sort();
        out
    }

    #[test]
    fn a_blocked_repo_gets_neither_backup_nor_rewrite() {
        let (_tmp, root) = repo(|root| put(root, ".claude/flows/new/plan.toml", OPEN_PLAN));
        let before = snapshot(&root);
        let outcome = apply(&classify(&root), false, "20260101T000000Z");
        assert!(matches!(outcome, Outcome::Blocked), "{outcome:?}");
        assert_eq!(snapshot(&root), before);
        assert!(!root.join(".git").join(BACKUP_DIR).exists());
    }

    #[test]
    fn abandoning_closes_the_open_run_before_migrating() {
        let (_tmp, root) = repo(|root| put(root, ".claude/flows/new/plan.toml", OPEN_PLAN));
        let outcome = apply(&classify(&root), true, "20260101T000000Z");
        assert!(matches!(outcome, Outcome::Migrated { .. }), "{outcome:?}");
        assert!(migrate_support::open_runs(&root, "new").unwrap().is_empty());
        let plan = fs::read_to_string(root.join(".claude/flows/new/plan.toml")).unwrap();
        assert!(plan.contains(ABANDON_REASON), "{plan}");
    }

    #[test]
    fn a_store_the_schema_refuses_fails_the_repo_unstamped() {
        let (_tmp, root) = repo(|root| {
            put(root, ".claude/flows/new/plan.toml", PLAN);
            put(
                root,
                ".claude/flows/new/review-v2.toml",
                "schema_version = 1\n[[findings]]\nid = 4\n",
            );
        });
        let outcome = apply(&classify(&root), false, "20260101T000000Z");
        let Outcome::Failed { backup, error, .. } = &outcome else {
            panic!("{outcome:?}");
        };
        assert!(backup.is_some());
        assert!(error.contains("review store"), "{error}");
        assert!(!root.join(layout::LAYOUT_STAMP).exists());
    }

    #[test]
    fn a_failed_run_in_local_mode_restores_the_exclude_file_for_the_rerun() {
        let exclude = format!(
            "{EXCLUDE_BLOCK_START}\n/.claude/flows/\n/.claude/review-v2/\n{EXCLUDE_BLOCK_END}\n"
        );
        let (_tmp, root) = repo(|root| {
            git(root, &["config", "--local", "tomlctl.flowStores", "local"]);
            put(root, EXCLUDE, &exclude);
            put(root, ".claude/flows/new/plan.toml", PLAN);
            put(
                root,
                ".claude/flows/new/review-v2.toml",
                "schema_version = 1\n[[findings]]\nid = 4\n",
            );
            put(root, ".claude/review-v2/whole.toml", REVIEW);
        });
        let outcome = apply(&classify(&root), false, "20260101T000000Z");
        let Outcome::Failed { done, .. } = &outcome else {
            panic!("{outcome:?}");
        };
        assert!(!done.contains(&rewrote_exclude()), "{done:?}");
        assert_old_and_new_names_excluded(&root);

        put(&root, ".claude/flows/new/review-v2.toml", REVIEW);
        let outcome = apply(&classify(&root), false, "20260101T000001Z");
        assert!(matches!(outcome, Outcome::Migrated { .. }), "{outcome:?}");
    }

    fn assert_old_and_new_names_excluded(root: &Path) {
        let text = fs::read_to_string(root.join(EXCLUDE)).unwrap();
        let patterns: Vec<&str> = block_patterns(&text).collect();
        for name in [OLD_REVIEW_SCOPE_DIR, layout::REVIEW_SCOPE_DIR] {
            let pattern = format!("/.claude/{name}/");
            assert!(patterns.contains(&pattern.as_str()), "{text}");
        }
    }

    /// A local-mode repository whose second scope store the schema refuses.
    fn refused_second_store(with_flow: bool) -> (tempfile::TempDir, PathBuf) {
        repo(|root| {
            git(root, &["config", "--local", "tomlctl.flowStores", "local"]);
            put(
                root,
                EXCLUDE,
                &format!(
                    "{EXCLUDE_BLOCK_START}\n/.claude/flows/\n/.claude/review-v2/\n{EXCLUDE_BLOCK_END}\n"
                ),
            );
            if with_flow {
                put(root, ".claude/flows/new/plan.toml", PLAN);
                put(root, ".claude/flows/new/tasks.toml", TASKS);
                put(root, ".claude/flows/new/review-v2.toml", REVIEW);
            }
            put(root, ".claude/review-v2/a.toml", REVIEW);
            put(
                root,
                ".claude/review-v2/b.toml",
                "schema_version = 1\n[[findings]]\nid = 4\n",
            );
        })
    }

    #[test]
    fn a_run_failing_on_a_second_scope_store_can_be_repaired_and_rerun() {
        for with_flow in [false, true] {
            let (_tmp, root) = refused_second_store(with_flow);
            let outcome = apply(&classify(&root), false, "20260101T000000Z");
            assert!(matches!(outcome, Outcome::Failed { .. }), "{outcome:?}");
            assert!(!root.join(layout::LAYOUT_STAMP).exists());
            assert_old_and_new_names_excluded(&root);

            put(&root, ".claude/review-v2/b.toml", REVIEW);
            let outcome = apply(&classify(&root), false, "20260101T000001Z");
            assert!(matches!(outcome, Outcome::Migrated { .. }), "{outcome:?}");
            let scope_dir = root.join(".claude").join(layout::REVIEW_SCOPE_DIR);
            assert!(scope_dir.join("a.toml").is_file());
            assert!(scope_dir.join("b.toml").is_file());
        }
    }

    #[test]
    fn deleting_the_created_files_and_copying_the_backup_back_restores_the_tree() {
        for with_flow in [false, true] {
            let (_tmp, root) = refused_second_store(with_flow);
            let exclude = fs::read_to_string(root.join(EXCLUDE)).unwrap();
            // Every store write leaves a lock file, which is not repository data.
            let tree = || {
                let mut files = snapshot(&root);
                files.retain(|(rel, _)| !Path::new(rel).starts_with(".claude/.locks"));
                files
            };
            let before = tree();
            let plan = classify(&root);
            let outcome = apply(&plan, false, "20260101T000000Z");
            let Outcome::Failed {
                backup: Some(backup),
                created,
                ..
            } = &outcome
            else {
                panic!("{outcome:?}");
            };

            let mut printed = String::new();
            summary(&mut printed, &plan, &outcome);
            let first = created.first().expect("the run created a file");
            assert!(printed.contains(&format!("    {first}\n")), "{printed}");
            let rerun = printed.find("run again").unwrap();
            let restore = printed.find("copy the backup").unwrap();
            assert!(rerun < restore, "{printed}");

            for file in created {
                fs::remove_file(root.join(file)).unwrap();
            }
            copy_tree(backup, &root).unwrap();
            assert_eq!(tree(), before);
            assert_eq!(fs::read_to_string(root.join(EXCLUDE)).unwrap(), exclude);

            put(&root, ".claude/review-v2/b.toml", REVIEW);
            let outcome = apply(&classify(&root), false, "20260101T000001Z");
            assert!(matches!(outcome, Outcome::Migrated { .. }), "{outcome:?}");
        }
    }

    #[test]
    fn the_stamp_is_a_sortable_utc_time() {
        assert_eq!(stamp_of(0), "19700101T000000Z");
        assert_eq!(stamp_of(951_782_400), "20000229T000000Z");
        assert_eq!(stamp_of(1_798_761_599), "20261231T235959Z");
    }
}
