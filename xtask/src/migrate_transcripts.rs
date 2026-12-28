//! `cargo xtask migrate-transcripts <folder> [--apply]` rewrites the
//! transcript paths that every flow-using repository under `folder` stores in
//! its flows' `agents.toml` from the absolute form rows were first written in
//! to the relative form tomlctl writes now. Without `--apply` it writes
//! nothing and prints, per repository, each row it would rewrite.
//!
//! A Claude Code row's `~/.claude/projects/<project>/<session_id>/…` keeps the
//! part from `<session_id>/` on, relative to the session's project directory,
//! only when the config dir is the default `.claude` under `USERPROFILE` or
//! `HOME`, as `agents record` stores it; a row under any other config dir
//! keeps its absolute path, so a reader without that `CLAUDE_CONFIG_DIR`
//! still finds it. A
//! Codex row's `…/sessions/YYYY/MM/DD/…` keeps the part from `sessions/` on,
//! relative to the Codex home. Any other value is left alone, so a second run
//! changes nothing. Each store is written through
//! `tomlctl::migrate_support::write_agents_store`, which re-reads it under the
//! store's lock, so a row a live hook adds meanwhile is kept. The layout
//! version is untouched: tomlctl reads both forms.

use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

use toml::Value;
use tomlctl::{layout, migrate_support};

use crate::migrate::{apply, discover};

pub(crate) const USAGE: &str = "usage: cargo xtask migrate-transcripts <folder> [--apply]\n\
    reports, per flow-using git repository under <folder>, the agents.toml rows whose \
    absolute transcript paths it would rewrite to the relative form; --apply rewrites them, \
    backing each store up under .git/migrate-backup/ first";

/// The suffix of this command's backup directory, so it never shares one with
/// a `cargo xtask migrate` run in the same second.
const BACKUP_SUFFIX: &str = "transcripts";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Options {
    pub folder: PathBuf,
    pub apply: bool,
}

pub(crate) fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut folder = None;
    let mut apply = false;
    for arg in args {
        match arg.as_str() {
            "--apply" => apply = true,
            flag if flag.starts_with("--") => return Err(format!("unknown flag `{flag}`")),
            path if folder.is_none() => folder = Some(PathBuf::from(path)),
            extra => return Err(format!("unexpected argument `{extra}`")),
        }
    }
    let folder = folder.ok_or_else(|| "no folder named".to_string())?;
    Ok(Options { folder, apply })
}

/// One row whose stored path would change.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Change {
    pub id: String,
    pub from: String,
    pub to: String,
}

/// One flow's agents store and the rows it would rewrite, or why it could
/// not be read.
#[derive(Debug)]
struct Store {
    slug: String,
    changes: Result<Vec<Change>, String>,
}

impl Store {
    fn rel(&self) -> String {
        format!("{}/{}", layout::flow_rel(&self.slug), layout::AGENTS_FILE)
    }
}

pub(crate) fn run(args: &[String]) -> Result<(), String> {
    let options = parse_args(args).map_err(|e| format!("{e}\n{USAGE}"))?;
    let folder = std::path::absolute(&options.folder)
        .map_err(|e| format!("cannot resolve {}: {e}", options.folder.display()))?;
    if !folder.is_dir() {
        return Err(format!("{} is not a directory", folder.display()));
    }
    let found =
        discover::repos(&folder).map_err(|e| format!("cannot walk {}: {e}", folder.display()))?;
    let var = |name: &str| std::env::var(name).ok();
    let default_claude_dir =
        tomlctl::claude_dir_from(None, var("USERPROFILE").as_deref(), var("HOME").as_deref());
    let claude = default_claude_dir.as_deref();
    let plans: Vec<(PathBuf, Vec<Store>)> = found
        .repos
        .iter()
        .map(|root| (root.clone(), scan(root, claude)))
        .collect();
    let mut problems = 0;
    let mut out = String::new();
    for (root, stores) in &plans {
        problems += report(&mut out, root, stores);
    }
    for linked in &found.linked_worktrees {
        let _ = writeln!(
            out,
            "== {}: a linked worktree, left alone; its rows keep their absolute paths, which tomlctl still reads",
            linked.display()
        );
    }
    if plans.is_empty() {
        let _ = writeln!(out, "no flow-using repository under {}", folder.display());
    }
    print!("{out}");
    if options.apply {
        let stamp = format!("{}-{BACKUP_SUFFIX}", apply::utc_stamp());
        let mut out = String::from("\napplied:\n");
        for (root, stores) in &plans {
            problems += apply_repo(&mut out, root, stores, &stamp, claude);
        }
        print!("{out}");
    }
    if problems > 0 {
        return Err(format!(
            "{problems} agents stores could not be read or rewritten; each is named above"
        ));
    }
    Ok(())
}

/// Every flow's agents store under `root`, sorted by slug, with the rows a
/// rewrite would change.
fn scan(root: &Path, default_claude_dir: Option<&Path>) -> Vec<Store> {
    let Ok(entries) = fs::read_dir(layout::flows_dir(root)) else {
        return Vec::new();
    };
    let mut stores: Vec<Store> = entries
        .filter_map(Result::ok)
        .filter(|entry| entry.path().join(layout::AGENTS_FILE).is_file())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .map(|slug| {
            let path = migrate_support::agents_store_path(root, &slug);
            let changes = path
                .map_err(|e| format!("{e:#}"))
                .and_then(|path| read(&path))
                .map(|mut doc| rewrite_rows(&mut doc, default_claude_dir));
            Store { slug, changes }
        })
        .collect();
    stores.sort_by(|a, b| a.slug.cmp(&b.slug));
    stores
}

fn read(path: &Path) -> Result<Value, String> {
    let text = fs::read_to_string(path).map_err(|e| format!("reading: {e}"))?;
    toml::from_str(&text).map_err(|e| format!("parsing: {}", e.message()))
}

/// One repository's report lines; returns how many stores could not be read.
fn report(out: &mut String, root: &Path, stores: &[Store]) -> usize {
    let rows: usize = stores
        .iter()
        .filter_map(|s| s.changes.as_ref().ok())
        .map(Vec::len)
        .sum();
    let unreadable = stores.iter().filter(|s| s.changes.is_err()).count();
    if rows == 0 && unreadable == 0 {
        let _ = writeln!(out, "== {}: nothing to rewrite", root.display());
        return 0;
    }
    let _ = writeln!(out, "== {}: {rows} rows to rewrite", root.display());
    for store in stores {
        match &store.changes {
            Ok(changes) if changes.is_empty() => {}
            Ok(changes) => {
                let _ = writeln!(out, "  {}:", store.rel());
                for change in changes {
                    let _ = writeln!(out, "    {}: {} -> {}", change.id, change.from, change.to);
                }
            }
            Err(error) => {
                let _ = writeln!(out, "  {}: cannot read, left alone: {error}", store.rel());
            }
        }
    }
    unreadable
}

/// Backs up and rewrites each store of `root` the scan found rows in; returns
/// how many stores failed.
fn apply_repo(
    out: &mut String,
    root: &Path,
    stores: &[Store],
    stamp: &str,
    default_claude_dir: Option<&Path>,
) -> usize {
    let due: Vec<&Store> = stores
        .iter()
        .filter(|s| s.changes.as_ref().is_ok_and(|c| !c.is_empty()))
        .collect();
    if due.is_empty() {
        let _ = writeln!(out, "== {}: nothing written", root.display());
        return 0;
    }
    let rels: Vec<String> = due
        .iter()
        .flat_map(|s| [s.rel(), migrate_support::sidecar_name(&s.rel())])
        .collect();
    let backup = match apply::back_up_paths(root, stamp, &rels) {
        Ok(backup) => backup,
        Err(error) => {
            let _ = writeln!(
                out,
                "== {}: FAILED backing up, nothing written: {error}",
                root.display()
            );
            return due.len();
        }
    };
    let _ = writeln!(out, "== {}", root.display());
    let _ = writeln!(out, "  backup: {}", backup.display());
    let mut failed = 0;
    for store in due {
        let mut rewritten = 0;
        let wrote = migrate_support::write_agents_store(root, &store.slug, |doc| {
            rewritten = rewrite_rows(doc, default_claude_dir).len();
            Ok(rewritten > 0)
        });
        match wrote {
            Ok(true) => {
                let _ = writeln!(out, "    {}: rewrote {rewritten} rows", store.rel());
            }
            Ok(false) => {
                let _ = writeln!(out, "    {}: nothing left to rewrite", store.rel());
            }
            Err(error) => {
                failed += 1;
                let _ = writeln!(out, "    {}: FAILED: {error:#}", store.rel());
            }
        }
    }
    failed
}

/// Rewrites, in place, each `[[agents]]` row of `doc` whose transcript path
/// has an absolute form this migration knows, and returns the changes.
pub(crate) fn rewrite_rows(doc: &mut Value, default_claude_dir: Option<&Path>) -> Vec<Change> {
    let Some(rows) = doc.get_mut("agents").and_then(Value::as_array_mut) else {
        return Vec::new();
    };
    let mut changes = Vec::new();
    for row in rows.iter_mut() {
        let Some(table) = row.as_table_mut() else {
            continue;
        };
        let from = str_field(table, "transcript_path");
        let Some(to) = relativise(
            str_field(table, "harness"),
            str_field(table, "session_id"),
            from,
            default_claude_dir,
        ) else {
            continue;
        };
        let change = Change {
            id: str_field(table, "id").to_string(),
            from: from.to_string(),
            to,
        };
        table.insert(
            "transcript_path".to_string(),
            Value::String(change.to.clone()),
        );
        changes.push(change);
    }
    changes
}

fn str_field<'a>(table: &'a toml::Table, key: &str) -> &'a str {
    table.get(key).and_then(Value::as_str).unwrap_or("")
}

/// The relative form of an absolute stored transcript path, or `None` when
/// `path` is relative already or has no shape this migration knows. A Codex
/// row keeps the part from `sessions/YYYY/MM/DD/` on; a Claude Code row (its
/// harness `claude-code` or empty) with a `session_id` keeps the part from its
/// session's directory under `projects/<project>/` on, when the directory
/// holding that `projects/` is `default_claude_dir`; any other row is left
/// alone.
pub(crate) fn relativise(
    harness: &str,
    session_id: &str,
    path: &str,
    default_claude_dir: Option<&Path>,
) -> Option<String> {
    if !is_absolute(path) {
        return None;
    }
    let parts: Vec<&str> = path.split(['/', '\\']).collect();
    let start = if harness == "codex" {
        (0..parts.len()).rev().find(|&i| {
            parts.len() > i + 4
                && parts[i] == "sessions"
                && digits(parts[i + 1], 4)
                && digits(parts[i + 2], 2)
                && digits(parts[i + 3], 2)
        })?
    } else if (harness.is_empty() || harness == "claude-code") && !session_id.is_empty() {
        let default_dir = default_claude_dir?.to_str()?;
        (0..parts.len()).rev().find_map(|i| {
            let session = i + 2;
            (parts.len() > session + 1
                && parts[i] == "projects"
                && !parts[i + 1].is_empty()
                && parts[session] == session_id
                && same_dir(&parts[..i], default_dir))
            .then_some(session)
        })?
    } else {
        return None;
    };
    let kept = &parts[start..];
    kept.iter()
        .all(|part| !part.is_empty() && *part != "." && *part != ".." && !part.contains(':'))
        .then(|| kept.join("/"))
}

/// Whether the path `parts` spell is `dir`, comparing non-empty components
/// split on either separator, ASCII-case-blind on Windows.
fn same_dir(parts: &[&str], dir: &str) -> bool {
    let ours: Vec<&str> = parts.iter().copied().filter(|p| !p.is_empty()).collect();
    let theirs: Vec<&str> = dir.split(['/', '\\']).filter(|p| !p.is_empty()).collect();
    ours.len() == theirs.len()
        && ours.iter().zip(&theirs).all(|(a, b)| {
            if cfg!(windows) {
                a.eq_ignore_ascii_case(b)
            } else {
                a == b
            }
        })
}

fn digits(part: &str, len: usize) -> bool {
    part.len() == len && part.bytes().all(|b| b.is_ascii_digit())
}

/// Rooted at `/` or `\`, or carrying a drive letter: the forms tomlctl reads
/// as an absolute legacy value, whatever platform this runs on.
fn is_absolute(path: &str) -> bool {
    let bytes = path.as_bytes();
    path.starts_with(['/', '\\'])
        || (bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':')
}

#[cfg(test)]
mod tests {
    use super::*;

    const SID: &str = "1d07c579-a9fb-43d0-9741-afbd4de223f6";

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn the_arguments_parse_and_refuse_what_they_should() {
        let parsed = parse_args(&args(&["dir", "--apply"])).unwrap();
        assert_eq!(parsed.folder, PathBuf::from("dir"));
        assert!(parsed.apply);
        assert!(!parse_args(&args(&["dir"])).unwrap().apply);
        assert!(parse_args(&args(&[])).is_err());
        assert!(parse_args(&args(&["a", "b"])).is_err());
        assert!(parse_args(&args(&["dir", "--abandon-open-runs"])).is_err());
    }

    fn home_claude() -> Option<&'static Path> {
        Some(Path::new("/home/u/.claude"))
    }

    #[test]
    fn a_claude_path_keeps_the_part_from_its_session_on() {
        let path = format!(
            "/home/u/.claude/projects/-home-u-dev/{SID}/subagents/workflows/wf_1/agent-a.jsonl"
        );
        assert_eq!(
            relativise("claude-code", SID, &path, home_claude()).as_deref(),
            Some(format!("{SID}/subagents/workflows/wf_1/agent-a.jsonl").as_str())
        );
        let windows = format!(r"C:\Users\u\.claude\projects\C--dev\{SID}\subagents\agent-a.jsonl");
        assert_eq!(
            relativise(
                "claude-code",
                SID,
                &windows,
                Some(Path::new(r"C:\Users\u\.claude"))
            )
            .as_deref(),
            Some(format!("{SID}/subagents/agent-a.jsonl").as_str())
        );
    }

    #[test]
    fn a_claude_path_under_another_config_dir_stays_absolute() {
        let path = format!("/home/u/.claude-work/projects/-p/{SID}/subagents/a.jsonl");
        assert_eq!(relativise("claude-code", SID, &path, home_claude()), None);
        assert_eq!(relativise("claude-code", SID, &path, None), None);
        let default = format!("/home/u/.claude/projects/-p/{SID}/subagents/a.jsonl");
        assert_eq!(relativise("claude-code", SID, &default, None), None);
    }

    #[test]
    fn a_projects_folder_above_the_config_dir_is_not_mistaken_for_it() {
        let path = format!("/home/u/projects/work/.claude/projects/-p/{SID}/subagents/a.jsonl");
        assert_eq!(
            relativise(
                "claude-code",
                SID,
                &path,
                Some(Path::new("/home/u/projects/work/.claude/"))
            )
            .as_deref(),
            Some(format!("{SID}/subagents/a.jsonl").as_str())
        );
        let wrong_session = "/home/u/.claude/projects/-p/other/subagents/a.jsonl";
        assert_eq!(
            relativise("claude-code", SID, wrong_session, home_claude()),
            None
        );
    }

    #[test]
    fn a_codex_path_keeps_the_part_from_sessions_on() {
        let path = "/home/u/.codex/sessions/2026/12/01/rollout-2026-12-01T10-00-00-x.jsonl";
        assert_eq!(
            relativise("codex", "x", path, None).as_deref(),
            Some("sessions/2026/12/01/rollout-2026-12-01T10-00-00-x.jsonl")
        );
        assert_eq!(
            relativise("codex", "x", "/home/u/.codex/sessions/a.jsonl", None),
            None
        );
    }

    #[test]
    fn relative_empty_and_unknown_paths_are_left_alone() {
        let rel = format!("{SID}/subagents/agent-a.jsonl");
        assert_eq!(relativise("claude-code", SID, &rel, home_claude()), None);
        assert_eq!(relativise("claude-code", SID, "", home_claude()), None);
        assert_eq!(
            relativise("manual", "", "/tmp/notes/agent.jsonl", home_claude()),
            None
        );
        assert_eq!(
            relativise(
                "manual",
                "",
                "/home/u/dev/projects/site/notes/agent.jsonl",
                home_claude()
            ),
            None
        );
        assert_eq!(
            relativise("codex", "", "sessions/2026/12/01/rollout.jsonl", None),
            None
        );
    }

    #[test]
    fn rewriting_rows_twice_changes_nothing_the_second_time() {
        let mut doc: Value = toml::from_str(&format!(
            "[[agents]]\nid = \"A1\"\nsession_id = \"{SID}\"\n\
             transcript_path = \"/c/projects/p/{SID}/subagents/a.jsonl\"\n\
             [[agents]]\nid = \"A2\"\ntranscript_path = \"/elsewhere/a.jsonl\"\n"
        ))
        .unwrap();
        let default = Some(Path::new("/c"));
        let first = rewrite_rows(&mut doc, default);
        assert_eq!(first.len(), 1);
        assert_eq!(first[0].id, "A1");
        assert_eq!(
            doc["agents"][0]["transcript_path"].as_str(),
            Some(format!("{SID}/subagents/a.jsonl").as_str())
        );
        assert!(rewrite_rows(&mut doc, default).is_empty());
    }
}
