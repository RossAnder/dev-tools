//! A flow-bound run's bounds, computed from the flow's task commit stamps by
//! the rule the `review-engine` skill states under Bounds and scope. The
//! stamps must lie on one ancestry line: `base` is the oldest stamp's first
//! parent and the scope is the files the stamps touch. A later commit that
//! touches those files, and more than the flow's own records, extends `head`
//! to `HEAD` and adds its files to the scope.
//!
//! [`coverage`] says which of those stamps the finished runs of a family have
//! already reviewed, so a run can be bounded to the rest, and
//! [`duplication_reviews`] what each finished code review found of copies.

use std::collections::BTreeSet;
use std::path::Path;

use anyhow::Result;

use super::cells::{PathSet, ScopeView, parent_dir};
use super::fields::{CellStatus, Family, FindingStatus, instance_path};
use super::invalid;
use super::runs::{git, git_output, resolve_rev};
use super::store::{Run, Store};
use super::survey::scope_pathspecs;
use crate::cli::ReadIntegrityArgs;
use crate::errors::{ErrorKind, tagged_err};
use crate::generated::canonical_path;
use crate::layout::{BACKLOG_STORE, INPUTS_STORE, OWNERS_STORE};

const VERB: &str = "review run start --flow-bounds";

/// Without a first-parent diff, a clean merge would list no path at all.
/// `-m` would not do: it takes its format from `log.diffMerges`.
const SHOW_FIRST_PARENT: [&str; 2] = ["show", "--diff-merges=first-parent"];

/// A commit after the newest stamp that joined the run.
pub(super) struct FollowUp {
    pub(super) sha: String,
    pub(super) subject: String,
}

pub(super) struct FlowBounds {
    pub(super) base: String,
    /// `None` when a follow-up commit carries the run to `HEAD`.
    pub(super) head: Option<String>,
    /// Glob-escaped, so each entry matches exactly its own path.
    pub(super) scope: Vec<String>,
    /// The distinct stamps as full shas, oldest first.
    pub(super) stamps: Vec<String>,
    pub(super) follow_ups: Vec<FollowUp>,
}

/// The distinct non-empty `commit` stamps of the flow's task rows, in row order.
pub(crate) fn flow_stamps(slug: &str) -> Result<Vec<String>> {
    let path = crate::tasks::resolve_store_path(Some(slug), None)?;
    if !path.is_file() {
        return Err(invalid(format!(
            "{VERB}: flow {slug} has no task store (.claude/flows/{slug}/tasks.toml); pass --base"
        )));
    }
    let read = ReadIntegrityArgs {
        verify_integrity: false,
        strict_read: false,
    };
    let tasks = crate::tasks::load_store(&path, &read)?;
    let mut seen = BTreeSet::new();
    Ok(tasks
        .items
        .iter()
        .map(|row| row.commit.trim().to_string())
        .filter(|c| !c.is_empty() && seen.insert(c.clone()))
        .collect())
}

/// What the finished runs of one family have reviewed of a flow's stamps.
#[derive(Debug, Default)]
pub(crate) struct Coverage {
    /// The covered stamps, spelled as they were given.
    pub(crate) covered: BTreeSet<String>,
    /// Finished runs that cover nothing: those whose range cannot be told, and
    /// those finished as incomplete with a planned part left unread.
    pub(crate) uncounted_runs: Vec<String>,
}

/// Which of `stamps` the finished `family` runs in `store` cover, by
/// [`run_covers`]. A stamp naming no commit is uncovered.
pub(crate) fn coverage(
    root: &Path,
    store: &Store,
    family: Family,
    stamps: &[String],
) -> Result<Coverage> {
    let mut out = Coverage::default();
    let mut runs = finished(store, family).peekable();
    if runs.peek().is_none() {
        return Ok(out);
    }
    let mut left = resolved(root, stamps);
    for run in runs {
        match run_covers(root, store, run, &left)? {
            Some(covered) => {
                left.retain(|stamp| !covered.contains(&stamp.given));
                out.covered.extend(covered);
            }
            None => out.uncounted_runs.push(run.id.clone()),
        }
    }
    Ok(out)
}

/// A commit stamp as it was given and as the full sha it names.
struct Stamp {
    given: String,
    sha: String,
}

/// The stamps that name a commit.
fn resolved(root: &Path, stamps: &[String]) -> Vec<Stamp> {
    stamps
        .iter()
        .filter_map(|given| {
            Some(Stamp {
                given: given.clone(),
                sha: resolve_rev(root, "commit stamp", given).ok()?,
            })
        })
        .collect()
}

fn finished(store: &Store, family: Family) -> impl Iterator<Item = &Run> {
    store
        .runs
        .iter()
        .filter(move |run| run.family == family && !run.finished.is_empty())
}

/// Which of `stamps` one finished run covers, spelled as they were given. A run
/// holding `stamps` covers exactly those; any other covers the stamps between
/// its `base` and `head` whose every path its `scope` holds, flow records
/// aside. `None` for a run [`Coverage::uncounted_runs`] names.
fn run_covers(
    root: &Path,
    store: &Store,
    run: &Run,
    stamps: &[Stamp],
) -> Result<Option<BTreeSet<String>>> {
    if run.rest.contains_key("incomplete") && !read_in_full(root, store, run)? {
        return Ok(None);
    }
    let held = listed(run, "stamps");
    if !held.is_empty() {
        return Ok(Some(
            stamps
                .iter()
                .filter(|stamp| held.contains(stamp.sha.as_str()))
                .map(|stamp| stamp.given.clone())
                .collect(),
        ));
    }
    let Some((base, head)) = run_ends(root, run) else {
        return Ok(None);
    };
    let mut covered = BTreeSet::new();
    for Stamp { given, sha } in stamps {
        if is_ancestor(root, sha, &head)?
            && !is_ancestor(root, sha, &base)?
            && scope_holds(root, &run.scope, sha)?
        {
            covered.insert(given.clone());
        }
    }
    Ok(Some(covered))
}

/// The lens that looks for copies.
const DUPLICATION_LENS: &str = "duplication";
/// The lenses of a search for copies alone; the second reads its prose.
const COPIES_ONLY_LENSES: [&str; 2] = [DUPLICATION_LENS, "doc-consolidation"];

/// What one finished code review says about duplication.
pub(crate) struct DuplicationReview {
    pub(crate) run: String,
    /// The stamps the run covers, spelled as they were given; empty when its
    /// range cannot be told.
    pub(crate) covered: BTreeSet<String>,
    /// Whether the run was a search for copies and nothing else.
    pub(crate) copies_only: bool,
    /// Its duplication findings, those refuted, superseded or marked the same
    /// as another left out.
    pub(crate) findings: Vec<DuplicationFinding>,
}

pub(crate) struct DuplicationFinding {
    pub(crate) file: String,
    /// Still open and not among the run's recorded picks, so the user has not
    /// said what becomes of it.
    pub(crate) undecided: bool,
}

/// Every finished code review in `store`, in store order.
pub(crate) fn duplication_reviews(
    root: &Path,
    store: &Store,
    stamps: &[String],
) -> Result<Vec<DuplicationReview>> {
    let stamps = resolved(root, stamps);
    finished(store, Family::Code)
        .map(|run| {
            let picks = listed(run, "apply_picks");
            let findings = store
                .findings
                .iter()
                .filter(|f| f.run == run.id && f.lens == DUPLICATION_LENS)
                .filter(|f| {
                    !matches!(
                        f.status(),
                        FindingStatus::Refuted | FindingStatus::Superseded
                    ) && f.identity_links().next().is_none()
                })
                .map(|f| DuplicationFinding {
                    file: f.file.clone(),
                    undecided: f.status() == FindingStatus::Open && !picks.contains(f.id.as_str()),
                })
                .collect();
            Ok(DuplicationReview {
                run: run.id.clone(),
                covered: run_covers(root, store, run, &stamps)?.unwrap_or_default(),
                copies_only: copies_only(store, run),
                findings,
            })
        })
        .collect()
}

/// Whether the run's cells hold the duplication lens and no lens that looks for
/// anything but copies.
fn copies_only(store: &Store, run: &Run) -> bool {
    // A lens id holds no `:`, which marks a `probe:` or `check:` concern.
    let lenses: BTreeSet<&str> = store
        .cells
        .iter()
        .filter(|cell| cell.run == run.id)
        .flat_map(|cell| &cell.concerns)
        .map(String::as_str)
        .filter(|concern| !concern.contains(':'))
        .collect();
    lenses.contains(DUPLICATION_LENS) && lenses.iter().all(|lens| COPIES_ONLY_LENSES.contains(lens))
}

/// The folder directly holding the file `site` names, `.` for the repository
/// root. A trailing `:<line>` or range is no part of the path.
pub(crate) fn folder_of(site: &str) -> String {
    parent_dir(&canonical_path(instance_path(site))).to_string()
}

/// Whether the run's cells read all it planned: it has cells, each is sealed
/// and none `uncovered`, and every scope file is in a slice or waived.
fn read_in_full(root: &Path, store: &Store, run: &Run) -> Result<bool> {
    let cells: Vec<_> = store.cells.iter().filter(|c| c.run == run.id).collect();
    if cells.is_empty()
        || cells
            .iter()
            .any(|c| !c.sealed || c.status == CellStatus::Uncovered)
    {
        return Ok(false);
    }
    let Ok(head) = resolve_rev(root, "head", run.head.as_deref().unwrap_or("HEAD")) else {
        return Ok(false);
    };
    let listed = git_output(
        root,
        git(root).args(["ls-tree", "-r", "-z", "--name-only", "--full-tree", &head]),
        "git ls-tree",
    )?;
    let files = String::from_utf8_lossy(&listed)
        .split('\0')
        .filter(|path| !path.is_empty())
        .map(str::to_string)
        .collect();
    let accounted: Vec<&String> = cells
        .iter()
        .flat_map(|c| &c.slice)
        .chain(run.waivers.iter().map(|w| &w.file))
        .filter(|entry| !entry.is_empty())
        .collect();
    let accounted = PathSet::new(&accounted);
    Ok(ScopeView::new(&run.scope, files)
        .files
        .iter()
        .all(|file| accounted.matches(file)))
}

/// Whether `scope` holds every path the commit touches, flow records aside. An
/// empty scope holds them all.
fn scope_holds(root: &Path, scope: &[String], sha: &str) -> Result<bool> {
    if scope.is_empty() {
        return Ok(true);
    }
    let revs = [sha.to_string()];
    let paths = |pathspecs: &[String]| -> Result<BTreeSet<String>> {
        let commits = touched(root, &SHOW_FIRST_PARENT, &revs, pathspecs)?;
        Ok(commits.into_iter().flat_map(|c| c.files).collect())
    };
    let held = paths(&scope_pathspecs(scope))?;
    Ok(paths(&[])?
        .iter()
        .all(|path| held.contains(path) || any_flow_record(path)))
}

/// The strings of the run's open list field `key`, empty when it has none.
fn listed<'a>(run: &'a Run, key: &str) -> BTreeSet<&'a str> {
    run.rest
        .get(key)
        .and_then(toml::Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(toml::Value::as_str)
        .collect()
}

/// The run's recorded `base` and `head`, when both still name commits.
fn run_ends(root: &Path, run: &Run) -> Option<(String, String)> {
    let head = resolve_rev(root, "head", run.head.as_deref()?).ok()?;
    let base = resolve_rev(root, "base", &run.base).ok()?;
    Some((base, head))
}

/// The bounds of a run over the stamps `covered` does not hold, refused when
/// it holds them all. A covered stamp is never read as a follow-up.
pub(super) fn compute(
    root: &Path,
    slug: &str,
    stamps: &[String],
    covered: &BTreeSet<String>,
) -> Result<FlowBounds> {
    if stamps.is_empty() {
        return Err(invalid(format!(
            "{VERB}: no task row of flow {slug} carries a commit stamp; pass --base and --head"
        )));
    }
    let (reviewed, left): (Vec<&String>, Vec<&String>) =
        stamps.iter().partition(|stamp| covered.contains(*stamp));
    if left.is_empty() {
        return Err(invalid(format!(
            "{VERB} --unreviewed: nothing is left to review; finished runs of this family cover \
             every commit stamp of flow {slug}. Drop --unreviewed to review the whole flow again"
        )));
    }
    let reviewed: BTreeSet<String> = reviewed
        .into_iter()
        .map(|stamp| resolve_rev(root, "commit stamp", stamp))
        .collect::<Result<_>>()?;
    let stamps = oldest_first(root, left)?;
    let newest = stamps.last().expect("at least one stamp").clone();
    let base = first_parent(root, &stamps[0])?;

    let stamped = touched(root, &SHOW_FIRST_PARENT, &stamps, &[])?;
    let stamped_files: BTreeSet<String> = stamped.into_iter().flat_map(|c| c.files).collect();
    let later = touched(root, &["log"], &[format!("{newest}..HEAD")], &[])?;
    let follow: Vec<Touched> = later
        .into_iter()
        .filter(|c| !reviewed.contains(&c.sha))
        .filter(|c| c.files.iter().any(|f| stamped_files.contains(f)))
        .filter(|c| c.files.iter().any(|f| !flow_record(slug, f)))
        .collect();

    let mut files = stamped_files;
    files.extend(follow.iter().flat_map(|c| c.files.iter().cloned()));
    let head = follow.is_empty().then_some(newest);
    // `git log` lists newest first; the run names them in commit order.
    let follow_ups = follow
        .into_iter()
        .rev()
        .map(|c| FollowUp {
            sha: c.sha,
            subject: c.subject,
        })
        .collect();
    Ok(FlowBounds {
        base,
        head,
        scope: files.iter().map(|f| glob_literal(f)).collect(),
        stamps,
        follow_ups,
    })
}

/// Where the flow's work began: the first parent of its oldest stamp, whatever
/// earlier runs reviewed. `None` where [`compute`] would refuse the stamps,
/// since a finder's assignment must never fail over it.
pub(super) fn flow_base(root: &Path, slug: &str) -> Option<String> {
    let stamps = oldest_first(root, &flow_stamps(slug).ok()?).ok()?;
    first_parent(root, stamps.first()?).ok()
}

/// The distinct commits `stamps` name as full shas, oldest first.
fn oldest_first<'a>(
    root: &Path,
    stamps: impl IntoIterator<Item = &'a String>,
) -> Result<Vec<String>> {
    let mut shas: Vec<String> = Vec::new();
    for stamp in stamps {
        let sha = resolve_rev(root, "commit stamp", stamp)?;
        if !shas.contains(&sha) {
            shas.push(sha);
        }
    }
    order_on_one_line(root, shas)
}

fn first_parent(root: &Path, oldest: &str) -> Result<String> {
    resolve_rev(root, "base", &format!("{oldest}^")).map_err(|_| {
        invalid(format!(
            "{VERB}: the oldest stamp {oldest} has no parent to measure from; pass --base"
        ))
    })
}

/// `shas` oldest first, refused when any two lie on different ancestry lines.
fn order_on_one_line(root: &Path, shas: Vec<String>) -> Result<Vec<String>> {
    let mut ranked = Vec::with_capacity(shas.len());
    for (i, sha) in shas.iter().enumerate() {
        let mut ancestors = 0usize;
        for (j, other) in shas.iter().enumerate() {
            if i == j {
                continue;
            }
            if is_ancestor(root, other, sha)? {
                ancestors += 1;
            } else if j > i && !is_ancestor(root, sha, other)? {
                return Err(invalid(format!(
                    "{VERB}: the commit stamps {sha} and {other} are not on one ancestry line; \
                     ask the user which range to review and pass --base and --head"
                )));
            }
        }
        ranked.push((ancestors, sha.clone()));
    }
    ranked.sort();
    Ok(ranked.into_iter().map(|(_, sha)| sha).collect())
}

/// `merge-base --is-ancestor` exits 1 for "no" and higher for an error.
pub(super) fn is_ancestor(root: &Path, ancestor: &str, descendant: &str) -> Result<bool> {
    let out = git(root)
        .args(["merge-base", "--is-ancestor", ancestor, descendant])
        .output()
        .map_err(|e| {
            tagged_err(
                ErrorKind::Other,
                Some(root.to_path_buf()),
                format!("git merge-base: {e}"),
            )
        })?;
    match out.status.code() {
        Some(0) => Ok(true),
        Some(1) => Ok(false),
        _ => Err(tagged_err(
            ErrorKind::Other,
            Some(root.to_path_buf()),
            format!(
                "git merge-base --is-ancestor failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ),
        )),
    }
}

struct Touched {
    sha: String,
    subject: String,
    files: Vec<String>,
}

/// The commits `git <verb> <revs>` names, each with the paths it touches that
/// `pathspecs` match, all of them when it is empty; renames are split so both
/// sides count.
fn touched(
    root: &Path,
    verb: &[&str],
    revs: &[String],
    pathspecs: &[String],
) -> Result<Vec<Touched>> {
    let out = git_output(
        root,
        git(root)
            .args(["-c", "core.quotePath=false"])
            .args(verb)
            // `log.showSignature` would print each signature ahead of its
            // commit's `%x01`, among the files of the commit before.
            .args(["--no-renames", "--no-show-signature", "--name-only"])
            .arg("--format=%x01%H%x02%s")
            .args(revs)
            .arg("--")
            .args(pathspecs),
        &format!("git {}", verb.join(" ")),
    )?;
    Ok(String::from_utf8_lossy(&out)
        .split('\u{1}')
        .filter(|chunk| !chunk.trim().is_empty())
        .map(|chunk| {
            let mut lines = chunk.lines();
            let header = lines.next().unwrap_or_default();
            let (sha, subject) = header.split_once('\u{2}').unwrap_or((header, ""));
            Touched {
                sha: sha.trim().to_string(),
                subject: subject.to_string(),
                files: lines
                    .map(str::trim_end)
                    .filter(|l| !l.is_empty())
                    .map(str::to_string)
                    .collect(),
            }
        })
        .collect())
}

/// The flow's own stores and records, which alone never carry a run to `HEAD`.
fn flow_record(slug: &str, path: &str) -> bool {
    shared_record(path)
        || path.starts_with(&format!(".claude/flows/{slug}/"))
        || path.starts_with(&format!("docs/flows/{slug}/"))
}

/// The stores and records of every flow, whose slug [`coverage`] is not given.
fn any_flow_record(path: &str) -> bool {
    shared_record(path) || path.starts_with(".claude/flows/") || path.starts_with("docs/flows/")
}

/// The stores all flows of the repository write to.
fn shared_record(path: &str) -> bool {
    [BACKLOG_STORE, INPUTS_STORE, OWNERS_STORE]
        .iter()
        .any(|store| path.starts_with(store))
}

/// `path` as a glob matching only itself: scope entries are read as git
/// `:(glob)` pathspecs, where a `[slug]` route directory would be a class.
fn glob_literal(path: &str) -> String {
    let mut out = String::with_capacity(path.len());
    for ch in path.chars() {
        match ch {
            '[' | '*' | '?' => {
                out.push('[');
                out.push(ch);
                out.push(']');
            }
            _ => out.push(ch),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{git as run_git, git_available, write};

    fn commit(root: &Path, files: &[&str], message: &str) -> String {
        for f in files {
            let body = format!("{message}\n");
            write(root, f, body.as_bytes());
        }
        run_git(root, &["add", "-A"]);
        run_git(root, &["commit", "-q", "-m", message]);
        let out = crate::test_support::git_command(root)
            .args(["rev-parse", "HEAD"])
            .output()
            .unwrap();
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    fn repo() -> tempfile::TempDir {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        run_git(root, &["init", "-q", "."]);
        run_git(root, &["config", "user.email", "t@example.com"]);
        run_git(root, &["config", "user.name", "t"]);
        run_git(root, &["config", "commit.gpgsign", "false"]);
        commit(root, &["README.md"], "init");
        tmp
    }

    #[test]
    fn flow_bounds_follow_up_commit_extends_head_to_head() {
        if !git_available() {
            return;
        }
        let tmp = repo();
        let root = tmp.path();
        let first = commit(root, &["src/a.rs"], "work one");
        let before_first = resolve_rev(root, "base", &format!("{first}^")).unwrap();
        let second = commit(root, &["src/b.rs", "src/[slug]/page.svelte"], "work two");
        commit(root, &["other/c.rs"], "unrelated");
        let records = commit(
            root,
            &["src/a.rs", ".claude/flows/f/tasks.toml"],
            "records and a stamped file",
        );
        let only_records = commit(root, &["docs/flows/f/notes/run/x.md"], "notes");
        let fix = commit(root, &["src/b.rs", "src/d.rs"], "follow-up fix");

        let bounds = compute(
            root,
            "f",
            &[second.clone(), first.clone()],
            &BTreeSet::new(),
        )
        .unwrap();
        assert_eq!(bounds.base, before_first);
        assert_eq!(bounds.head, None, "a follow-up commit carries head to HEAD");
        assert_eq!(bounds.stamps, vec![first, second]);
        let follow: Vec<&str> = bounds.follow_ups.iter().map(|f| f.sha.as_str()).collect();
        assert_eq!(follow, vec![records.as_str(), fix.as_str()]);
        assert!(!follow.contains(&only_records.as_str()));
        assert_eq!(bounds.follow_ups[1].subject, "follow-up fix");
        assert!(bounds.scope.contains(&"src/d.rs".to_string()));
        assert!(
            bounds
                .scope
                .contains(&"src/[[]slug]/page.svelte".to_string())
        );
        assert!(!bounds.scope.contains(&"other/c.rs".to_string()));
    }

    #[test]
    fn flow_bounds_head_stays_at_the_newest_stamp_without_follow_ups() {
        if !git_available() {
            return;
        }
        let tmp = repo();
        let root = tmp.path();
        let one = commit(root, &["src/a.rs"], "work one");
        commit(root, &[".claude/flows/f/tasks.toml"], "records");
        commit(root, &["other/c.rs"], "unrelated");
        let bounds = compute(root, "f", std::slice::from_ref(&one), &BTreeSet::new()).unwrap();
        assert_eq!(bounds.head.as_deref(), Some(one.as_str()));
        assert!(bounds.follow_ups.is_empty());
        assert_eq!(bounds.scope, vec!["src/a.rs".to_string()]);
    }

    #[test]
    fn flow_bounds_head_ignores_a_later_commit_of_a_shared_store() {
        if !git_available() {
            return;
        }
        for store in [
            ".claude/backlog.toml",
            ".claude/inputs.toml",
            ".claude/owners.toml",
        ] {
            let tmp = repo();
            let root = tmp.path();
            let work = commit(root, &["src/a.rs", store], "work");
            commit(root, &[store], "records");
            let bounds = compute(root, "f", std::slice::from_ref(&work), &BTreeSet::new()).unwrap();
            assert_eq!(bounds.head.as_deref(), Some(work.as_str()), "{store}");
            assert!(bounds.follow_ups.is_empty(), "{store}");
        }
    }

    #[test]
    fn flow_bounds_refuses_stamps_off_one_ancestry_line() {
        if !git_available() {
            return;
        }
        let tmp = repo();
        let root = tmp.path();
        run_git(root, &["checkout", "-q", "-b", "side"]);
        let side = commit(root, &["src/side.rs"], "side");
        run_git(root, &["checkout", "-q", "-"]);
        let main = commit(root, &["src/main.rs"], "main");
        let err = compute(root, "f", &[side, main], &BTreeSet::new())
            .err()
            .expect("refused");
        assert!(format!("{err:#}").contains("not on one ancestry line"));
    }

    #[test]
    fn flow_bounds_refuses_a_flow_without_stamps() {
        let err = compute(Path::new("."), "f", &[], &BTreeSet::new())
            .err()
            .expect("refused");
        assert!(format!("{err:#}").contains("carries a commit stamp"));
    }
}
