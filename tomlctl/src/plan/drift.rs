//! `plan drift`: files changed since the last approval by commits the plan
//! does not own, and with `--uncommitted` the working tree's edits, reported
//! against the tasks still to run. It warns and never fails on drift.

use std::collections::BTreeSet;
use std::path::Path;
use std::process::{Command, Stdio};

use anyhow::Result;
use serde_json::{Value as JsonValue, json};

use super::claims::{self, Claims};
use super::schema::{Bind, PlanStore};
use super::store;
use super::worktree;
use crate::cli::PlanDriftArgs;
use crate::errors::{ErrorKind, tagged_err};
use crate::generated::canonical_path;
use crate::io::repo_or_cwd_root;
use crate::output::print_json_line;
use crate::tasks::schema::{Status, Store};
use crate::tasks::{load_store, resolve_store_path};

/// Marks each commit in `git log --name-only -z` output, ahead of its files.
const COMMIT_MARK: &str = "\u{1}";

pub(super) fn run(args: PlanDriftArgs) -> Result<()> {
    let slug = &args.target.slug;
    let plan = store::load(&store::resolve(slug)?, &args.integrity)?;
    let Some(approval) = plan.approvals.last() else {
        return Err(tagged_err(
            ErrorKind::Validation,
            None,
            format!("plan `{slug}` has no approval to measure drift from"),
        ));
    };
    let tasks = load_store(&resolve_store_path(Some(slug), None)?, &args.integrity)?;
    let root = repo_or_cwd_root()?;

    refuse_unresolved(&root, &approval.commit)?;
    let owned = recorded_commits(&tasks);
    let commits = unowned_commits(&root, &approval.commit, &owned, slug)?;
    let changed: BTreeSet<String> = commits
        .iter()
        .flat_map(|(_, files)| files.iter().cloned())
        .collect();
    let decisions = affected_decisions(&plan, &commits, &changed);
    let uncommitted = if args.uncommitted {
        Some(uncommitted_files(&root, slug)?)
    } else {
        None
    };
    let affected = affected_tasks(&tasks, &changed, uncommitted.as_ref());
    let stale = stale_stamps(&root, &approval.commit, &tasks)?;

    let mut report = json!({
        "ok": stale.is_empty(),
        "approved_commit": approval.commit,
        "changed_files": changed,
        "affected": affected,
        "affected_decisions": decisions,
        "stale_stamps": stale,
    });
    if let Some(uncommitted) = uncommitted {
        report["uncommitted_files"] = json!(uncommitted);
    }
    print_json_line(&report)
}

/// A rebase, a gc or a shallow clone can take the approved commit away, and
/// `git log`'s usage text would not say that is what happened.
fn refuse_unresolved(root: &Path, commit: &str) -> Result<()> {
    let object = format!("{commit}^{{commit}}");
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["cat-file", "-e", "--end-of-options", &object])
        .output()
        .map_err(|e| tagged_err(ErrorKind::Other, None, format!("git cat-file: {e}")))?;
    if out.status.success() {
        return Ok(());
    }
    Err(tagged_err(
        ErrorKind::Validation,
        None,
        format!(
            "the approved commit `{commit}` does not resolve in this repository, so there is \
             nothing to measure drift from: `plan approve --amend` stamps a new approval at HEAD"
        ),
    ))
}

/// One stamp that resolves but is off HEAD's history: the approval, the rows
/// recording it, or both.
struct Stale {
    commit: String,
    approval: bool,
    tasks: Vec<u32>,
}

/// A rebase leaves the old commits resolvable, so `refuse_unresolved` passes
/// while the stamps name history the branch no longer holds. A task stamp that
/// does not resolve is skipped, as it always has been.
fn stale_stamps(root: &Path, approved: &str, tasks: &Store) -> Result<Vec<JsonValue>> {
    let mut stale: Vec<Stale> = Vec::new();
    let mut seen: Vec<(String, Option<String>)> = Vec::new();
    let stamps = std::iter::once((None, approved)).chain(
        tasks
            .items
            .iter()
            .map(|row| (Some(row.id), row.commit.trim()))
            .filter(|(_, commit)| !commit.is_empty()),
    );
    for (id, stamp) in stamps {
        let full = match seen.iter().find(|(s, _)| s == stamp) {
            Some((_, full)) => full.clone(),
            None => {
                let full = resolve(root, stamp)?;
                let full = match full {
                    Some(sha) if !is_ancestor_of_head(root, &sha)? => Some(sha),
                    _ => None,
                };
                seen.push((stamp.to_string(), full.clone()));
                full
            }
        };
        let Some(full) = full else { continue };
        let at = match stale.iter().position(|s| s.commit == full) {
            Some(at) => at,
            None => {
                stale.push(Stale {
                    commit: full,
                    approval: false,
                    tasks: Vec::new(),
                });
                stale.len() - 1
            }
        };
        match id {
            None => stale[at].approval = true,
            Some(id) if !stale[at].tasks.contains(&id) => stale[at].tasks.push(id),
            Some(_) => {}
        }
    }
    if stale.is_empty() {
        return Ok(Vec::new());
    }
    let commits: Vec<&str> = stale.iter().map(|s| s.commit.as_str()).collect();
    let replacements = replacements(root, &commits)?;
    Ok(stale
        .into_iter()
        .map(|s| {
            let mut entry = json!({
                "commit": s.commit,
                "approval": s.approval,
                "tasks": s.tasks,
            });
            if let Some(sha) = replacements
                .iter()
                .find(|(stamp, _)| *stamp == s.commit)
                .map(|(_, sha)| sha)
            {
                entry["replacement"] = json!(sha);
            }
            entry
        })
        .collect())
}

fn git(root: &Path, args: &[&str]) -> Result<std::process::Output> {
    Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .output()
        .map_err(|e| tagged_err(ErrorKind::Other, None, format!("git {}: {e}", args[0])))
}

/// The full sha a stamp names, or `None` when it names no commit, an
/// ambiguous abbreviation included.
fn resolve(root: &Path, stamp: &str) -> Result<Option<String>> {
    let object = format!("{stamp}^{{commit}}");
    let out = git(
        root,
        &[
            "rev-parse",
            "--verify",
            "--quiet",
            "--end-of-options",
            &object,
        ],
    )?;
    let sha = String::from_utf8_lossy(&out.stdout).trim().to_string();
    Ok((out.status.success() && !sha.is_empty()).then_some(sha))
}

/// `merge-base --is-ancestor` exits 1 for "no" and higher for an error.
fn is_ancestor_of_head(root: &Path, sha: &str) -> Result<bool> {
    let out = git(root, &["merge-base", "--is-ancestor", sha, "HEAD"])?;
    match out.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(tagged_err(
            ErrorKind::Other,
            None,
            format!(
                "git merge-base --is-ancestor {sha} HEAD failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ),
        )),
    }
}

/// `(sha, patch-id)` for each commit in `git log -p` output piped through
/// `git patch-id --stable`. A merge or an empty commit has no patch and so no
/// pair.
fn patch_ids(root: &Path, log_args: &[&str]) -> Result<Vec<(String, String)>> {
    let mut log = Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "log",
            "-p",
            "--no-color",
            "--no-ext-diff",
            "--format=commit %H",
        ])
        .args(log_args)
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| tagged_err(ErrorKind::Other, None, format!("git log: {e}")))?;
    let Some(stdout) = log.stdout.take() else {
        return Err(tagged_err(
            ErrorKind::Other,
            None,
            "git log: no stdout".to_string(),
        ));
    };
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args(["patch-id", "--stable"])
        .stdin(Stdio::from(stdout))
        .output()
        .map_err(|e| tagged_err(ErrorKind::Other, None, format!("git patch-id: {e}")))?;
    let status = log
        .wait()
        .map_err(|e| tagged_err(ErrorKind::Other, None, format!("git log: {e}")))?;
    if !status.success() || !out.status.success() {
        return Err(tagged_err(
            ErrorKind::Other,
            None,
            format!(
                "git log -p | git patch-id failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ),
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|line| {
            let (patch, sha) = line.split_once(' ')?;
            Some((sha.trim().to_string(), patch.to_string()))
        })
        .collect())
}

/// For each stale commit, the one commit on HEAD's first-parent history since
/// it forked whose patch-id matches; none when no commit or more than one does.
fn replacements(root: &Path, stale: &[&str]) -> Result<Vec<(String, String)>> {
    let mut wanted = vec!["--no-walk=unsorted", "--end-of-options"];
    wanted.extend_from_slice(stale);
    let wanted = patch_ids(root, &wanted)?;
    if wanted.is_empty() {
        return Ok(Vec::new());
    }
    let mut bases: Vec<String> = Vec::new();
    for (sha, _) in &wanted {
        let out = git(root, &["merge-base", sha, "HEAD"])?;
        let base = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if out.status.success() && !base.is_empty() && !bases.contains(&base) {
            bases.push(base);
        }
    }
    if bases.is_empty() {
        return Ok(Vec::new());
    }
    let excluded: Vec<String> = bases.iter().map(|base| format!("^{base}")).collect();
    let mut walk = vec!["--first-parent", "--end-of-options", "HEAD"];
    walk.extend(excluded.iter().map(String::as_str));
    let history = patch_ids(root, &walk)?;
    Ok(wanted
        .into_iter()
        .filter_map(|(sha, patch)| {
            let mut hits = history.iter().filter(|(_, p)| *p == patch);
            match (hits.next(), hits.next()) {
                (Some((found, _)), None) => Some((sha, found.clone())),
                _ => None,
            }
        })
        .collect())
}

fn recorded_commits(tasks: &Store) -> Vec<String> {
    tasks
        .items
        .iter()
        .map(|row| row.commit.trim().to_string())
        .filter(|commit| !commit.is_empty())
        .collect()
}

/// A recorded commit may be abbreviated, so either side may be the prefix.
fn is_owned(owned: &[String], sha: &str) -> bool {
    owned
        .iter()
        .any(|recorded| sha.starts_with(recorded.as_str()) || recorded.starts_with(sha))
}

/// `--no-renames` lists a rename's source too, which is the path a row names, and
/// `-z` hands over every path verbatim, where the line form C-quotes a tab, a
/// newline, a quote or a backslash whatever `core.quotePath` says.
fn unowned_commits(root: &Path, since: &str, owned: &[String], slug: &str) -> Result<Vec<Commit>> {
    let range = format!("{since}..HEAD");
    let format = format!("--format={COMMIT_MARK}%H");
    let out = Command::new("git")
        .arg("-C")
        .arg(root)
        .args([
            "log",
            "--no-renames",
            "--name-only",
            "-z",
            &format,
            "--end-of-options",
            &range,
        ])
        .output()
        .map_err(|e| tagged_err(ErrorKind::Other, None, format!("git log: {e}")))?;
    if !out.status.success() {
        return Err(tagged_err(
            ErrorKind::Other,
            None,
            format!(
                "git log {range} failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ),
        ));
    }
    let flow_dir = format!(".claude/flows/{slug}/");
    Ok(parse_commits(
        &String::from_utf8_lossy(&out.stdout),
        owned,
        &flow_dir,
    ))
}

/// One unowned commit: its sha and the files it touched, in log order.
type Commit = (String, Vec<String>);

/// One entry per decision whose file `binds` meet `changed`; `commits` holds the
/// unowned commits that touched those bound files, newest first as git logs them.
fn affected_decisions(
    plan: &PlanStore,
    commits: &[Commit],
    changed: &BTreeSet<String>,
) -> Vec<JsonValue> {
    plan.decisions
        .iter()
        .filter_map(|decision| {
            let hit: Vec<&String> = decision
                .binds
                .iter()
                .filter(|entry| matches!(Bind::parse(entry), Some(Bind::Path(_))))
                .filter(|entry| changed.iter().any(|path| claims::owns(entry, path)))
                .collect();
            if hit.is_empty() {
                return None;
            }
            let touching: Vec<&String> = commits
                .iter()
                .filter(|(_, files)| {
                    hit.iter()
                        .any(|entry| files.iter().any(|f| claims::owns(entry, f)))
                })
                .map(|(sha, _)| sha)
                .collect();
            Some(json!({
                "id": decision.id,
                "binds_hit": hit,
                "commits": touching,
            }))
        })
        .collect()
}

/// Each token is NUL-terminated: `<mark><sha>`, then a commit's paths, the first
/// of them after one newline git puts there. That newline alone is stripped,
/// since any other edge byte belongs to the path. A mark must carry a hex sha, so
/// a path that merely opens with the mark byte stays a path. Paths under
/// `flow_dir` are the flow's own stores, which are never drift.
#[cfg(test)]
fn parse_log(log: &str, owned: &[String], flow_dir: &str) -> BTreeSet<String> {
    parse_commits(log, owned, flow_dir)
        .into_iter()
        .flat_map(|(_, files)| files)
        .collect()
}

fn parse_commits(log: &str, owned: &[String], flow_dir: &str) -> Vec<Commit> {
    let mut commits: Vec<Commit> = Vec::new();
    let mut counted = false;
    let mut first_path = false;
    for token in log.split('\0') {
        let sha = token
            .strip_prefix(COMMIT_MARK)
            .filter(|sha| !sha.is_empty() && sha.bytes().all(|byte| byte.is_ascii_hexdigit()));
        if let Some(sha) = sha {
            counted = !is_owned(owned, sha);
            if counted {
                commits.push((sha.to_string(), Vec::new()));
            }
            first_path = true;
            continue;
        }
        let path = if first_path {
            token.strip_prefix('\n').unwrap_or(token)
        } else {
            token
        };
        first_path = false;
        if counted
            && !path.is_empty()
            && !path.starts_with(flow_dir)
            && let Some((_, files)) = commits.last_mut()
        {
            files.push(path.to_string());
        }
    }
    commits
}

/// Paths under either of the flow's directories are its stores and its run
/// notes, which are never drift.
pub(super) fn uncommitted_files(root: &Path, slug: &str) -> Result<BTreeSet<String>> {
    let skip = [
        format!(".claude/flows/{slug}/"),
        format!("docs/flows/{slug}/"),
    ];
    worktree::uncommitted(root, &skip)
}

/// Entries of rows the run has worked but not yet committed: an uncommitted
/// edit to a path one of them owns is the run's own work, not drift.
fn own_work(tasks: &Store) -> Claims {
    let entries = tasks
        .items
        .iter()
        .filter(|row| {
            let started = matches!(
                row.status,
                Status::Done | Status::InProgress | Status::Failed | Status::Parked
            ) || !row.agent.trim().is_empty();
            started && row.commit.trim().is_empty()
        })
        .flat_map(|row| row.files.iter().map(|file| (row.id, file.clone())));
    Claims::new(entries, std::iter::empty::<&str>())
}

fn owned_by_any(entries: &[String], path: &str) -> bool {
    entries.iter().any(|entry| claims::owns(entry, path))
}

/// The matched names of `paths` under `entries`, in entry order: an entry a
/// path equals is listed as written, and a path beneath a folder entry is
/// listed itself, never the folder.
fn matched<'a>(entries: &'a [String], paths: &[&'a String]) -> Vec<&'a String> {
    let mut out: Vec<&String> = Vec::new();
    for entry in entries {
        let wanted = canonical_path(entry);
        for path in paths.iter().copied().filter(|p| claims::owns(entry, p)) {
            let name = if canonical_path(path) == wanted {
                entry
            } else {
                path
            };
            if !out.contains(&name) {
                out.push(name);
            }
        }
    }
    out
}

/// Committed changes affect pending and in-progress rows; uncommitted paths
/// affect only pending rows, and are listed again under `uncommitted`.
fn affected_tasks(
    tasks: &Store,
    changed: &BTreeSet<String>,
    uncommitted: Option<&BTreeSet<String>>,
) -> Vec<JsonValue> {
    let own = uncommitted.map(|_| own_work(tasks)).unwrap_or_default();
    tasks
        .items
        .iter()
        .filter_map(|row| {
            let committed: Vec<&String> =
                if matches!(row.status, Status::Pending | Status::InProgress) {
                    changed
                        .iter()
                        .filter(|path| owned_by_any(&row.files, path))
                        .collect()
                } else {
                    Vec::new()
                };
            let dirty: Vec<&String> = match uncommitted {
                Some(paths) if matches!(row.status, Status::Pending) => paths
                    .iter()
                    .filter(|path| owned_by_any(&row.files, path) && !own.holds(path))
                    .collect(),
                _ => Vec::new(),
            };
            if committed.is_empty() && dirty.is_empty() {
                return None;
            }
            let open = matched(&row.files, &dirty);
            let mut either = committed;
            either.extend(dirty.iter().copied());
            let hit = matched(&row.files, &either);
            let premises: Vec<JsonValue> = tasks
                .specs
                .iter()
                .filter(|spec| spec.r#ref == row.r#ref)
                .flat_map(|spec| spec.premises.iter())
                .map(|p| json!({ "claim": p.claim, "check": p.check, "at": p.at }))
                .collect();
            let mut entry = json!({
                "id": row.id,
                "ref": row.r#ref,
                "files": hit,
                "premises": premises,
            });
            if !open.is_empty() {
                entry["uncommitted"] = json!(open);
            }
            Some(entry)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const FLOW_DIR: &str = ".claude/flows/s/";

    #[test]
    fn owned_commits_contribute_no_files() {
        let log = "\u{1}aaa111\0\nsrc/a.rs\0\u{1}bbb222\0\nsrc/b.rs\0";
        let files = parse_log(log, &["aaa".to_string()], FLOW_DIR);
        assert_eq!(files.into_iter().collect::<Vec<_>>(), ["src/b.rs"]);
    }

    #[test]
    fn the_flows_own_stores_are_not_changed_files() {
        let log = "\u{1}aaa111\0\n.claude/flows/s/tasks.toml\0.claude/flows/s2/x.toml\0src/a.rs\0";
        let files = parse_log(log, &[], FLOW_DIR);
        assert_eq!(
            files.into_iter().collect::<Vec<_>>(),
            [".claude/flows/s2/x.toml", "src/a.rs"]
        );
    }

    #[test]
    fn a_commit_with_no_files_leaves_the_next_commit_readable() {
        let log = "\u{1}aaa111\0\u{1}bbb222\0\nsrc/b.rs\0";
        let files = parse_log(log, &[], FLOW_DIR);
        assert_eq!(files.into_iter().collect::<Vec<_>>(), ["src/b.rs"]);
    }

    #[test]
    fn only_the_newline_git_adds_is_stripped_from_a_path() {
        let log = "\u{1}aaa111\0\n\nlead.rs\0 edge \0nl\nname\0\u{1}odd name\0";
        let files = parse_log(log, &[], FLOW_DIR);
        assert_eq!(
            files.into_iter().collect::<Vec<_>>(),
            ["\u{1}odd name", "\nlead.rs", " edge ", "nl\nname"]
        );
    }

    #[test]
    fn started_row_reset_to_pending_is_own_work() {
        use crate::tasks::schema::{Effort, TaskRow};
        let row = TaskRow {
            id: 1,
            r#ref: "reset-row".to_string(),
            title: "Reset row".to_string(),
            effort: Effort::S,
            status: Status::Pending,
            checkpoint: String::new(),
            phase: String::new(),
            phase_depth: 0,
            heading_depth: 4,
            files: vec!["src/a.rs".to_string()],
            needs: Vec::new(),
            coupling: Vec::new(),
            deps_note: String::new(),
            action: String::new(),
            detail: String::new(),
            acceptance: String::new(),
            agent: "plan-worker-lite".to_string(),
            commit: String::new(),
        };
        let store = Store {
            items: vec![row],
            ..Store::default()
        };
        let changed = BTreeSet::new();
        let uncommitted = BTreeSet::from(["src/a.rs".to_string()]);
        let hits = affected_tasks(&store, &changed, Some(&uncommitted));
        assert!(hits.is_empty());
    }
}
