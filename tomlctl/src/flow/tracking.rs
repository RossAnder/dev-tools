//! `flow tracking` and the tracking mode every other verb reads.
//!
//! Whether a clone keeps its flow and tomlctl stores in git is recorded once
//! per clone, in the git config key `tomlctl.flowStores` (`tracked` or
//! `local`). A clone with no such key falls back to the legacy project key
//! `tomlctl.flowStoresTracked = true` in `.claude/settings.json`, which reads
//! as tracked; anything else is unset. Local mode hides the stores through a
//! marked block in the common git dir's `info/exclude`, so no tracked file
//! changes and a linked worktree shares the block. The write that creates a
//! store refreshes a local clone's block, since the patterns grow over time.
//!
//! The module also owns the two directories tomlctl creates for its own
//! bookkeeping, the runs root and the lock directory: each gets a
//! `.gitignore` holding `*` whenever it is made or used without one.

use std::fs;
use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use anyhow::{Context, Result};
use serde_json::{Value as JsonValue, json};

use crate::cli::TrackingSet;
use crate::errors::{ErrorKind, tagged_arg_err, tagged_err};
use crate::git_stdin::output_with_input;
use crate::io::repo_or_cwd_root;
use crate::output::{print_json, print_json_compact};

/// The git config key holding a clone's mode.
const CONFIG_KEY: &str = "tomlctl.flowStores";

/// The runs root's name under the repository root.
pub(crate) const RUNS_DIR: &str = crate::layout::IMPLEMENT_RUNS_DIR;

pub(crate) const BLOCK_START: &str = "# >>> tomlctl flow stores (local)";
const BLOCK_END: &str = "# <<< tomlctl flow stores (local)";

/// The exclude block's patterns, one per line, in the order written.
pub(crate) fn patterns() -> Vec<String> {
    use crate::layout::{IMPLEMENT_RUNS_DIR, REVIEW_RUNS_DIR, REVIEW_SCOPE_DIR};
    vec![
        "/.claude/flows/".to_string(),
        "/docs/flows/".to_string(),
        "/.claude/backlog.toml*".to_string(),
        "/.claude/backlog-evidence/".to_string(),
        "/.claude/inputs.toml*".to_string(),
        "/.claude/owners.toml*".to_string(),
        "/.claude/active-flow.toml*".to_string(),
        "/.claude/layout.toml".to_string(),
        format!("/.claude/{REVIEW_SCOPE_DIR}/"),
        "/.claude/.locks/".to_string(),
        format!("/{IMPLEMENT_RUNS_DIR}/"),
        format!("/{REVIEW_RUNS_DIR}/"),
    ]
}

/// Whether the repo-relative, `/`-separated `path` is one of [`patterns`] or
/// lies under one, as git reads the exclude block.
pub(crate) fn excluded(path: &str) -> bool {
    let path = path.trim_end_matches('/');
    patterns().iter().any(|pattern| {
        let pattern = pattern.trim_start_matches('/');
        if let Some(prefix) = pattern.strip_suffix('*') {
            path.starts_with(prefix)
        } else if let Some(dir) = pattern.strip_suffix('/') {
            path == dir || path.starts_with(&format!("{dir}/"))
        } else {
            path == pattern
        }
    })
}

/// Whether a clone keeps its flow stores in git.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Mode {
    /// Nobody has chosen yet.
    Unset,
    /// The stores are committed with the work.
    Tracked,
    /// The stores stay local, hidden by the exclude block.
    Local,
}

impl Mode {
    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Mode::Unset => "unset",
            Mode::Tracked => "tracked",
            Mode::Local => "local",
        }
    }
}

/// Where a mode was read from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Source {
    GitConfig,
    SettingsLegacy,
    Unset,
}

impl Source {
    fn as_str(self) -> &'static str {
        match self {
            Source::GitConfig => "git-config",
            Source::SettingsLegacy => "settings-legacy",
            Source::Unset => "unset",
        }
    }
}

/// The tracking mode of the clone at `root`.
pub(crate) fn mode(root: &Path) -> Mode {
    mode_with_source(root).0
}

/// The tracking mode of the clone at `root` and where it was read from. A
/// config value other than `tracked` or `local` reads as unset, without
/// falling back to the legacy key.
pub(crate) fn mode_with_source(root: &Path) -> (Mode, Source) {
    match config_value(root) {
        Some(value) => match value.as_str() {
            "tracked" => (Mode::Tracked, Source::GitConfig),
            "local" => (Mode::Local, Source::GitConfig),
            _ => (Mode::Unset, Source::Unset),
        },
        None if legacy_tracked(root) => (Mode::Tracked, Source::SettingsLegacy),
        None => (Mode::Unset, Source::Unset),
    }
}

/// `<root>/.implement-runs`, created with its `.gitignore` when missing.
pub(crate) fn runs_root(root: &Path) -> Result<PathBuf> {
    let dir = root.join(RUNS_DIR);
    ensure_self_ignoring(&dir)?;
    Ok(dir)
}

/// `<root>/.claude/.locks`, created with its `.gitignore` when missing.
pub(crate) fn lock_dir(root: &Path) -> Result<PathBuf> {
    let dir = root.join(".claude").join(".locks");
    ensure_self_ignoring(&dir)?;
    Ok(dir)
}

/// Create `dir` and, when it holds no `.gitignore`, one holding `*`. An
/// existing `.gitignore` is never rewritten.
fn ensure_self_ignoring(dir: &Path) -> Result<()> {
    fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    let ignore = dir.join(".gitignore");
    if fs::symlink_metadata(&ignore).is_ok() {
        return Ok(());
    }
    match fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&ignore)
    {
        Ok(mut file) => file
            .write_all(b"*\n")
            .with_context(|| format!("writing {}", ignore.display())),
        // Another process wrote it between the check and the open.
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok(()),
        Err(e) => Err(e).with_context(|| format!("creating {}", ignore.display())),
    }
}

pub(crate) fn dispatch(set: Option<TrackingSet>, untrack: bool) -> Result<()> {
    let root = repo_or_cwd_root()?;
    match set {
        None => {
            let (mode, source) = mode_with_source(&root);
            print_json(&json!({"mode": mode.as_str(), "source": source.as_str()}))
        }
        Some(set) => print_json_compact(&apply(&root, set, untrack)?),
    }
}

fn apply(root: &Path, set: TrackingSet, untrack: bool) -> Result<JsonValue> {
    if untrack && set != TrackingSet::Local {
        return Err(tagged_arg_err(
            ErrorKind::Validation,
            "untrack",
            "`--untrack` is accepted only with `--set local`",
        ));
    }
    let mode = match set {
        TrackingSet::Tracked => Mode::Tracked,
        TrackingSet::Local => Mode::Local,
    };
    let exclude = exclude_path(root)?;
    git_ok(root, &["config", "--local", CONFIG_KEY, mode.as_str()])?;
    let block = write_block(&exclude, mode == Mode::Local)?;
    let mut report = json!({
        "ok": true,
        "mode": mode.as_str(),
        "source": Source::GitConfig.as_str(),
        "exclude": shown(root, &exclude),
        "block": block,
    });
    if mode == Mode::Local {
        let tracked = still_tracked(root)?;
        if untrack {
            remove_cached(root, &tracked)?;
            report["untracked"] = json!(tracked);
            report["still_tracked"] = json!(still_tracked(root)?);
        } else {
            report["still_tracked"] = json!(tracked);
        }
    }
    Ok(report)
}

/// `path` relative to `root` with forward slashes when it lies under it,
/// otherwise as given.
fn shown(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

/// The exclude file of the repository at `root`: `info/exclude` under the
/// common git dir, which a linked worktree shares with its main one.
pub(crate) fn exclude_path(root: &Path) -> Result<PathBuf> {
    let out = git_ok(root, &["rev-parse", "--git-common-dir"])?;
    let common = PathBuf::from(out.trim());
    let common = if common.is_absolute() {
        common
    } else {
        root.join(common)
    };
    Ok(common.join("info").join("exclude"))
}

/// Write or remove the marked block in `exclude`, returning what happened:
/// `written`, `removed`, `unchanged` or `absent`. Any block already there is
/// replaced, so writing twice changes nothing.
pub(crate) fn write_block(exclude: &Path, local: bool) -> Result<&'static str> {
    let before = match fs::read_to_string(exclude) {
        Ok(text) => Some(text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => None,
        Err(e) => return Err(e).with_context(|| format!("reading {}", exclude.display())),
    };
    let text = before.clone().unwrap_or_default();
    let (rest, had_block) = strip_block(&text);
    let after = if local {
        let mut out = rest;
        if !out.is_empty() && !out.ends_with('\n') {
            out.push('\n');
        }
        out.push_str(&block_text());
        out
    } else {
        rest
    };
    if before.as_deref() == Some(after.as_str()) || (before.is_none() && !local) {
        return Ok(if local || had_block {
            "unchanged"
        } else {
            "absent"
        });
    }
    if let Some(dir) = exclude.parent() {
        fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    }
    replace_exclude(exclude, &after)?;
    Ok(if local { "written" } else { "removed" })
}

/// Replace `exclude` in one rename, so a concurrent [`write_block`] never
/// reads it half written and drops the user's lines. A symlinked file stays a
/// link, and an existing file keeps its permissions.
fn replace_exclude(exclude: &Path, text: &str) -> Result<()> {
    let target = fs::canonicalize(exclude).unwrap_or_else(|_| exclude.to_path_buf());
    let permissions = fs::metadata(&target).ok().map(|m| m.permissions());
    crate::io::atomic_write(&target, text.as_bytes())
        .with_context(|| format!("writing {}", exclude.display()))?;
    if let Some(permissions) = permissions {
        fs::set_permissions(&target, permissions)
            .with_context(|| format!("restoring the permissions of {}", exclude.display()))?;
    }
    Ok(())
}

/// Before a store write at `path`: when the write creates a store the exclude
/// block covers and the clone's mode is local, brings the block up to date.
/// Never fails the write: a refresh that cannot run is an advisory.
pub(crate) fn refresh_block_for_new_store(path: &Path) {
    if path.exists() {
        return;
    }
    let Some(root) = crate::layout::flow_data_root(path) else {
        return;
    };
    let Ok(absolute) = std::path::absolute(path) else {
        return;
    };
    if !excluded(&shown(&root, &absolute)) {
        return;
    }
    if let Err(e) = refresh_block(&root) {
        crate::io::advise!(
            "tomlctl: warning: the local-mode exclude block was not refreshed, so {} may show as untracked: {e:#}",
            path.display()
        );
    }
}

fn refresh_block(root: &Path) -> Result<()> {
    if mode(root) != Mode::Local {
        return Ok(());
    }
    // The patterns are anchored at the top of the work tree, so they cover no
    // store of a `.claude` directory further down.
    if !git_ok(root, &["rev-parse", "--show-prefix"])?
        .trim()
        .is_empty()
    {
        return Ok(());
    }
    write_block(&exclude_path(root)?, true)?;
    Ok(())
}

fn block_text() -> String {
    let mut out = format!("{BLOCK_START}\n");
    for pattern in patterns() {
        out.push_str(&pattern);
        out.push('\n');
    }
    out.push_str(BLOCK_END);
    out.push('\n');
    out
}

/// `text` without the marked block, and whether it held one. A start marker
/// with no end marker after it takes the rest of the file with it, since
/// everything after it was written as the block.
fn strip_block(text: &str) -> (String, bool) {
    let mut out = String::with_capacity(text.len());
    let mut inside = false;
    let mut found = false;
    for line in text.split_inclusive('\n') {
        let bare = line.trim_end_matches(['\n', '\r']);
        if !inside && bare == BLOCK_START {
            inside = true;
            found = true;
            continue;
        }
        if inside {
            if bare == BLOCK_END {
                inside = false;
            }
            continue;
        }
        out.push_str(line);
    }
    (out, found)
}

/// The exclude patterns as pathspecs: rooted, with no trailing slash.
fn pathspecs() -> Vec<String> {
    patterns()
        .iter()
        .map(|p| {
            format!(
                ":(top,glob){}",
                p.trim_start_matches('/').trim_end_matches('/')
            )
        })
        .flat_map(|p| {
            // `glob` matches a directory's contents only through `**`.
            if p.ends_with('*') {
                vec![p]
            } else {
                vec![p.clone(), format!("{p}/**")]
            }
        })
        .collect()
}

/// Every path under the exclude block's roots that the index still tracks.
fn still_tracked(root: &Path) -> Result<Vec<String>> {
    let mut args = vec!["ls-files".to_string(), "-z".to_string(), "--".to_string()];
    args.extend(pathspecs());
    let out = git_ok(root, &args.iter().map(String::as_str).collect::<Vec<_>>())?;
    let mut paths: Vec<String> = out
        .split('\0')
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect();
    paths.sort();
    paths.dedup();
    Ok(paths)
}

/// `git rm --cached -r --quiet` over `paths`, fed on stdin so a long list
/// meets no command-line limit. The working copies stay; nothing is committed.
fn remove_cached(root: &Path, paths: &[String]) -> Result<()> {
    if paths.is_empty() {
        return Ok(());
    }
    let mut input = Vec::new();
    for path in paths {
        input.extend_from_slice(path.as_bytes());
        input.push(0);
    }
    let fail = |e| tagged_err(ErrorKind::Other, None, format!("git rm --cached: {e}"));
    let (out, written) = output_with_input(
        git(root)
            .args([
                "--literal-pathspecs",
                "rm",
                "--cached",
                "-r",
                "--quiet",
                "--pathspec-from-file=-",
                "--pathspec-file-nul",
            ])
            .stderr(Stdio::piped()),
        &input,
    )
    .map_err(fail)?;
    written.map_err(fail)?;
    if !out.status.success() {
        return Err(tagged_err(
            ErrorKind::Other,
            None,
            format!(
                "git rm --cached failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ),
        ));
    }
    Ok(())
}

/// The value of [`CONFIG_KEY`], or `None` when it is absent or git cannot
/// be read.
fn config_value(root: &Path) -> Option<String> {
    let out = git(root)
        .args(["config", "--get", CONFIG_KEY])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

/// Whether `.claude/settings.json` holds `tomlctl.flowStoresTracked` as
/// `true`. A missing or unreadable file, a missing key or any other value is
/// `false`.
fn legacy_tracked(root: &Path) -> bool {
    let Ok(text) = fs::read_to_string(root.join(".claude").join("settings.json")) else {
        return false;
    };
    let Ok(doc) = serde_json::from_str::<JsonValue>(&text) else {
        return false;
    };
    doc.get("tomlctl")
        .and_then(|t| t.get("flowStoresTracked"))
        .and_then(JsonValue::as_bool)
        .unwrap_or(false)
}

/// Run git at `root` and return its stdout, or a tagged error carrying its
/// stderr.
fn git_ok(root: &Path, args: &[&str]) -> Result<String> {
    let what = format!("git {}", args.first().copied().unwrap_or_default());
    let out = git(root)
        .args(args)
        .output()
        .map_err(|e| tagged_err(ErrorKind::Other, None, format!("{what}: {e}")))?;
    if !out.status.success() {
        return Err(tagged_err(
            ErrorKind::Other,
            None,
            format!(
                "{what} failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ),
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// `git -C root`, cleared of the discovery variables a git hook exports, so
/// `root` alone decides which repository is read.
fn git(root: &Path) -> Command {
    let mut cmd = Command::new("git");
    cmd.arg("-C")
        .arg(root)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_COMMON_DIR")
        .env_remove("GIT_OBJECT_DIRECTORY");
    cmd
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn writing_the_block_twice_changes_nothing() {
        let dir = tempfile::tempdir().unwrap();
        let exclude = dir.path().join("info").join("exclude");
        fs::create_dir_all(exclude.parent().unwrap()).unwrap();
        fs::write(&exclude, "# git ls-files --others\n*.tmp").unwrap();
        assert_eq!(write_block(&exclude, true).unwrap(), "written");
        let once = fs::read_to_string(&exclude).unwrap();
        assert_eq!(write_block(&exclude, true).unwrap(), "unchanged");
        assert_eq!(fs::read_to_string(&exclude).unwrap(), once);
        assert!(once.starts_with("# git ls-files --others\n*.tmp\n"));
        assert_eq!(once.matches(BLOCK_START).count(), 1);
        assert_eq!(write_block(&exclude, false).unwrap(), "removed");
        assert_eq!(
            fs::read_to_string(&exclude).unwrap(),
            "# git ls-files --others\n*.tmp\n"
        );
        assert_eq!(write_block(&exclude, false).unwrap(), "absent");
    }

    #[test]
    fn a_missing_exclude_file_is_created_only_for_local() {
        let dir = tempfile::tempdir().unwrap();
        let exclude = dir.path().join("info").join("exclude");
        assert_eq!(write_block(&exclude, false).unwrap(), "absent");
        assert!(!exclude.exists());
        assert_eq!(write_block(&exclude, true).unwrap(), "written");
        assert_eq!(fs::read_to_string(&exclude).unwrap(), block_text());
    }

    #[test]
    fn an_existing_gitignore_is_never_rewritten() {
        let dir = tempfile::tempdir().unwrap();
        let locks = dir.path().join(".claude").join(".locks");
        fs::create_dir_all(&locks).unwrap();
        fs::write(locks.join(".gitignore"), "custom\n").unwrap();
        lock_dir(dir.path()).unwrap();
        assert_eq!(
            fs::read_to_string(locks.join(".gitignore")).unwrap(),
            "custom\n"
        );
        let runs = runs_root(dir.path()).unwrap();
        assert_eq!(fs::read_to_string(runs.join(".gitignore")).unwrap(), "*\n");
    }
}
