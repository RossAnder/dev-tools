//! `gate base add` and `gate base remove`: the base tree a base rerun checks
//! out, built from git, links and copies. Every declared path is checked
//! against the revision before the worktree exists, so a refusal leaves
//! nothing behind. `remove` learns the links from the tree itself, so it
//! needs no record of what `add` made.

use std::collections::HashSet;
use std::ffi::OsStr;
use std::fs;
use std::io::Write;
use std::path::{Component, Path, PathBuf};
use std::process::{Command, Output, Stdio};

use anyhow::{Context, Result};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

use crate::cli::{GateBaseAddArgs, GateBaseRemoveArgs};
use crate::errors::{ErrorKind, tagged_arg_err, tagged_err};
use crate::invocation::ExitWith;
use crate::io::repo_or_cwd_root;
use crate::output::print_json_compact;

const DEFAULT_NAME: &str = "base";

/// What `add` would make, as the pre-flight found it. An `overlaid` entry
/// ending in `/` is a wholly ignored directory, linked; any other is a file,
/// copied.
#[derive(Default)]
struct Provision {
    linked: Vec<String>,
    overlaid: Vec<String>,
    copied: Vec<String>,
    missing: Vec<String>,
    refused: Vec<Refusal>,
}

struct Refusal {
    arg: &'static str,
    path: String,
    reason: String,
}

pub(super) fn add(args: GateBaseAddArgs) -> Result<()> {
    let root = main_root()?;
    let links = repo_relatives(&args.link, "link")?;
    let copies = repo_relatives(&args.copy, "copy")?;
    let overlays = repo_relatives(&args.overlay, "overlay")?;
    let target = match &args.at {
        Some(at) => Some(resolve_at(&root, at)),
        None if args.dry_run => None,
        None => Some(default_tree(&root, args.name.as_deref())?),
    };
    let rev = resolve_rev(&root, &args.rev)?;
    let plan = preflight(&root, &rev, &links, &copies, &overlays)?;

    if args.dry_run {
        let refused = !plan.refused.is_empty();
        print_json_compact(&json!({
            "linked": plan.linked,
            "overlaid": plan.overlaid,
            "copied": plan.copied,
            "missing": plan.missing,
            "refused": refusals_json(&plan.refused),
        }))?;
        return if refused {
            Err(ExitWith(1).into())
        } else {
            Ok(())
        };
    }
    if let Some(first) = plan.refused.first() {
        let all: Vec<&str> = plan.refused.iter().map(|r| r.reason.as_str()).collect();
        return Err(tagged_arg_err(
            ErrorKind::Validation,
            first.arg,
            all.join("; "),
        ));
    }

    let at = target.expect("a tree path is resolved for every run but a dry run");
    if args.fresh && fs::symlink_metadata(&at).is_ok() {
        remove_tree(&root, &at)?;
    }
    let reused = args.at.is_none() && fs::symlink_metadata(&at).is_ok() && !is_empty_dir(&at)?;
    if reused {
        reuse(&root, &at, &rev)?;
        provision(&root, &at, &plan, true)?;
    } else {
        refuse_occupied(&at)?;
        create(&root, &at, &rev)?;
        if let Err(err) = provision(&root, &at, &plan, false) {
            // The tree was made by this call, so nothing outside it is lost.
            let _ = remove_tree(&root, &at);
            return Err(err);
        }
    }
    print_json_compact(&json!({
        "at": shown(&at),
        "rev": rev,
        "reused": reused,
        "linked": plan.linked,
        "overlaid": plan.overlaid,
        "copied": plan.copied,
        "missing": plan.missing,
    }))
}

pub(super) fn remove(args: GateBaseRemoveArgs) -> Result<()> {
    let root = main_root()?;
    let at = match &args.at {
        Some(at) => resolve_at(&root, at),
        None => default_tree(&root, args.name.as_deref())?,
    };
    let existed = remove_tree(&root, &at)?;
    print_json_compact(&json!({ "at": shown(&at), "removed": existed }))
}

/// The directory default base trees go under:
/// `<cache>/tomlctl/base/<h>`, `<h>` the first 16 hex digits of the sha256
/// of the main root's canonical path, so each repository has its own.
pub(crate) fn default_base_root(root: &Path) -> Result<PathBuf> {
    let cache = user_cache_dir().ok_or_else(|| {
        tagged_err(
            ErrorKind::Validation,
            None,
            if cfg!(windows) {
                "no user cache directory: LOCALAPPDATA is unset; pass `--at`".to_string()
            } else {
                "no user cache directory: neither XDG_CACHE_HOME nor HOME is set; pass `--at`"
                    .to_string()
            },
        )
    })?;
    let canonical = root
        .canonicalize()
        .with_context(|| format!("resolving {}", root.display()))?;
    let canonical = crate::strip_verbatim_drive(canonical);
    let digest = Sha256::digest(canonical.to_string_lossy().as_bytes());
    let hex: String = digest[..8].iter().map(|b| format!("{b:02x}")).collect();
    Ok(cache.join("tomlctl").join("base").join(hex))
}

/// `$XDG_CACHE_HOME`, else `$HOME/.cache`; `%LOCALAPPDATA%` on Windows. A
/// relative value is ignored, as the XDG spec says.
fn user_cache_dir() -> Option<PathBuf> {
    let absolute = |name: &str| {
        std::env::var_os(name)
            .map(PathBuf::from)
            .filter(|p| p.is_absolute())
    };
    if cfg!(windows) {
        absolute("LOCALAPPDATA")
    } else {
        absolute("XDG_CACHE_HOME").or_else(|| absolute("HOME").map(|home| home.join(".cache")))
    }
}

fn default_tree(root: &Path, name: Option<&str>) -> Result<PathBuf> {
    let name = name.unwrap_or(DEFAULT_NAME);
    let valid = !name.is_empty()
        && name != "."
        && name != ".."
        && name.len() <= 64
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.'));
    if !valid {
        return Err(tagged_arg_err(
            ErrorKind::Validation,
            "name",
            format!(
                "`--name {name}` must be one path segment of letters, digits, `-`, `_` and `.`"
            ),
        ));
    }
    Ok(default_base_root(root)?.join(name))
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
    // Rebuilding from components joins them with the platform separator, so a
    // `/` in `--at` reaches `mklink` as `\` on Windows.
    crate::strip_verbatim_drive(joined.components().collect::<PathBuf>())
}

/// `rel` under `base`, one component at a time, so no `/` reaches `mklink`.
fn under(base: &Path, rel: &str) -> PathBuf {
    rel.split('/')
        .filter(|part| !part.is_empty())
        .fold(base.to_path_buf(), |path, part| path.join(part))
}

pub(super) fn shown(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn repo_relatives(raws: &[String], arg: &'static str) -> Result<Vec<String>> {
    raws.iter().map(|raw| repo_relative(raw, arg)).collect()
}

/// A `--link`, `--copy` or `--overlay` path, which names the same place in
/// the main tree and in the base tree, so it may not leave either.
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

/// Checks every declaration against the main tree and the revision, and
/// lists each overlay's ignored files, without creating anything.
fn preflight(
    root: &Path,
    rev: &str,
    links: &[String],
    copies: &[String],
    overlays: &[String],
) -> Result<Provision> {
    let mut plan = Provision::default();
    let short = &rev[..rev.len().min(12)];
    let asked: Vec<String> = links.iter().chain(overlays).cloned().collect();
    let kinds = rev_kinds(root, rev, &asked)?;
    let (link_kinds, overlay_kinds) = kinds.split_at(links.len());

    for (rel, kind) in links.iter().zip(link_kinds) {
        let src = under(root, rel);
        if !src.exists() {
            plan.missing.push(rel.clone());
        } else if !src.is_dir() {
            plan.refused.push(Refusal {
                arg: "link",
                path: rel.clone(),
                reason: format!(
                    "`--link {rel}` names a file of the main tree; copy it with `--copy`"
                ),
            });
        } else if kind.is_some() {
            plan.refused.push(Refusal {
                arg: "link",
                path: rel.clone(),
                reason: format!(
                    "`--link {rel}` is already a path of the checkout at {short}; bring its ignored files in with `--overlay {rel}`"
                ),
            });
        } else {
            plan.linked.push(rel.clone());
        }
    }
    for rel in copies {
        let src = under(root, rel);
        if !src.exists() {
            plan.missing.push(rel.clone());
        } else if !src.is_file() {
            plan.refused.push(Refusal {
                arg: "copy",
                path: rel.clone(),
                reason: format!(
                    "`--copy {rel}` names a directory of the main tree; link it with `--link`"
                ),
            });
        } else {
            plan.copied.push(rel.clone());
        }
    }

    let mut entries = Vec::new();
    for (rel, kind) in overlays.iter().zip(overlay_kinds) {
        let refuse = |reason: String| Refusal {
            arg: "overlay",
            path: rel.clone(),
            reason,
        };
        match kind.as_deref() {
            None => plan.refused.push(refuse(format!(
                "`--overlay {rel}` is no path of the checkout at {short}; link it with `--link {rel}`"
            ))),
            Some("tree") => {
                let src = under(root, rel);
                if !src.exists() {
                    plan.missing.push(rel.clone());
                } else if !src.is_dir() {
                    plan.refused.push(refuse(format!(
                        "`--overlay {rel}` names a file of the main tree; copy it with `--copy`"
                    )));
                } else {
                    for entry in ignored_under(root, rel)? {
                        entries.push((rel.clone(), entry));
                    }
                }
            }
            Some(_) => plan.refused.push(refuse(format!(
                "`--overlay {rel}` names a file of the checkout at {short}; an overlay takes a directory"
            ))),
        }
    }
    let entry_paths: Vec<String> = entries
        .iter()
        .map(|(_, e)| e.trim_end_matches('/').to_string())
        .collect();
    let entry_kinds = rev_kinds(root, rev, &entry_paths)?;
    let mut seen = HashSet::new();
    for ((rel, entry), kind) in entries.into_iter().zip(entry_kinds) {
        if kind.is_some() {
            plan.refused.push(Refusal {
                arg: "overlay",
                path: rel.clone(),
                reason: format!(
                    "`--overlay {rel}` lists `{entry}`, ignored in the main tree but a path of the checkout at {short}"
                ),
            });
        } else if seen.insert(entry.clone()) {
            plan.overlaid.push(entry);
        }
    }
    Ok(plan)
}

/// The paths under `rel` that git ignores in the main tree: each wholly
/// ignored directory once, with a trailing `/`, and each other ignored file.
/// An untracked directory git collapses but does not itself ignore is
/// dropped, since its ignored contents are listed one by one beside it.
fn ignored_under(root: &Path, rel: &str) -> Result<Vec<String>> {
    let out = git(
        root,
        &[
            "--literal-pathspecs",
            "ls-files",
            "-z",
            "--others",
            "--ignored",
            "--exclude-standard",
            "--directory",
            "--",
        ],
        &[OsStr::new(rel)],
    )?;
    if !out.status.success() {
        return Err(git_failed("git ls-files", &out));
    }
    let listed: Vec<String> = nul_split(&out.stdout);
    let dirs: Vec<&String> = listed.iter().filter(|e| e.ends_with('/')).collect();
    let ignored_dirs: HashSet<String> = if dirs.is_empty() {
        HashSet::new()
    } else {
        let mut input = Vec::new();
        for dir in &dirs {
            input.extend_from_slice(dir.as_bytes());
            input.push(0);
        }
        let out = git_stdin(root, &["check-ignore", "-z", "--stdin"], &input)?;
        // check-ignore exits 1 when it names nothing.
        if !matches!(out.status.code(), Some(0 | 1)) {
            return Err(git_failed("git check-ignore", &out));
        }
        nul_split(&out.stdout).into_iter().collect()
    };
    let mut kept: Vec<String> = Vec::new();
    for entry in listed {
        if entry.ends_with('/') && !ignored_dirs.contains(&entry) {
            continue;
        }
        if kept
            .iter()
            .any(|dir| dir.ends_with('/') && entry.starts_with(dir.as_str()))
        {
            continue;
        }
        kept.push(entry);
    }
    Ok(kept)
}

fn nul_split(bytes: &[u8]) -> Vec<String> {
    bytes
        .split(|b| *b == 0)
        .filter(|part| !part.is_empty())
        .map(|part| String::from_utf8_lossy(part).into_owned())
        .collect()
}

/// The object type each path has at `rev` (`tree`, `blob`, ...), `None`
/// where the revision lacks it, from one `git cat-file --batch-check`.
fn rev_kinds(root: &Path, rev: &str, paths: &[String]) -> Result<Vec<Option<String>>> {
    if paths.is_empty() {
        return Ok(Vec::new());
    }
    if let Some(bad) = paths.iter().find(|p| p.contains(['\n', '\r'])) {
        return Err(tagged_err(
            ErrorKind::Validation,
            None,
            format!("{bad:?} holds a line break, which a base tree path may not"),
        ));
    }
    let mut input = String::new();
    for path in paths {
        input.push_str(&format!("{rev}:{path}\n"));
    }
    let out = git_stdin(root, &["cat-file", "--batch-check"], input.as_bytes())?;
    if !out.status.success() {
        return Err(git_failed("git cat-file --batch-check", &out));
    }
    let text = String::from_utf8_lossy(&out.stdout);
    let kinds: Vec<Option<String>> = text
        .lines()
        .map(|line| {
            let parts: Vec<&str> = line.split(' ').collect();
            let present = parts.len() == 3
                && parts[0].bytes().all(|b| b.is_ascii_hexdigit())
                && parts[2].parse::<u64>().is_ok();
            present.then(|| parts[1].to_string())
        })
        .collect();
    if kinds.len() != paths.len() {
        return Err(tagged_err(
            ErrorKind::Other,
            None,
            format!(
                "git cat-file --batch-check answered {} of {} paths",
                kinds.len(),
                paths.len()
            ),
        ));
    }
    Ok(kinds)
}

fn create(root: &Path, at: &Path, rev: &str) -> Result<()> {
    ensure_parent(at)?;
    let out = git(
        root,
        &[
            "-c",
            "core.autocrlf=false",
            "-c",
            "core.longpaths=true",
            "worktree",
            "add",
            "--detach",
        ],
        &[at.as_os_str(), OsStr::new(rev)],
    )?;
    if !out.status.success() {
        return Err(git_failed("git worktree add", &out));
    }
    Ok(())
}

/// Moves an existing default tree to `rev`: its links go, its tracked
/// changes and unignored untracked files are discarded, and what git ignores
/// stays, so a build there is incremental.
fn reuse(root: &Path, at: &Path, rev: &str) -> Result<()> {
    if !is_registered_worktree(root, at)? {
        return Err(tagged_arg_err(
            ErrorKind::Validation,
            "fresh",
            format!(
                "{} exists but is no worktree of this repository; recreate it with `--fresh`",
                shown(at)
            ),
        ));
    }
    unlink_all(at)?;
    let config = ["-c", "core.autocrlf=false", "-c", "core.longpaths=true"];
    let steps: [&[&str]; 4] = [
        &["reset", "--hard", "-q"],
        &["clean", "-f", "-d", "-q"],
        &["checkout", "-q", "--detach", rev],
        // Again, for a path the old revision ignored and the new one does not.
        &["clean", "-f", "-d", "-q"],
    ];
    for step in steps {
        let args: Vec<&str> = config.iter().chain(step).copied().collect();
        let out = git(at, &args, &[])?;
        if !out.status.success() {
            return Err(git_failed(&format!("git {}", step.join(" ")), &out));
        }
    }
    Ok(())
}

/// Makes the links, copies and overlays the pre-flight planned. In a reused
/// tree an ignored directory left at a link's path is refused rather than
/// deleted, except a workspace `node_modules` an earlier relink made.
fn provision(root: &Path, at: &Path, plan: &Provision, reused: bool) -> Result<()> {
    let main = root
        .canonicalize()
        .with_context(|| format!("resolving {}", root.display()))?;
    let make_link = |rel: &str, arg: &'static str| -> Result<()> {
        let src = under(root, rel);
        let dst = under(at, rel);
        let relink =
            rel.rsplit('/').next() == Some("node_modules") && has_workspace_links(&main, &src)?;
        if let Ok(meta) = fs::symlink_metadata(&dst) {
            let refilled = relink && reused && meta.is_dir() && !meta.file_type().is_symlink();
            if !refilled {
                return Err(occupied(at, rel, arg, reused));
            }
        }
        ensure_parent(&dst)?;
        if relink {
            let relinker = Relinker {
                main: &main,
                at,
                rel,
                arg,
                reused,
            };
            relinker.fill(&src, &dst, true)
        } else {
            link_dir(&src, &dst)
        }
    };
    let copy_file = |rel: &str| -> Result<()> {
        let src = under(root, rel);
        let dst = under(at, rel);
        ensure_parent(&dst)?;
        fs::copy(&src, &dst)
            .with_context(|| format!("copying {} to {}", src.display(), dst.display()))?;
        Ok(())
    };
    for rel in &plan.linked {
        make_link(rel, "link")?;
    }
    for entry in &plan.overlaid {
        match entry.strip_suffix('/') {
            Some(dir) => make_link(dir, "overlay")?,
            None => copy_file(entry)?,
        }
    }
    for rel in &plan.copied {
        copy_file(rel)?;
    }
    Ok(())
}

fn occupied(at: &Path, rel: &str, arg: &'static str, reused: bool) -> anyhow::Error {
    let hint = if reused {
        "; recreate the tree with `--fresh`"
    } else {
        ""
    };
    tagged_arg_err(
        ErrorKind::Validation,
        arg,
        format!(
            "`--{arg}` path {rel} already exists in the tree at {}{hint}",
            shown(at)
        ),
    )
}

/// Where a `node_modules` entry of the main tree points inside the main
/// tree, relative to its canonical root `main`, when it is a link to a
/// workspace package. A target under any `node_modules` is a package store
/// entry, not a workspace package, so it is `None`.
fn workspace_target(main: &Path, entry: &Path) -> Option<PathBuf> {
    let meta = fs::symlink_metadata(entry).ok()?;
    if !meta.file_type().is_symlink() {
        return None;
    }
    let target = entry.canonicalize().ok()?;
    let rel = target.strip_prefix(main).ok()?;
    let parts: Vec<&OsStr> = rel
        .components()
        .map(|c| match c {
            Component::Normal(part) => Some(part),
            _ => None,
        })
        .collect::<Option<_>>()?;
    if parts.is_empty() || parts.contains(&OsStr::new("node_modules")) {
        return None;
    }
    Some(parts.into_iter().collect())
}

fn is_scope(name: &OsStr, meta: &fs::Metadata) -> bool {
    name.to_string_lossy().starts_with('@') && meta.is_dir() && !meta.file_type().is_symlink()
}

/// True when the main tree's `node_modules` at `dir` links a workspace
/// package, at its top level or one level down in an `@scope` directory.
fn has_workspace_links(main: &Path, dir: &Path) -> Result<bool> {
    let meta = fs::symlink_metadata(dir).with_context(|| format!("reading {}", dir.display()))?;
    if !meta.is_dir() || meta.file_type().is_symlink() {
        return Ok(false);
    }
    for entry in fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))? {
        let entry = entry.with_context(|| format!("reading {}", dir.display()))?;
        let path = entry.path();
        if workspace_target(main, &path).is_some() {
            return Ok(true);
        }
        let meta = fs::symlink_metadata(&path)?;
        if is_scope(&entry.file_name(), &meta) {
            for inner in
                fs::read_dir(&path).with_context(|| format!("reading {}", path.display()))?
            {
                let inner = inner.with_context(|| format!("reading {}", path.display()))?;
                if workspace_target(main, &inner.path()).is_some() {
                    return Ok(true);
                }
            }
        }
    }
    Ok(false)
}

/// Builds a workspace `node_modules` in the base tree as a real directory:
/// a workspace link points to the same package in the base tree, so the
/// base resolves its own packages and never the main tree's; every other
/// entry links, or for a file copies, from the main tree.
struct Relinker<'a> {
    main: &'a Path,
    at: &'a Path,
    rel: &'a str,
    arg: &'static str,
    reused: bool,
}

impl Relinker<'_> {
    fn fill(&self, src: &Path, dst: &Path, top: bool) -> Result<()> {
        fs::create_dir_all(dst).with_context(|| format!("creating {}", dst.display()))?;
        for entry in fs::read_dir(src).with_context(|| format!("reading {}", src.display()))? {
            let entry = entry.with_context(|| format!("reading {}", src.display()))?;
            let name = entry.file_name();
            let from = entry.path();
            let to = dst.join(&name);
            let meta = fs::symlink_metadata(&from)
                .with_context(|| format!("reading {}", from.display()))?;
            if top && is_scope(&name, &meta) {
                self.refuse_unless(&to, |m| m.is_dir() && !m.file_type().is_symlink())?;
                self.fill(&from, &to, false)?;
            } else if let Some(rel) = workspace_target(self.main, &from) {
                self.refuse_unless(&to, |_| false)?;
                link_dir(&self.at.join(rel), &to)?;
            } else if from.is_file() {
                self.refuse_unless(&to, |m| m.is_file())?;
                fs::copy(&from, &to)
                    .with_context(|| format!("copying {} to {}", from.display(), to.display()))?;
            } else {
                self.refuse_unless(&to, |_| false)?;
                link_dir(&from, &to)?;
            }
        }
        Ok(())
    }

    /// Refuses an entry already at `to`, unless the tree is reused and the
    /// entry is what an earlier relink left there, as `kept` judges it.
    fn refuse_unless(&self, to: &Path, kept: impl Fn(&fs::Metadata) -> bool) -> Result<()> {
        match fs::symlink_metadata(to) {
            Err(_) => Ok(()),
            Ok(meta) if self.reused && kept(&meta) => Ok(()),
            Ok(_) => Err(occupied(self.at, self.rel, self.arg, self.reused)),
        }
    }
}

fn refusals_json(refused: &[Refusal]) -> Value {
    refused
        .iter()
        .map(|r| json!({ "arg": r.arg, "path": r.path, "reason": r.reason }))
        .collect()
}

/// Unlinks every link under `at`, removes the worktree and whatever is left,
/// and prunes; `false` when there was nothing at `at`.
fn remove_tree(root: &Path, at: &Path) -> Result<bool> {
    let existed = fs::symlink_metadata(at).is_ok();
    let mut git_said = String::new();
    if existed {
        refuse_main_tree(root, at)?;
        unlink_all(at)?;
        if at.exists() {
            let out = git(
                root,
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
    if fs::symlink_metadata(at).is_ok() {
        fs::remove_dir_all(at).with_context(|| {
            let mut what = format!("removing {}", at.display());
            if !git_said.is_empty() {
                what.push_str(&format!(" (git worktree remove said: {git_said})"));
            }
            what
        })?;
    }
    // After the directory is gone, so prune also drops a registration git
    // could not remove itself.
    let out = git(root, &["worktree", "prune"], &[])?;
    if !out.status.success() {
        return Err(git_failed("git worktree prune", &out));
    }
    Ok(existed)
}

fn is_empty_dir(at: &Path) -> Result<bool> {
    let meta = fs::symlink_metadata(at).with_context(|| format!("reading {}", at.display()))?;
    Ok(meta.is_dir()
        && fs::read_dir(at)
            .with_context(|| format!("reading {}", at.display()))?
            .next()
            .is_none())
}

fn refuse_occupied(at: &Path) -> Result<()> {
    if fs::symlink_metadata(at).is_err() || is_empty_dir(at)? {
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

fn is_registered_worktree(root: &Path, at: &Path) -> Result<bool> {
    let Ok(target) = at.canonicalize() else {
        return Ok(false);
    };
    let listed = git(root, &["worktree", "list", "--porcelain"], &[])?;
    if !listed.status.success() {
        return Err(git_failed("git worktree list", &listed));
    }
    Ok(String::from_utf8_lossy(&listed.stdout)
        .lines()
        .filter_map(|line| line.strip_prefix("worktree "))
        .any(|path| Path::new(path).canonicalize().is_ok_and(|p| p == target)))
}

/// True when `at` lies inside the main tree, is not a registered worktree,
/// and git tracks files under it.
fn holds_tracked_content(root: &Path, at: &Path) -> Result<bool> {
    let (Ok(main), Ok(target)) = (root.canonicalize(), at.canonicalize()) else {
        return Ok(false);
    };
    if !target.starts_with(&main) || is_registered_worktree(root, at)? {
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

/// git at `dir`, clear of any repository a calling git hook exported.
fn git_command(dir: &Path) -> Command {
    let mut cmd = Command::new("git");
    cmd.arg("-C")
        .arg(dir)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_COMMON_DIR")
        .env_remove("GIT_OBJECT_DIRECTORY");
    cmd
}

fn git(dir: &Path, args: &[&str], paths: &[&OsStr]) -> Result<Output> {
    let what = format!("git {}", args.join(" "));
    git_command(dir)
        .args(args)
        .args(paths)
        .output()
        .map_err(|e| tagged_err(ErrorKind::Other, None, format!("{what}: {e}")))
}

/// git with `input` on its stdin, written from a thread so a large answer
/// cannot stall the write.
fn git_stdin(dir: &Path, args: &[&str], input: &[u8]) -> Result<Output> {
    let what = format!("git {}", args.join(" "));
    let fail = |e: std::io::Error| tagged_err(ErrorKind::Other, None, format!("{what}: {e}"));
    let mut child = git_command(dir)
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(fail)?;
    let mut stdin = child.stdin.take().expect("stdin is piped");
    let input = input.to_vec();
    let writer = std::thread::spawn(move || stdin.write_all(&input));
    let out = child.wait_with_output().map_err(fail)?;
    // A write cut short by git exiting shows in its status and stderr.
    let _ = writer.join();
    Ok(out)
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

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(windows)]
    #[test]
    fn at_separators_become_backslashes() {
        let got = resolve_at(Path::new("C:/repo"), Path::new("C:/base/tree"));
        assert_eq!(got.to_string_lossy(), "C:\\base\\tree");
    }

    #[cfg(not(windows))]
    #[test]
    fn at_separators_are_kept() {
        let got = resolve_at(Path::new("/repo"), Path::new("/base//tree"));
        assert_eq!(got.to_string_lossy(), "/base/tree");
    }
}
