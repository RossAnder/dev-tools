//! `plan task-check`: one task's own checks, run through the list runner and
//! recorded in `result.json` under the flow's run directory. The list is the
//! files form of each of the milestone's gates over the task's files, the
//! task's worker-owned accept checks, and the gate-owned accept checks the
//! gate list narrows or keeps as commands. It writes no flow store; a fix form
//! is given only files the task holds.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result};
use serde_json::{Map, Value as JsonValue, json};
use sha2::{Digest, Sha256};

use super::emit::spec_of;
use super::gate::list::{GateSets, gate_sets_with, milestone_config};
use super::gate::run_dir::{self, RunEntry};
use super::store;
use crate::cli::{PlanTaskCheckArgs, ReadIntegrityArgs};
use crate::errors::{ErrorKind, tagged_err};
use crate::gate::runner::{parse_command, recognise};
use crate::gate::{CommandResult, RunListOpts, run_list};
use crate::gates_config::{GatesConfig, Tier};
use crate::integrity::hex_lower;
use crate::invocation::ExitWith;
use crate::io::repo_or_cwd_root;
use crate::output::print_json_line;
use crate::tasks::schema::{RUN_BY_WORKER, Store, TaskRow, normal_path};
use crate::tasks::{load_store, resolve_store_path};

const RUNS_DIR: &str = ".implement-v2-runs";
const RESULT: &str = "result.json";
const TIER_TASK: &str = "task";
/// How many failed ids the printed object lists per check.
const SHOWN_IDS: usize = 10;
const NOISE: &str = "noise";

/// One check of the task's list, with what `result.json` says of it.
pub(in crate::plan) struct Check {
    pub(in crate::plan) kind: &'static str,
    accept: Option<usize>,
    pub(in crate::plan) entry: RunEntry,
}

pub(super) fn run(args: PlanTaskCheckArgs) -> Result<()> {
    let PlanTaskCheckArgs {
        target,
        task,
        list,
        lock_wait_s,
        budget_s,
        shell,
        integrity,
    } = args;
    let slug = target.slug;
    let plan_path = store::resolve(&slug)?;
    let tasks_path = resolve_store_path(Some(&slug), None)?;
    if !tasks_path.exists() {
        store::require_open(&plan_path)?;
    }
    let tasks = load_store(
        &tasks_path,
        &ReadIntegrityArgs {
            verify_integrity: integrity.verify_integrity,
            strict_read: true,
        },
    )?;
    let row = tasks.find(task).ok_or_else(|| {
        tagged_err(
            ErrorKind::NotFound,
            None,
            format!("no task {task} in the store"),
        )
    })?;
    let plan = if plan_path.is_file() {
        Some(store::load(
            &plan_path,
            &ReadIntegrityArgs {
                verify_integrity: integrity.verify_integrity,
                strict_read: false,
            },
        )?)
    } else {
        None
    };
    let requests = plan
        .as_ref()
        .map_or(&[][..], |plan| plan.requests.as_slice());
    let root = crate::strip_verbatim_drive(repo_or_cwd_root()?);
    let config = milestone_config(&tasks, requests, &row.checkpoint, &root)?;
    let sets = gate_sets_with(&tasks, &row.checkpoint, &root, &config)?;
    let checks = build(&tasks, row, &sets, &config.config, &root);

    if list {
        let listed: Vec<JsonValue> = checks
            .iter()
            .enumerate()
            .map(|(index, check)| {
                let mut entry = json!({
                    "id": format!("c{}", index + 1),
                    "kind": check.kind,
                    "accept": check.accept,
                    "command": check.entry.command,
                    "build_lock": check.entry.build_lock,
                });
                if let Some(fix) = &check.entry.fix {
                    entry["fix"] = json!(fix);
                }
                entry
            })
            .collect();
        return print_json_line(&json!({ "task": task, "checks": listed }));
    }

    let dir = root
        .join(RUNS_DIR)
        .join(&slug)
        .join("checks")
        .join(format!("task-{task}"));
    if dir.exists() {
        fs::remove_dir_all(&dir).with_context(|| format!("clearing {}", dir.display()))?;
    }
    let dir = run_dir::prepare(&root, &dir)?;
    let entries: Vec<RunEntry> = checks.iter().map(|check| check.entry.clone()).collect();
    let ids = run_dir::write(
        &dir,
        &entries,
        &config.config,
        &config.config.transient_patterns,
        run_dir::DEFAULT_TIMEOUT_S,
    )?;
    let (results, stopped_after_tier) = if entries.is_empty() {
        (Vec::new(), None)
    } else {
        let opts = RunListOpts {
            shell,
            cwd: Some(root.clone()),
            lock_wait_s: Some(lock_wait_s),
            budget_s: Some(budget_s),
        };
        let ran = run_list(&dir, &opts)?;
        (ran.commands, ran.stopped_after_tier)
    };

    let mut rows: Vec<JsonValue> = Vec::with_capacity(checks.len());
    let mut printed: Vec<JsonValue> = Vec::new();
    let mut counts: Map<String, JsonValue> = [
        "pass", "fixed", "flaky", "fail", "timeout", "not_run", NOISE,
    ]
    .into_iter()
    .map(|outcome| (outcome.to_string(), json!(0)))
    .collect();
    let mut passed = true;
    for ((check, id), result) in checks.iter().zip(&ids).zip(&results) {
        let outcome = if is_noise(result, &row.files, &config.config, &root) {
            NOISE
        } else {
            result.outcome.as_str()
        };
        let reason = result.reason.map(|reason| reason.as_str());
        passed &= match outcome {
            "pass" | "fixed" | "flaky" | NOISE => true,
            "not_run" => matches!(reason, Some("lock" | "budget")),
            _ => false,
        };
        if let Some(count) = counts.get_mut(outcome) {
            *count = json!(count.as_u64().unwrap_or(0) + 1);
        }
        let mut full = json!({
            "id": id,
            "kind": check.kind,
            "accept": check.accept,
            "command": result.command,
            "outcome": outcome,
            "summary": result.summary,
            "failed_ids": result.failed_ids,
            "paths": result.paths,
            "tail": result.tail,
        });
        if let Some(reason) = reason {
            full["reason"] = json!(reason);
        }
        rows.push(full);
        if outcome != "pass" {
            let shown: Vec<&String> = result.failed_ids.iter().take(SHOWN_IDS).collect();
            let mut line = json!({
                "id": id,
                "kind": check.kind,
                "accept": check.accept,
                "outcome": outcome,
                "summary": result.summary,
                "failed_ids": shown,
                "paths": result.paths,
                "tail": result.tail,
            });
            if let Some(reason) = reason {
                line["reason"] = json!(reason);
            }
            printed.push(line);
        }
    }

    let digest = files_digest(&root, &row.files);
    let record = json!({ "task": task, "digest": digest, "checks": rows });
    let text = serde_json::to_string_pretty(&record).context("serialising the result")?;
    fs::write(dir.join(RESULT), format!("{text}\n"))
        .with_context(|| format!("writing {}", dir.join(RESULT).display()))?;
    print_json_line(&json!({
        "task": task,
        "counts": counts,
        "stopped_after_tier": stopped_after_tier,
        "commands": printed,
        "run_dir": dir.to_string_lossy().replace('\\', "/"),
    }))?;
    if passed {
        Ok(())
    } else {
        Err(ExitWith(1).into())
    }
}

/// The task's list: the files forms, then its worker-owned accept checks, then
/// the gate-owned accept checks the gate list proves or keeps as commands, by
/// entry. Every entry carries tier `task`.
pub(in crate::plan) fn build(
    tasks: &Store,
    row: &TaskRow,
    sets: &GateSets,
    config: &GatesConfig,
    root: &Path,
) -> Vec<Check> {
    let mut checks = files_forms(tasks, row, config, root);
    let Some(spec) = spec_of(tasks, row) else {
        return checks;
    };
    for (index, accept) in spec.accept.iter().enumerate() {
        if accept.owner() == RUN_BY_WORKER && !accept.check.trim().is_empty() {
            checks.push(Check {
                kind: "accept",
                accept: Some(index),
                entry: RunEntry {
                    command: accept.check.clone(),
                    source: format!("accept:{}:{index}", row.id),
                    tier: Some(TIER_TASK.to_string()),
                    build_lock: recognise(&accept.check, config)
                        .is_some_and(|rec| !rec.parallel_safe),
                    ..RunEntry::default()
                },
            });
        }
    }
    let mut tests: Vec<(usize, RunEntry)> = Vec::new();
    for proof in &sets.proofs {
        let Some(index) = proof["accept"]
            .as_u64()
            .and_then(|i| usize::try_from(i).ok())
        else {
            continue;
        };
        if proof["task"].as_u64() != Some(u64::from(row.id)) {
            continue;
        }
        let Some(accept) = spec.accept.get(index) else {
            continue;
        };
        tests.push((
            index,
            RunEntry {
                command: accept.check.clone(),
                source: format!("accept:{}:{index}", row.id),
                ..RunEntry::default()
            },
        ));
    }
    for entry in &sets.commands {
        let Some(index) = entry["source"]
            .as_str()
            .and_then(|source| source.strip_prefix(&format!("accept:{}:", row.id)))
            .and_then(|index| index.parse::<usize>().ok())
        else {
            continue;
        };
        tests.push((index, RunEntry::from_list(entry)));
    }
    tests.sort_by_key(|(index, _)| *index);
    for (index, mut entry) in tests {
        entry.tier = Some(TIER_TASK.to_string());
        entry.build_lock = recognise(&entry.command, config).is_none_or(|rec| !rec.parallel_safe);
        checks.push(Check {
            kind: "test",
            accept: Some(index),
            entry,
        });
    }
    checks
}

/// The files form of each of the milestone's gates that has one, over the
/// task's files its `paths` match. `{files}` takes them all, `{file}` makes
/// one check per file, and a form with neither runs once. A fix form with
/// neither placeholder is left off, since it would act beyond those files.
fn files_forms(tasks: &Store, row: &TaskRow, config: &GatesConfig, root: &Path) -> Vec<Check> {
    let files: Vec<String> = expand(root, &row.files)
        .into_iter()
        .filter(|path| root.join(path).is_file())
        .collect();
    let gates = tasks
        .milestones
        .iter()
        .filter(|spec| spec.id == row.checkpoint)
        .flat_map(|spec| &spec.gates);
    let mut seen: BTreeSet<String> = BTreeSet::new();
    let mut checks = Vec::new();
    for gate in gates {
        let Some(entry) = config.lookup(gate) else {
            continue;
        };
        let Some(form) = entry.files.as_deref() else {
            continue;
        };
        let matched: Vec<&str> = files
            .iter()
            .map(String::as_str)
            .filter(|path| entry.covers(path))
            .collect();
        if matched.is_empty() {
            continue;
        }
        let kind = if entry.fix.is_some() {
            "format"
        } else if recognise(gate, config).is_some_and(|rec| rec.tier == Tier::Cheap) {
            "lint"
        } else {
            "narrow"
        };
        let groups: Vec<Vec<&str>> = if form.contains("{file}") && !form.contains("{files}") {
            matched.iter().map(|path| vec![*path]).collect()
        } else {
            vec![matched]
        };
        for group in groups {
            let command = fill(form, &group);
            if !seen.insert(command.clone()) {
                continue;
            }
            let fix = entry
                .fix
                .as_deref()
                .filter(|fix| fix.contains("{files}") || fix.contains("{file}"))
                .map(|fix| fill(fix, &group));
            let build_lock = entry.build_lock == Some(true)
                || recognise(&command, config).is_some_and(|rec| !rec.parallel_safe);
            checks.push(Check {
                kind,
                accept: None,
                entry: RunEntry {
                    command,
                    source: format!("task:{}:{kind}", row.id),
                    tier: Some(TIER_TASK.to_string()),
                    timeout_s: entry.timeout_s,
                    build_lock,
                    fix,
                    ..RunEntry::default()
                },
            });
        }
    }
    checks
}

/// `form` with `{files}` filled by `files`, quoted and space-separated, and
/// `{file}` by each file in turn, the commands joined by `&&`.
fn fill(form: &str, files: &[&str]) -> String {
    let joined = files.iter().map(|f| quote(f)).collect::<Vec<_>>().join(" ");
    let form = form.replace("{files}", &joined);
    if !form.contains("{file}") {
        return form;
    }
    files
        .iter()
        .map(|file| form.replace("{file}", &quote(file)))
        .collect::<Vec<_>>()
        .join(" && ")
}

fn quote(path: &str) -> String {
    let plain = !path.is_empty()
        && path
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_./-+@%:,=".contains(&b));
    if plain {
        path.to_string()
    } else {
        format!("'{}'", path.replace('\'', r"'\''"))
    }
}

/// A failed check whose log names repo paths, none among the task's files once
/// resolved against the check's scope, and no failed test id.
fn is_noise(result: &CommandResult, files: &[String], config: &GatesConfig, root: &Path) -> bool {
    if result.outcome.as_str() != "fail" || !result.failed_ids.is_empty() || result.paths.is_empty()
    {
        return false;
    }
    let scope = scope_dir(&result.command, config, root);
    !result
        .paths
        .iter()
        .any(|path| join_rel(&scope, path).is_some_and(|resolved| among(&resolved, files)))
}

/// Whether the repo-relative `path` is one of `files` or lies under one of
/// its directory entries.
fn among(path: &str, files: &[String]) -> bool {
    files.iter().any(|file| {
        let file = normal_path(file);
        let file = file.trim_end_matches('/');
        !file.is_empty() && (path == file || path.starts_with(&format!("{file}/")))
    })
}

/// The repo-relative directory a check's relative paths resolve against: its
/// `cd` or `--cwd` directory, then the workspace root of its
/// `--manifest-path`, else the repository root, written `""`.
fn scope_dir(command: &str, config: &GatesConfig, root: &Path) -> String {
    let (dir, manifest) = match recognise(command, config) {
        Some(recognised) => (
            recognised.scope.cd.or(recognised.scope.cwd),
            recognised.scope.manifest_path,
        ),
        None => (parse_command(command).cd, None),
    };
    let base = dir.and_then(|dir| join_rel("", &dir)).unwrap_or_default();
    let Some(manifest) = manifest else {
        return base;
    };
    let package = match manifest.rsplit_once('/') {
        Some((dir, _)) => join_rel(&base, dir),
        None => Some(base.clone()),
    };
    let Some(package) = package else {
        return base;
    };
    workspace_root(root, &package).unwrap_or(package)
}

/// The nearest directory from `package` up to the root whose `Cargo.toml`
/// declares a `[workspace]`.
fn workspace_root(root: &Path, package: &str) -> Option<String> {
    let mut dir = package.to_string();
    loop {
        let declares = fs::read_to_string(root.join(&dir).join("Cargo.toml"))
            .is_ok_and(|text| text.lines().any(|line| line.trim() == "[workspace]"));
        if declares {
            return Some(dir);
        }
        if dir.is_empty() {
            return None;
        }
        dir = dir
            .rsplit_once('/')
            .map_or(String::new(), |(up, _)| up.to_string());
    }
}

/// `path` joined under the repo-relative `dir`, `.` and `..` resolved; none
/// for an absolute path or one that leaves the repository.
fn join_rel(dir: &str, path: &str) -> Option<String> {
    let path = path.replace('\\', "/");
    if path.starts_with('/') || path.get(1..2) == Some(":") {
        return None;
    }
    let mut parts: Vec<&str> = Vec::new();
    for part in dir.split('/').chain(path.split('/')) {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            part => parts.push(part),
        }
    }
    Some(parts.join("/"))
}

/// Each of `files`, repo-relative, with a directory entry replaced by every
/// file under it that git does not ignore; sorted, and a missing path kept.
fn expand(root: &Path, files: &[String]) -> BTreeSet<String> {
    let mut out = BTreeSet::new();
    for file in files {
        let file = normal_path(file);
        let file = file.trim_end_matches('/');
        if file.is_empty() {
            continue;
        }
        if root.join(file).is_dir() {
            out.extend(listed_under(root, file));
        } else {
            out.insert(file.to_string());
        }
    }
    out
}

/// The files under `dir` that git tracks or leaves unignored; with no git, every
/// file under it.
fn listed_under(root: &Path, dir: &str) -> Vec<String> {
    let listed = Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "ls-files",
            "-z",
            "--full-name",
            "--cached",
            "--others",
            "--exclude-standard",
            "--",
            dir,
        ])
        .stdin(Stdio::null())
        .output()
        .ok()
        .filter(|out| out.status.success());
    match listed {
        Some(out) => out
            .stdout
            .split(|b| *b == 0)
            .filter(|path| !path.is_empty())
            .map(|path| String::from_utf8_lossy(path).into_owned())
            .collect(),
        None => {
            let mut found = Vec::new();
            walk(root, &root.join(dir), &mut found);
            found
        }
    }
}

fn walk(root: &Path, dir: &Path, found: &mut Vec<String>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path: PathBuf = entry.path();
        if path.is_dir() {
            walk(root, &path, found);
        } else if let Ok(rel) = path.strip_prefix(root) {
            found.push(rel.to_string_lossy().replace('\\', "/"));
        }
    }
}

/// A sha256 over `files` as [`expand`] lists them, in sorted order: each
/// file's repo-relative path, a NUL, its bytes and a NUL, and a missing file's
/// path and a NUL alone. Lowercase hex.
pub(in crate::plan) fn files_digest(root: &Path, files: &[String]) -> String {
    let mut hasher = Sha256::new();
    for path in expand(root, files) {
        hasher.update(path.as_bytes());
        hasher.update([0]);
        if let Ok(bytes) = fs::read(root.join(&path)) {
            hasher.update(&bytes);
            hasher.update([0]);
        }
    }
    hex_lower(&hasher.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fill_quotes_and_repeats_per_file() {
        assert_eq!(
            fill("fmt {files}", &["a.rs", "b c.rs"]),
            "fmt a.rs 'b c.rs'"
        );
        assert_eq!(
            fill("fmt {file}", &["a.rs", "b.rs"]),
            "fmt a.rs && fmt b.rs"
        );
        assert_eq!(fill("clippy --all", &["a.rs"]), "clippy --all");
    }

    #[test]
    fn among_reads_directory_entries_as_prefixes() {
        let files = vec!["src/a.rs".to_string(), "tests/fixtures/".to_string()];
        assert!(among("src/a.rs", &files));
        assert!(among("tests/fixtures/x/y.toml", &files));
        assert!(!among("src/a.rs.bak", &files));
        assert!(!among("tests/fixturesx", &files));
    }

    #[test]
    fn files_digest_changes_with_bytes_and_counts_a_missing_path() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        fs::write(root.join("a.txt"), "one").unwrap();
        let files = vec!["a.txt".to_string(), "gone.txt".to_string()];
        let first = files_digest(root, &files);
        assert_eq!(first, files_digest(root, &files));
        fs::write(root.join("a.txt"), "two").unwrap();
        assert_ne!(first, files_digest(root, &files));
        assert_ne!(files_digest(root, &files), files_digest(root, &files[..1]));
    }
}
