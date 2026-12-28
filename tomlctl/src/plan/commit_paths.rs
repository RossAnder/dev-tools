//! `plan emit commit-paths`: the paths one of the drain's two commits stages,
//! from a `git status` read of its own that skips no directory. `--for work`
//! takes the changed files a milestone's rows own, wherever they live, a folder
//! entry owning every file beneath it, split into what `git add` and the commit
//! pathspec each accept; `--for flow` takes the flow's stores, its
//! run notes, the backlog, inputs and owner stores, the review stores the milestone's
//! finding links name and, once the flow is closed, the flow registry, less the
//! work list. Neither list splits a store from its sidecar when both changed.
//! Both list the paths the ignore rules hide, which a plain status read never
//! shows, so they are not silently left out of a commit. A clone in local
//! tracking mode has no flow-store commit, so `--for flow` there lists nothing
//! and says so.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::Result;
use serde_json::{Value as JsonValue, json};

use super::claims::{self, Claims, FlowPaths};
use super::emit::load_milestone_store;
use super::worktree::{Presence, git_status, ignore_rules, presence, status_entries};
use crate::cli::PlanEmitCommitPathsArgs;
use crate::errors::{ErrorKind, tagged_err};
use crate::flow::schema::{STATUS_COMPLETE, status_of};
use crate::flow::tracking::{self, Mode};
use crate::generated::canonical_path;
use crate::integrity::{SIDECAR_SUFFIX, sidecar_name};
use crate::io::repo_or_cwd_root;
use crate::layout::{CONTEXT_FILE, REGISTRY_STORE};
use crate::output::print_json_line;
use crate::tasks::schema::{Store, normal_path};

const IGNORED_CODE: &str = "!!";
const UNTRACKED_CODE: &str = "??";

/// The `--for` vocabulary, shared by validation and the capabilities report.
pub(crate) const COMMIT_KINDS: &[&str] = &["work", "flow"];

pub(super) fn run(args: PlanEmitCommitPathsArgs) -> Result<()> {
    let PlanEmitCommitPathsArgs {
        target,
        milestone,
        for_commit,
        integrity,
    } = args;
    let slug = target.slug.as_str();
    if !COMMIT_KINDS.contains(&for_commit.as_str()) {
        return Err(tagged_err(
            ErrorKind::Validation,
            None,
            format!(
                "`--for {for_commit}` is not one of {}",
                COMMIT_KINDS.join(", ")
            ),
        ));
    }
    let tasks = load_milestone_store(slug, &milestone, integrity.verify_integrity)?;
    let root = repo_or_cwd_root()?;
    let status = git_status(&root, &[], &[])?;
    let changed: BTreeMap<String, &str> = status_entries(&status)
        .map(|(code, path)| (path.to_string(), code))
        .collect();
    let work = Work::of(&tasks, &milestone, &changed);

    let report = if for_commit == "work" {
        let hidden = work_ignored(&root, &work)?;
        let hidden_paths: BTreeSet<&str> = hidden.iter().map(|(path, _)| path.as_str()).collect();
        let unmatched: Vec<&String> = work
            .unmatched
            .iter()
            .filter(|file| !hidden_paths.contains(file.as_str()))
            .collect();
        let split = Split::of(&work.paths, &presence(&status));
        json!({
            "stage": split.stage,
            "paths": split.paths,
            "gone": split.gone,
            "ignored": ignored_json(&hidden),
            "unmatched": unmatched,
            "untracked_by_folder": work.untracked_by_folder,
        })
    } else if tracking::mode(&root) == Mode::Local {
        // Local mode keeps the flow's stores out of git, so there is no
        // flow-store commit to stage.
        json!({ "paths": [], "ignored": [], "mode": Mode::Local.as_str() })
    } else {
        let scope = flow_scope(&tasks, &root, &FlowPaths::new(slug), &milestone)?;
        // Once the milestone is committed the work commit has landed, so a pair
        // that still reads changed was written after it.
        let landed = tasks.milestone_committed(&milestone);
        let rewritten = |path: &str| landed && changed.contains_key(&other_half(path));
        let paths: Vec<&String> = changed
            .keys()
            .filter(|path| scope.claims.holds(path))
            .filter(|path| !work.paths.contains(path) || rewritten(path))
            .collect();
        let hidden = flow_ignored(&root, &scope)?;
        json!({ "paths": paths, "ignored": ignored_json(&hidden) })
    };
    print_json_line(&report)
}

/// The `ignored` lists of `--for work` then `--for flow`, each `(path, rule)`
/// with the rule as `<source>:<line>:<pattern>`; a path in both appears once.
pub(super) fn ignored(
    slug: &str,
    tasks: &Store,
    milestone: &str,
    root: &Path,
) -> Result<Vec<(String, String)>> {
    let status = git_status(root, &[], &[])?;
    let changed: BTreeMap<String, &str> = status_entries(&status)
        .map(|(code, path)| (path.to_string(), code))
        .collect();
    let work = Work::of(tasks, milestone, &changed);
    let mut hidden = work_ignored(root, &work)?;
    let scope = flow_scope(tasks, root, &FlowPaths::new(slug), milestone)?;
    for entry in flow_ignored(root, &scope)? {
        if !hidden.iter().any(|(path, _)| *path == entry.0) {
            hidden.push(entry);
        }
    }
    Ok(hidden)
}

fn work_ignored(root: &Path, work: &Work) -> Result<Vec<(String, String)>> {
    ignore_rules(root, &work.unmatched)
}

fn flow_ignored(root: &Path, scope: &FlowCommit) -> Result<Vec<(String, String)>> {
    let status = git_status(root, &["--ignored=matching"], &scope.paths)?;
    let hidden_paths: Vec<String> = status_entries(&status)
        .filter(|(code, _)| *code == IGNORED_CODE)
        .map(|(_, path)| path.to_string())
        .collect();
    ignore_rules(root, &hidden_paths)
}

/// The store a sidecar belongs to, or the sidecar of any other path.
fn other_half(path: &str) -> String {
    path.strip_suffix(SIDECAR_SUFFIX)
        .map_or_else(|| sidecar_name(path), str::to_string)
}

/// The changed paths, in git's spelling, that a row of the milestone owns
/// through its `files`, each with its changed other half; the row files,
/// normalised, that own none of them; and the untracked paths that only a
/// folder entry owns, which the caller looks at before staging.
struct Work {
    paths: Vec<String>,
    unmatched: Vec<String>,
    untracked_by_folder: Vec<String>,
}

impl Work {
    fn of(tasks: &Store, milestone: &str, changed: &BTreeMap<String, &str>) -> Self {
        let entries: Vec<(u32, String)> = tasks
            .items
            .iter()
            .filter(|row| row.milestone == milestone)
            .flat_map(|row| row.files.iter().map(|file| (row.id, normal_path(file))))
            .filter(|(_, file)| !file.is_empty())
            .collect();
        let exact: BTreeSet<String> = entries
            .iter()
            .map(|(_, file)| canonical_path(file))
            .collect();
        let files: BTreeSet<String> = entries.iter().map(|(_, file)| file.clone()).collect();
        let claims = Claims::new(entries, Vec::<String>::new());
        let owned: BTreeSet<String> = changed
            .keys()
            .filter(|path| claims.holds(path))
            .cloned()
            .collect();
        let hit = claims.hit_entries(&owned);
        let unmatched = files
            .into_iter()
            .filter(|file| !hit.contains(file))
            .collect();
        let untracked_by_folder = owned
            .iter()
            .filter(|path| changed.get(*path) == Some(&UNTRACKED_CODE))
            .filter(|path| !exact.contains(&canonical_path(path)))
            .cloned()
            .collect();
        let halves: Vec<String> = owned
            .iter()
            .map(|path| other_half(path))
            .filter(|half| changed.contains_key(half))
            .collect();
        let paths: BTreeSet<String> = owned.into_iter().chain(halves).collect();
        Self {
            paths: paths.into_iter().collect(),
            unmatched,
            untracked_by_folder,
        }
    }
}

/// The work paths split by what git accepts of each. `stage` is what
/// `git add` takes: on disk, or held by the index while gone from disk, whose
/// entry the add removes. `paths` is the commit pathspec, each in the index or
/// `HEAD` once `stage` is added; a staged deletion is there, through `HEAD`.
/// `gone` is on neither disk nor `HEAD`, such as a file made and deleted again
/// in the milestone, which the commit pathspec would refuse.
struct Split {
    stage: Vec<String>,
    paths: Vec<String>,
    gone: Vec<String>,
}

impl Split {
    fn of(work: &[String], seen: &BTreeMap<String, Presence>) -> Self {
        let mut split = Self {
            stage: Vec::new(),
            paths: Vec::new(),
            gone: Vec::new(),
        };
        for path in work {
            let at = seen.get(path).copied().unwrap_or_default();
            if at.worktree || at.index {
                split.stage.push(path.clone());
            }
            if at.worktree || at.head {
                split.paths.push(path.clone());
            } else {
                split.gone.push(path.clone());
            }
        }
        split
    }
}

/// What the flow-store commit holds, each store with its sidecar, as claims
/// and as the paths a status read is narrowed to.
struct FlowCommit {
    claims: Claims,
    paths: Vec<String>,
}

/// Whether the flow's `context.toml` reads complete. A flow without one is open.
fn flow_closed(root: &Path, flow: &FlowPaths) -> Result<bool> {
    let context = root.join(&flow.store_dir).join(CONTEXT_FILE);
    if !context.is_file() {
        return Ok(false);
    }
    Ok(status_of(&context)? == STATUS_COMPLETE)
}

/// A store inside the flow's store directory is already held by it, so only
/// one outside it is named on its own. The registry is shared by every flow: a
/// change to it belongs to this one only once closing has deregistered it.
fn flow_scope(tasks: &Store, root: &Path, flow: &FlowPaths, milestone: &str) -> Result<FlowCommit> {
    let closed = flow_closed(root, flow)?;
    let registry_paths = [sidecar_name(REGISTRY_STORE), REGISTRY_STORE.to_string()];
    let dirs = [flow.store_dir.as_str(), flow.run_notes_dir.as_str()];
    let refs = tasks.milestone_refs(milestone);
    let review_stores = tasks
        .finding_links
        .iter()
        .filter(|link| refs.contains(link.r#ref.as_str()))
        .map(|link| normal_path(&link.store))
        .filter(|store| !store.is_empty())
        .flat_map(|store| [sidecar_name(&store), store]);
    let files: BTreeSet<String> = flow
        .exempt_stores
        .iter()
        .filter(|store| closed || !registry_paths.contains(store))
        .cloned()
        .chain(review_stores)
        .filter(|store| !claims::owns(&flow.store_dir, store))
        .collect();
    let paths = dirs
        .iter()
        .map(|dir| dir.trim_end_matches('/').to_string())
        .chain(files.iter().cloned())
        .collect();
    let claims = Claims::new(dirs.map(|dir| (0, dir.to_string())), files);
    Ok(FlowCommit { claims, paths })
}

fn ignored_json(hidden: &[(String, String)]) -> JsonValue {
    hidden
        .iter()
        .map(|(path, rule)| json!({ "path": path, "rule": rule }))
        .collect()
}
