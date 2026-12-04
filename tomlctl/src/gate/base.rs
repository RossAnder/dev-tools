//! `gate base add` and `gate base remove`: the base tree a base rerun checks
//! out, built from git and links alone. Nothing here walks the main tree's
//! ignored paths or installs anything, and `remove` learns the links from the
//! tree itself, so it needs no record of what `add` made.

use std::ffi::OsStr;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Output};

use anyhow::{Context, Result};
use serde_json::json;

use crate::cli::{GateBaseAddArgs, GateBaseRemoveArgs};
use crate::errors::{ErrorKind, tagged_arg_err, tagged_err};
use crate::io::repo_or_cwd_root;
use crate::output::print_json_compact;

pub(super) fn add(args: GateBaseAddArgs) -> Result<()> {
    let root = main_root()?;
    let at = resolve_at(&root, &args.at);
    let links = args
        .link
        .iter()
        .map(|p| repo_relative(p, "link"))
        .collect::<Result<Vec<_>>>()?;
    let copies = args
        .copy
        .iter()
        .map(|p| repo_relative(p, "copy"))
        .collect::<Result<Vec<_>>>()?;
    refuse_occupied(&at)?;

    let rev = resolve_rev(&root, &args.rev)?;
    let out = git(
        &root,
        &[
            "-c",
            "core.autocrlf=false",
            "-c",
            "core.longpaths=true",
            "worktree",
            "add",
            "--detach",
        ],
        &[at.as_os_str(), OsStr::new(&rev)],
    )?;
    if !out.status.success() {
        return Err(git_failed("git worktree add", &out));
    }

    let mut linked = Vec::new();
    let mut copied = Vec::new();
    let mut missing = Vec::new();
    for rel in links {
        let src = under(&root, &rel);
        if !src.exists() {
            missing.push(rel);
            continue;
        }
        if !src.is_dir() {
            return Err(tagged_arg_err(
                ErrorKind::Validation,
                "link",
                format!("`--link {rel}` names a file of the main tree; copy it with `--copy`"),
            ));
        }
        let dst = under(&at, &rel);
        if fs::symlink_metadata(&dst).is_ok() {
            return Err(tagged_arg_err(
                ErrorKind::Validation,
                "link",
                format!(
                    "`--link {rel}` is already a path of the checkout at {}",
                    shown(&at)
                ),
            ));
        }
        ensure_parent(&dst)?;
        link_dir(&src, &dst)?;
        linked.push(rel);
    }
    for rel in copies {
        let src = under(&root, &rel);
        if !src.exists() {
            missing.push(rel);
            continue;
        }
        if !src.is_file() {
            return Err(tagged_arg_err(
                ErrorKind::Validation,
                "copy",
                format!("`--copy {rel}` names a directory of the main tree; link it with `--link`"),
            ));
        }
        let dst = under(&at, &rel);
        ensure_parent(&dst)?;
        fs::copy(&src, &dst)
            .with_context(|| format!("copying {} to {}", src.display(), dst.display()))?;
        copied.push(rel);
    }
    print_json_compact(&json!({
        "at": shown(&at),
        "rev": rev,
        "linked": linked,
        "copied": copied,
        "missing": missing,
    }))
}

pub(super) fn remove(args: GateBaseRemoveArgs) -> Result<()> {
    let root = main_root()?;
    let at = resolve_at(&root, &args.at);
    let existed = fs::symlink_metadata(&at).is_ok();
    let mut git_said = String::new();
    if existed {
        refuse_main_tree(&root, &at)?;
        unlink_all(&at)?;
        if at.exists() {
            let out = git(
                &root,
                &["-c", "core.longpaths=true", "worktree", "remove", "--force"],
                &[at.as_os_str()],
            )?;
            // A directory git never registered, or a half-made one, is
            // still removed below; git's words only explain a failure there.
            if !out.status.success() {
                git_said = String::from_utf8_lossy(&out.stderr).trim().to_string();
            }
        }
    }
    if fs::symlink_metadata(&at).is_ok() {
        fs::remove_dir_all(&at).with_context(|| {
            let mut what = format!("removing {}", at.display());
            if !git_said.is_empty() {
                what.push_str(&format!(" (git worktree remove said: {git_said})"));
            }
            what
        })?;
    }
    // After the directory is gone, so prune also drops a registration git
    // could not remove itself.
    let out = git(&root, &["worktree", "prune"], &[])?;
    if !out.status.success() {
        return Err(git_failed("git worktree prune", &out));
    }
    print_json_compact(&json!({ "at": shown(&at), "removed": existed }))
}

/// The repo root in the form git and `mklink` take, without the `\\?\`
/// prefix canonicalisation adds on Windows.
pub(super) fn main_root() -> Result<PathBuf> {
    Ok(crate::strip_verbatim_drive(repo_or_cwd_root()?))
}

pub(super) fn resolve_at(root: &Path, at: &Path) -> PathBuf {
    let joined = if at.is_absolute() {
        at.to_path_buf()
    } else {
        root.join(at)
    };
    crate::strip_verbatim_drive(joined)
}

/// `rel` under `base`, one component at a time, so no `/` reaches `mklink`.
fn under(base: &Path, rel: &str) -> PathBuf {
    rel.split('/')
        .fold(base.to_path_buf(), |path, part| path.join(part))
}

pub(super) fn shown(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

/// A `--link` or `--copy` path, which names the same place in the main tree
/// and in the base tree, so it may not leave either.
fn repo_relative(raw: &str, arg: &'static str) -> Result<String> {
    let path = Path::new(raw);
    let mut parts = Vec::new();
    for component in path.components() {
        match component {
            Component::Normal(part) => parts.push(part.to_string_lossy().into_owned()),
            Component::CurDir => {}
            _ => {
                return Err(tagged_arg_err(
                    ErrorKind::Validation,
                    arg,
                    format!("`--{arg} {raw}` must be a repo-relative path with no `..`"),
                ));
            }
        }
    }
    if parts.is_empty() {
        return Err(tagged_arg_err(
            ErrorKind::Validation,
            arg,
            format!("`--{arg} {raw}` names no path inside the repo"),
        ));
    }
    Ok(parts.join("/"))
}

fn refuse_occupied(at: &Path) -> Result<()> {
    let Ok(meta) = fs::symlink_metadata(at) else {
        return Ok(());
    };
    let empty_dir = meta.is_dir()
        && fs::read_dir(at)
            .with_context(|| format!("reading {}", at.display()))?
            .next()
            .is_none();
    if empty_dir {
        return Ok(());
    }
    Err(tagged_arg_err(
        ErrorKind::Validation,
        "at",
        format!(
            "{} already exists; remove it with `tomlctl gate base remove --at {}` first",
            shown(at),
            shown(at)
        ),
    ))
}

/// `remove` deletes whatever is left at `--at`, so it must never be pointed
/// at the main tree, a directory holding it, or another repository.
fn refuse_main_tree(root: &Path, at: &Path) -> Result<()> {
    let refuse = |why: &str| {
        Err(tagged_arg_err(
            ErrorKind::Validation,
            "at",
            format!("{} {why}; a base tree is a worktree of its own", shown(at)),
        ))
    };
    if let (Ok(main), Ok(target)) = (root.canonicalize(), at.canonicalize())
        && main.starts_with(&target)
    {
        return refuse("is the repo root or holds it");
    }
    if at.join(".git").is_dir() {
        return refuse("holds a repository of its own");
    }
    if holds_tracked_content(root, at)? {
        return refuse("holds tracked files of the main tree and is no worktree of it");
    }
    Ok(())
}

/// True when `at` lies inside the main tree, is not a registered worktree,
/// and git tracks files under it.
fn holds_tracked_content(root: &Path, at: &Path) -> Result<bool> {
    let (Ok(main), Ok(target)) = (root.canonicalize(), at.canonicalize()) else {
        return Ok(false);
    };
    if !target.starts_with(&main) {
        return Ok(false);
    }
    let listed = git(root, &["worktree", "list", "--porcelain"], &[])?;
    if !listed.status.success() {
        return Err(git_failed("git worktree list", &listed));
    }
    let registered = String::from_utf8_lossy(&listed.stdout)
        .lines()
        .filter_map(|line| line.strip_prefix("worktree "))
        .any(|path| Path::new(path).canonicalize().is_ok_and(|p| p == target));
    if registered {
        return Ok(false);
    }
    let tracked = git(root, &["ls-files", "--"], &[target.as_os_str()])?;
    if !tracked.status.success() {
        return Err(git_failed("git ls-files", &tracked));
    }
    Ok(!tracked.stdout.is_empty())
}

fn resolve_rev(root: &Path, rev: &str) -> Result<String> {
    let object = format!("{rev}^{{commit}}");
    let out = git(
        root,
        &["rev-parse", "--verify", "--quiet", "--end-of-options"],
        &[OsStr::new(&object)],
    )?;
    let sha = String::from_utf8_lossy(&out.stdout).trim().to_string();
    if !out.status.success() || sha.is_empty() {
        return Err(tagged_arg_err(
            ErrorKind::Validation,
            "rev",
            format!("`--rev {rev}` names no commit of this repository"),
        ));
    }
    Ok(sha)
}

/// git at the main tree, clear of any repository a calling git hook exported.
fn git(root: &Path, args: &[&str], paths: &[&OsStr]) -> Result<Output> {
    let what = format!("git {}", args.join(" "));
    Command::new("git")
        .arg("-C")
        .arg(root)
        .args(args)
        .args(paths)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_COMMON_DIR")
        .env_remove("GIT_OBJECT_DIRECTORY")
        .output()
        .map_err(|e| tagged_err(ErrorKind::Other, None, format!("{what}: {e}")))
}

fn git_failed(what: &str, out: &Output) -> anyhow::Error {
    tagged_err(
        ErrorKind::Other,
        None,
        format!(
            "{what} failed: {}",
            String::from_utf8_lossy(&out.stderr).trim()
        ),
    )
}

fn ensure_parent(path: &Path) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).with_context(|| format!("creating {}", parent.display()))?;
    }
    Ok(())
}

/// Removes every symlink and junction under `path` as a link, never
/// descending into one, so a linked directory's contents are left alone.
fn unlink_all(path: &Path) -> Result<()> {
    let meta = fs::symlink_metadata(path).with_context(|| format!("reading {}", path.display()))?;
    if meta.file_type().is_symlink() {
        return remove_link(path);
    }
    if !meta.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(path).with_context(|| format!("reading {}", path.display()))? {
        let entry = entry.with_context(|| format!("reading {}", path.display()))?;
        let file_type = entry.file_type()?;
        if file_type.is_symlink() {
            remove_link(&entry.path())?;
        } else if file_type.is_dir() {
            unlink_all(&entry.path())?;
        }
    }
    Ok(())
}

/// A directory link on Windows, junction or symlink, goes with `remove_dir`,
/// which deletes the link and never its target.
#[cfg(windows)]
fn remove_link(path: &Path) -> Result<()> {
    fs::remove_dir(path)
        .or_else(|_| fs::remove_file(path))
        .with_context(|| format!("removing the link {}", path.display()))
}

#[cfg(not(windows))]
fn remove_link(path: &Path) -> Result<()> {
    fs::remove_file(path).with_context(|| format!("removing the link {}", path.display()))
}

/// A junction needs no privilege, where a Windows directory symlink does.
#[cfg(windows)]
fn link_dir(src: &Path, dst: &Path) -> Result<()> {
    let out = Command::new("cmd")
        .args(["/c", "mklink", "/J"])
        .arg(dst)
        .arg(src)
        .output()
        .map_err(|e| tagged_err(ErrorKind::Other, None, format!("cmd /c mklink /J: {e}")))?;
    if !out.status.success() {
        return Err(tagged_err(
            ErrorKind::Other,
            None,
            format!(
                "mklink /J {} {} failed: {}{}",
                dst.display(),
                src.display(),
                String::from_utf8_lossy(&out.stdout).trim(),
                String::from_utf8_lossy(&out.stderr).trim()
            ),
        ));
    }
    Ok(())
}

#[cfg(not(windows))]
fn link_dir(src: &Path, dst: &Path) -> Result<()> {
    std::os::unix::fs::symlink(src, dst)
        .with_context(|| format!("linking {} to {}", dst.display(), src.display()))
}
