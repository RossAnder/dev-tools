//! The one place the harness's store, run-dir, command and lens-dir names live.
//! Every other module reads them from here, so a rename edits this file alone.
//!
//! It also owns the repo-level layout stamp. A repository whose flow stores
//! predate the stamp is refused at every store access until `cargo xtask
//! migrate` has rewritten it; a repository with no flow data at all is stamped
//! when tomlctl creates its first store.

use std::collections::HashSet;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::{Mutex, OnceLock};

use anyhow::{Context, Result};

use crate::errors::{ErrorKind, tagged_err};
use crate::integrity::SIDECAR_SUFFIX;

/// The directory holding each flow's stores, relative to the repository root.
pub const FLOWS_DIR: &str = ".claude/flows";
/// The directory holding each flow's documents, relative to the repository root.
pub const DOCS_FLOWS_DIR: &str = "docs/flows";
/// Basename of the file under `.claude/flows/<slug>/` that says what the flow
/// is and its status.
pub const CONTEXT_FILE: &str = "context.toml";
/// Basename of the per-flow task store under `.claude/flows/<slug>/`.
pub const TASKS_FILE: &str = "tasks.toml";
/// Basename of the per-flow plan store under `.claude/flows/<slug>/`.
pub const PLAN_FILE: &str = "plan.toml";
/// Basename of the per-flow agent records under `.claude/flows/<slug>/`.
pub const AGENTS_FILE: &str = "agents.toml";
/// Basename of a flow's brief under `docs/flows/<slug>/`.
pub const BRIEF_FILE: &str = "brief.md";
/// Basename of the per-flow review store under `.claude/flows/<slug>/`.
pub const REVIEW_STORE_FILE: &str = "review.toml";
/// Directory under `.claude/` holding the flow-less `<scope>.toml` review stores.
pub const REVIEW_SCOPE_DIR: &str = "review";
/// Repo-root directory holding each review store's run artifacts.
pub const REVIEW_RUNS_DIR: &str = ".review-runs";
/// Repo-root directory holding implement run artifacts.
pub const IMPLEMENT_RUNS_DIR: &str = ".implement-runs";
/// The `[[runs]].command` values a review store records.
pub const REVIEW_COMMANDS: [&str; 3] = ["review", "optimise", "review-plan"];
/// Directory name of the lens catalogue skill.
pub const LENS_SKILL_DIR: &str = "review-lenses";
/// Directory name of the review agents' shared method skill.
pub const METHOD_SKILL_DIR: &str = "review-method";

/// The layout stamp, relative to the repository root.
pub const LAYOUT_STAMP: &str = ".claude/layout.toml";
/// The layout version this tomlctl reads and writes.
pub const LAYOUT_VERSION: i64 = 1;
/// The stamp's whole content.
pub const LAYOUT_STAMP_CONTENT: &str = "version = 1\n";
/// The refusal every store access in an unmigrated repository gets, before
/// [`RUN_MIGRATION`].
pub const UNMIGRATED_MESSAGE: &str = "holds flow stores but no .claude/layout.toml stamp, so \
     tomlctl will not read or write them";
/// The clause every refusal of an unmigrated repository or store shape ends
/// with: what to run.
pub const RUN_MIGRATION: &str = "run `cargo xtask migrate <folder>` over a folder holding this \
     repository, then again with --apply";

/// The backlog, relative to the repository root.
pub(crate) const BACKLOG_STORE: &str = ".claude/backlog.toml";
/// The user-input store, relative to the repository root.
pub const INPUTS_STORE: &str = ".claude/inputs.toml";
/// The owner record, relative to the repository root.
pub(crate) const OWNERS_STORE: &str = ".claude/owners.toml";
/// The registry of flows, relative to the repository root.
pub const REGISTRY_STORE: &str = ".claude/active-flow.toml";
/// The project's Claude Code settings file, relative to the repository root.
pub const SETTINGS_FILE: &str = ".claude/settings.json";
/// Every store that is a single file directly under `.claude/`.
pub const REPO_STORES: [&str; 4] = [BACKLOG_STORE, INPUTS_STORE, OWNERS_STORE, REGISTRY_STORE];

/// The name under `.claude/` of one of [`REPO_STORES`] or of [`FLOWS_DIR`].
pub fn store_name(store: &str) -> &str {
    store.strip_prefix(".claude/").unwrap_or(store)
}

/// [`FLOWS_DIR`] under `root`.
pub fn flows_dir(root: &Path) -> PathBuf {
    root.join(FLOWS_DIR)
}

/// The directory of flow `slug`'s stores under `root`. Joins `slug` unchecked,
/// so a caller holding one from outside validates it first.
pub fn flow_dir(root: &Path, slug: &str) -> PathBuf {
    flows_dir(root).join(slug)
}

/// The directory of flow `slug`'s stores, repo-relative with no trailing
/// slash. Holds `slug` unchecked, as [`flow_dir`] does.
pub fn flow_rel(slug: &str) -> String {
    format!("{FLOWS_DIR}/{slug}")
}

/// The directory of the flow-less review stores, repo-relative with no
/// trailing slash.
pub fn review_scope_rel() -> String {
    format!(".claude/{REVIEW_SCOPE_DIR}")
}

/// [`review_scope_rel`] under `root`.
pub fn review_scope_dir(root: &Path) -> PathBuf {
    root.join(review_scope_rel())
}

/// [`DOCS_FLOWS_DIR`] under `root`.
pub fn docs_flows_dir(root: &Path) -> PathBuf {
    root.join(DOCS_FLOWS_DIR)
}

/// The directory of flow `slug`'s documents under `root`. Joins `slug`
/// unchecked, as [`flow_dir`] does.
pub fn flow_docs_dir(root: &Path, slug: &str) -> PathBuf {
    docs_flows_dir(root).join(slug)
}

/// The repository root `path` names flow data in: the parent of the nearest
/// `.claude` ancestor, when `path` lies under `<root>/.claude/flows/`,
/// `<root>/.claude/<REVIEW_SCOPE_DIR>/` or is one of [`REPO_STORES`] or
/// their sidecars. `None` for every other path, config files included.
pub(crate) fn flow_data_root(path: &Path) -> Option<PathBuf> {
    let path = std::path::absolute(path).ok()?;
    let components: Vec<Component<'_>> = path.components().collect();
    let at = components
        .iter()
        .rposition(|c| c.as_os_str() == ".claude")?;
    let rest = &components[at + 1..];
    let first = rest.first()?.as_os_str().to_str()?;
    let names = match rest.len() {
        1 => REPO_STORES
            .into_iter()
            .map(store_name)
            .any(|f| first == f || first.strip_suffix(SIDECAR_SUFFIX) == Some(f)),
        _ => first == store_name(FLOWS_DIR) || first == REVIEW_SCOPE_DIR,
    };
    if !names {
        return None;
    }
    Some(components[..at].iter().collect())
}

/// Whether `root` holds any flow data on disk: a file inside a flow directory
/// or the scope review directory, or one of [`REPO_STORES`]. An empty
/// directory is not flow data, so a verb that makes a flow directory before
/// its first store still lands in a repository that gets stamped.
pub fn holds_flow_data(root: &Path) -> bool {
    if REPO_STORES.iter().any(|store| root.join(store).is_file()) {
        return true;
    }
    if dir_holds_file(&review_scope_dir(root)) {
        return true;
    }
    let Ok(flows) = fs::read_dir(flows_dir(root)) else {
        return false;
    };
    flows.filter_map(Result::ok).any(|entry| {
        let path = entry.path();
        path.is_file() || dir_holds_file(&path)
    })
}

fn dir_holds_file(dir: &Path) -> bool {
    fs::read_dir(dir).is_ok_and(|entries| {
        entries
            .filter_map(Result::ok)
            .any(|entry| entry.path().is_file())
    })
}

/// Whether `root`'s stamp exists and holds [`LAYOUT_VERSION`].
fn stamp_current(root: &Path) -> bool {
    let Ok(text) = fs::read_to_string(root.join(LAYOUT_STAMP)) else {
        return false;
    };
    toml::from_str::<toml::Table>(&text)
        .ok()
        .and_then(|t| t.get("version").and_then(toml::Value::as_integer))
        == Some(LAYOUT_VERSION)
}

/// Roots already seen stamped in this process. Only that verdict is cached: a
/// long-lived library caller must see a migration or a first store land.
fn stamped_roots() -> &'static Mutex<HashSet<PathBuf>> {
    static STAMPED: OnceLock<Mutex<HashSet<PathBuf>>> = OnceLock::new();
    STAMPED.get_or_init(|| Mutex::new(HashSet::new()))
}

fn cached_stamped(root: &Path) -> bool {
    stamped_roots()
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .contains(root)
}

fn remember_stamped(root: &Path) {
    stamped_roots()
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .insert(root.to_path_buf());
}

fn is_stamped(root: &Path) -> bool {
    if cached_stamped(root) {
        return true;
    }
    let current = stamp_current(root);
    if current {
        remember_stamped(root);
    }
    current
}

/// Ok when `root` carries a current layout stamp, or holds no flow data;
/// otherwise the refusal naming `cargo xtask migrate`.
pub fn require_migrated(root: &Path) -> Result<()> {
    if is_stamped(root) || !holds_flow_data(root) {
        return Ok(());
    }
    Err(tagged_err(
        ErrorKind::Validation,
        Some(root.join(LAYOUT_STAMP)),
        format!("{} {UNMIGRATED_MESSAGE}; {RUN_MIGRATION}", root.display()),
    ))
}

/// [`require_migrated`] for the repository `path` lies in, when `path` names
/// flow data. Any other path is never refused.
pub(crate) fn check_store_path(path: &Path) -> Result<()> {
    match flow_data_root(path) {
        Some(root) => require_migrated(&root),
        None => Ok(()),
    }
}

/// Before a store write at `path`: stamps the repository when `path` names
/// flow data and the repository has no stamp and holds no flow data yet.
/// Never refuses, so a writer below [`check_store_path`] stays usable on an
/// unmigrated repository, and never replaces a stamp already there.
pub(crate) fn stamp_if_fresh(path: &Path) -> Result<()> {
    let Some(root) = flow_data_root(path) else {
        return Ok(());
    };
    let stamp = root.join(LAYOUT_STAMP);
    if is_stamped(&root) || stamp.exists() || holds_flow_data(&root) {
        return Ok(());
    }
    fs::create_dir_all(root.join(".claude"))
        .with_context(|| format!("creating {}", root.join(".claude").display()))?;
    crate::io::atomic_write(&stamp, LAYOUT_STAMP_CONTENT.as_bytes())?;
    remember_stamped(&root);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn put(root: &Path, rel: &str) {
        let path = root.join(rel);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, "").unwrap();
    }

    #[test]
    fn flow_data_root_names_stores_and_never_config() {
        let root = std::path::absolute("r").unwrap();
        let found = Some(root.clone());
        let named = |rel: &str| flow_data_root(&root.join(rel));
        assert_eq!(named(".claude/flows/a/tasks.toml"), found);
        assert_eq!(named(".claude/review/s.toml"), found);
        assert_eq!(named(".claude/backlog.toml"), found);
        assert_eq!(named(".claude/inputs.toml.sha256"), found);
        assert_eq!(named(".claude/owners.toml"), found);
        assert_eq!(named(".claude/active-flow.toml"), found);
        assert_eq!(named(".claude/gates.toml"), None);
        assert_eq!(named(".claude/generated.toml"), None);
        assert_eq!(named(".claude/review-lenses/config.toml"), None);
        assert_eq!(named(".claude/settings.json"), None);
        assert_eq!(named(".claude/layout.toml"), None);
        assert_eq!(named("docs/flows/a/brief.md"), None);
    }

    #[test]
    fn a_repo_with_flow_data_and_no_stamp_is_refused() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        put(root, ".claude/flows/a/tasks.toml");
        let err = require_migrated(root).unwrap_err();
        assert!(
            format!("{err:#}").contains("cargo xtask migrate"),
            "{err:#}"
        );
        fs::write(root.join(LAYOUT_STAMP), LAYOUT_STAMP_CONTENT).unwrap();
        require_migrated(root).unwrap();
    }

    #[test]
    fn a_first_store_in_an_empty_flow_directory_stamps_the_repo() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        fs::create_dir_all(root.join(".claude/flows/a")).unwrap();
        require_migrated(root).unwrap();
        stamp_if_fresh(&root.join(".claude/flows/a/context.toml")).unwrap();
        assert_eq!(
            fs::read_to_string(root.join(LAYOUT_STAMP)).unwrap(),
            LAYOUT_STAMP_CONTENT
        );
    }

    #[test]
    fn a_write_never_stamps_a_repo_holding_flow_data() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        put(root, ".claude/inputs.toml");
        stamp_if_fresh(&root.join(".claude/backlog.toml")).unwrap();
        assert!(!root.join(LAYOUT_STAMP).exists());
    }

    #[test]
    fn a_stamp_of_another_version_is_refused() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        put(root, ".claude/backlog.toml");
        fs::write(root.join(LAYOUT_STAMP), "version = 2\n").unwrap();
        assert!(require_migrated(root).is_err());
    }
}
