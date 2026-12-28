//! Lists and reads the documents under `docs/flows/<slug>/`.
//!
//! The entry points take the repo root explicitly and never consult the
//! process root, so a poller thread can call them without one set. A file
//! whose canonical path leaves the flow's directory, through a symlink at the
//! file or at any directory above it, is left out of the listing and refused
//! on read. A design file is held to the flow's `design/` in the same way.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde_json::{Value as JsonValue, json};

use super::note_sources::parse_note_sources;
use super::run_note;
use crate::io::strip_bom;
use crate::layout::{BRIEF_FILE, flow_docs_dir};

/// Where a flow's design files sit, relative to its directory.
pub(super) const DESIGN_DIR: &str = "design/";

/// What a listed path is, by where it sits and how it is named.
#[derive(Debug, Clone, PartialEq, Eq)]
enum Kind {
    Brief,
    Design(String),
    Note(String),
    Challenge,
    ColdRead(String),
    Backlog(String),
    RunNote(u32),
    Settle(String),
}

impl Kind {
    fn name(&self) -> &'static str {
        match self {
            Kind::Brief => "brief",
            Kind::Design(_) => "design",
            Kind::Note(_) => "note",
            Kind::Challenge => "challenge",
            Kind::ColdRead(_) => "cold-read",
            Kind::Backlog(_) => "backlog",
            Kind::RunNote(_) => "run-note",
            Kind::Settle(_) => "settle",
        }
    }

    fn id(&self) -> String {
        match self {
            Kind::Brief => "brief".into(),
            Kind::Challenge => "structure-challenge".into(),
            Kind::RunNote(n) => format!("task-{n}"),
            Kind::Design(id)
            | Kind::Note(id)
            | Kind::ColdRead(id)
            | Kind::Backlog(id)
            | Kind::Settle(id) => id.clone(),
        }
    }

    fn carries_sources(&self) -> bool {
        matches!(self, Kind::Note(_) | Kind::Challenge | Kind::ColdRead(_))
    }
}

/// Whether `relative` is `/`-separated with no empty, `.` or `..` part. A `\` is
/// a separator on Windows and a `:` can name a drive or stream, so either could
/// carry a joined path out of the flow's directory.
fn is_plain(relative: &str) -> bool {
    !relative.contains(['\\', ':'])
        && relative
            .split('/')
            .all(|part| !part.is_empty() && part != "." && part != "..")
}

/// The id of the design file `relative` spells, its path below [`DESIGN_DIR`]
/// less `.md`; `None` when no design file may be named so. Where the path leads
/// is [`design_file`]'s to say.
pub(super) fn design_id(relative: &str) -> Option<&str> {
    let id = relative.strip_prefix(DESIGN_DIR)?.strip_suffix(".md")?;
    let named = !id.is_empty() && !id.ends_with('/');
    (named && is_plain(relative)).then_some(id)
}

/// The real path of a design file that may be read, `None` when it is absent or
/// leads out of `design/`. Links are resolved first, since the text can reach a
/// worker's prompt. `anchor` is the flow's directory under the real repository
/// root, as `store::authored_anchor` gives it, so no link below the root moves it.
pub(super) fn design_file(anchor: &Path, relative: &str) -> Option<PathBuf> {
    design_id(relative)?;
    resolve(anchor, relative)
        .ok()?
        .filter(|resolved| resolved.starts_with(anchor.join(DESIGN_DIR)))
}

/// The kind of a `/`-separated path relative to the flow's directory, `None`
/// for any path the listing leaves out.
fn classify(relative: &str) -> Option<Kind> {
    if let Some(id) = design_id(relative) {
        return Some(Kind::Design(id.to_string()));
    }
    if !is_plain(relative) {
        return None;
    }
    let parts: Vec<&str> = relative.split('/').collect();
    let stem = |name: &str| -> Option<String> {
        let stem = name.strip_suffix(".md")?;
        (!stem.is_empty()).then(|| stem.to_string())
    };
    match parts[..] {
        [BRIEF_FILE] => Some(Kind::Brief),
        ["notes", "run", name] => {
            let n = stem(name)?.strip_prefix("task-")?.to_string();
            if n.is_empty() || !n.bytes().all(|b| b.is_ascii_digit()) {
                return None;
            }
            n.parse().ok().map(Kind::RunNote)
        }
        ["notes", "settle", name] => stem(name).map(Kind::Settle),
        ["notes", name] => {
            let id = stem(name)?;
            if id == "structure-challenge" {
                return Some(Kind::Challenge);
            }
            for (prefix, make) in [
                ("cold-read-", Kind::ColdRead as fn(String) -> Kind),
                ("backlog-", Kind::Backlog),
            ] {
                if let Some(rest) = id.strip_prefix(prefix).filter(|r| !r.is_empty()) {
                    return Some(make(rest.to_string()));
                }
            }
            Some(Kind::Note(id))
        }
        _ => None,
    }
}

/// The flow's directory under the canonical root: the boundary every listed
/// file must resolve inside.
fn anchor(root: &Path, slug: &str) -> Result<PathBuf> {
    crate::flow::validate_slug(slug)?;
    let root = root
        .canonicalize()
        .with_context(|| format!("resolving {}", root.display()))?;
    Ok(flow_docs_dir(&root, slug))
}

/// The real path of `relative` under `anchor`, `None` when it is absent, not
/// a file, or resolves outside `anchor`.
fn resolve(anchor: &Path, relative: &str) -> Result<Option<PathBuf>> {
    let path = anchor.join(relative);
    let resolved = match path.canonicalize() {
        Ok(resolved) => resolved,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(err) => return Err(err).with_context(|| format!("resolving {}", path.display())),
    };
    if !resolved.starts_with(anchor) || !resolved.is_file() {
        return Ok(None);
    }
    Ok(Some(resolved))
}

/// The names directly inside a folder, less any that is not UTF-8. A link is
/// among `files` whatever it leads to.
#[derive(Default)]
struct Folder {
    files: Vec<String>,
    folders: Vec<String>,
}

/// What `dir` holds, nothing when it does not exist.
fn read_folder(dir: &Path) -> Result<Folder> {
    let mut folder = Folder::default();
    let entries = match fs::read_dir(dir) {
        Ok(entries) => entries,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(folder),
        Err(err) => return Err(err).with_context(|| format!("listing {}", dir.display())),
    };
    for entry in entries {
        let entry = entry.with_context(|| format!("listing {}", dir.display()))?;
        let Ok(name) = entry.file_name().into_string() else {
            continue;
        };
        if entry.file_type().is_ok_and(|kind| kind.is_dir()) {
            folder.folders.push(name);
        } else {
            folder.files.push(name);
        }
    }
    Ok(folder)
}

/// The `.md` file names directly inside `dir`, empty when it does not exist.
fn md_names(dir: &Path) -> Result<Vec<String>> {
    let mut names = read_folder(dir)?.files;
    names.retain(|name| name.ends_with(".md"));
    Ok(names)
}

/// Every path at any depth below `design/` in the flow directory `authored`
/// that [`design_id`] takes, sorted, empty when there is no such folder. A
/// linked folder below `design/` is not entered. A file may still be a link
/// leading outside, so a caller reads each through [`design_file`].
pub(super) fn design_files(authored: &Path) -> Result<Vec<String>> {
    let mut found = Vec::new();
    let mut pending = vec![DESIGN_DIR.to_string()];
    while let Some(relative) = pending.pop() {
        let folder = read_folder(&authored.join(&relative))?;
        let below = |name: &String| format!("{relative}{name}");
        pending.extend(folder.folders.iter().map(|name| below(name) + "/"));
        found.extend(folder.files.iter().map(below));
    }
    found.retain(|path| design_id(path).is_some());
    found.sort();
    Ok(found)
}

/// The real path of the file `relative` names, held to the rule for its `kind`.
fn locate(anchor: &Path, kind: &Kind, relative: &str) -> Result<Option<PathBuf>> {
    match kind {
        Kind::Design(_) => Ok(design_file(anchor, relative)),
        _ => resolve(anchor, relative),
    }
}

fn read_text(path: &Path) -> Result<String> {
    let bytes = fs::read(path).with_context(|| format!("reading {}", path.display()))?;
    Ok(String::from_utf8_lossy(&bytes).replace("\r\n", "\n"))
}

fn first_line(text: &str) -> &str {
    strip_bom(text).lines().next().unwrap_or_default().trim()
}

fn first_non_blank(text: &str) -> &str {
    strip_bom(text)
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty())
        .unwrap_or_default()
}

/// `(headline, state, task)` for a file of `kind` holding `text`.
fn headline(kind: &Kind, text: &str) -> (String, String, u32) {
    let line = first_line(text);
    match kind {
        Kind::Brief | Kind::Design(_) => {
            let title = line.strip_prefix("# ").unwrap_or(line).trim();
            (title.to_string(), String::new(), 0)
        }
        Kind::Note(_) | Kind::Challenge | Kind::ColdRead(_) => {
            let verdict = line.strip_prefix("Verdict:").unwrap_or(line).trim();
            (verdict.to_string(), String::new(), 0)
        }
        Kind::Backlog(_) => (first_non_blank(text).to_string(), String::new(), 0),
        Kind::Settle(_) => (line.to_string(), String::new(), 0),
        Kind::RunNote(n) => match run_note::parse(text) {
            Ok(note) => (note.summary, note.status, *n),
            Err(_) => (line.to_string(), String::new(), *n),
        },
    }
}

/// The relative paths the listing could carry, before resolution.
fn candidates(anchor: &Path) -> Result<Vec<String>> {
    let mut paths = vec![BRIEF_FILE.to_string()];
    paths.extend(design_files(anchor)?);
    for sub in ["notes", "notes/run", "notes/settle"] {
        for name in md_names(&anchor.join(sub))? {
            paths.push(format!("{sub}/{name}"));
        }
    }
    Ok(paths)
}

/// The paths [`list`] could carry, found without opening a file, so one may be
/// absent or resolve outside the flow's directory.
pub(crate) fn paths(root: &Path, slug: &str) -> Result<Vec<String>> {
    let mut paths = candidates(&anchor(root, slug)?)?;
    paths.retain(|path| classify(path).is_some());
    Ok(paths)
}

/// `{"files": [...]}` for every brief, design file, note, run note and settle
/// note of the flow, sorted by `path`. A missing directory lists no files.
pub(crate) fn list(root: &Path, slug: &str) -> Result<JsonValue> {
    let anchor = anchor(root, slug)?;
    let mut files = Vec::new();
    for relative in candidates(&anchor)? {
        let Some(kind) = classify(&relative) else {
            continue;
        };
        let Some(resolved) = locate(&anchor, &kind, &relative)? else {
            continue;
        };
        let text = read_text(&resolved)?;
        let (headline, state, task) = headline(&kind, &text);
        let sources: Vec<JsonValue> = if kind.carries_sources() {
            parse_note_sources(&text, |p| root.join(p).exists())
                .sources
                .iter()
                .map(|s| s.to_json())
                .collect()
        } else {
            Vec::new()
        };
        files.push(json!({
            "path": relative,
            "kind": kind.name(),
            "id": kind.id(),
            "headline": headline,
            "state": state,
            "task": task,
            "sources": sources,
        }));
    }
    files.sort_by(|a, b| a["path"].as_str().cmp(&b["path"].as_str()));
    Ok(json!({ "files": files }))
}

/// `{"path", "text"}` for one path the listing would carry, the text
/// LF-normalised. Any other path is refused.
pub(crate) fn read(root: &Path, slug: &str, path: &str) -> Result<JsonValue> {
    let anchor = anchor(root, slug)?;
    let Some(kind) = classify(path) else {
        bail!("`{path}` is not an authored file of flow `{slug}`");
    };
    // A path through a linked folder resolves, but the listing never enters one.
    if matches!(kind, Kind::Design(_)) && !design_files(&anchor)?.iter().any(|f| f == path) {
        bail!("`{path}` is absent from flow `{slug}` or lies behind a linked folder");
    }
    let Some(resolved) = locate(&anchor, &kind, path)? else {
        bail!("`{path}` is absent from flow `{slug}` or resolves outside its directory");
    };
    Ok(json!({ "path": path, "text": read_text(&resolved)? }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn paths_classify_by_place_and_name() {
        assert_eq!(classify("brief.md"), Some(Kind::Brief));
        assert_eq!(
            classify("design/records.md"),
            Some(Kind::Design("records".into()))
        );
        assert_eq!(
            classify("notes/structure-challenge.md"),
            Some(Kind::Challenge)
        );
        assert_eq!(
            classify("notes/cold-read-A.md"),
            Some(Kind::ColdRead("A".into()))
        );
        assert_eq!(
            classify("notes/backlog-B12.md"),
            Some(Kind::Backlog("B12".into()))
        );
        assert_eq!(
            classify("notes/surface-nav.md"),
            Some(Kind::Note("surface-nav".into()))
        );
        assert_eq!(classify("notes/run/task-7.md"), Some(Kind::RunNote(7)));
        assert_eq!(
            classify("notes/settle/F3.md"),
            Some(Kind::Settle("F3".into()))
        );
        for refused in [
            "notes/run/task-.md",
            "notes/run/task-x.md",
            "notes/run/other.md",
            "notes/a/b.md",
            "design/x.txt",
            "design/a/x.txt",
            "design/a/.md",
            "design/a//x.md",
            "design/../brief.md",
            "design/a/../../brief.md",
            "design/a\\x.md",
            "design/c:/x.md",
            "../brief.md",
            "notes/../brief.md",
            "brief.txt",
            "notes/.md",
            "",
        ] {
            assert_eq!(classify(refused), None, "{refused}");
        }
    }

    #[test]
    fn a_design_file_in_a_subfolder_is_listed_and_read() {
        let dir = tempfile::tempdir().expect("tempdir");
        let flow = flow_docs_dir(dir.path(), "nested");
        fs::create_dir_all(flow.join("design/ui/wide")).expect("design folders");
        fs::create_dir_all(flow.join("notes")).expect("notes folder");
        for (path, text) in [
            ("design/keys.md", "# Keys\n"),
            ("design/ui/keys.md", "# UI keys\r\n"),
            ("design/ui/wide/list.md", "# Wide list\n"),
            ("design/ui/shot.txt", "left out\n"),
            ("notes/nav.md", "Verdict: fine\n"),
        ] {
            fs::write(flow.join(path), text).expect("authored file");
        }
        #[cfg(unix)]
        std::os::unix::fs::symlink(flow.join("notes"), flow.join("design/linked"))
            .expect("linked folder");

        let listing = list(dir.path(), "nested").expect("the listing");
        let design: Vec<(&str, &str, &str)> = listing["files"]
            .as_array()
            .expect("files")
            .iter()
            .filter(|f| f["kind"] == "design")
            .map(|f| {
                let field = |key: &str| f[key].as_str().expect("a string field");
                (field("path"), field("id"), field("headline"))
            })
            .collect();
        assert_eq!(
            design,
            [
                ("design/keys.md", "keys", "Keys"),
                ("design/ui/keys.md", "ui/keys", "UI keys"),
                ("design/ui/wide/list.md", "ui/wide/list", "Wide list"),
            ]
        );
        for (path, _, _) in design {
            read(dir.path(), "nested", path).expect(path);
        }
        let nested = read(dir.path(), "nested", "design/ui/keys.md").expect("a nested read");
        assert_eq!(nested["text"], "# UI keys\n");
        assert!(read(dir.path(), "nested", "design/linked/nav.md").is_err());
    }

    #[test]
    fn a_folder_named_like_a_note_is_left_out() {
        let dir = tempfile::tempdir().expect("tempdir");
        let flow = flow_docs_dir(dir.path(), "folders");
        for sub in ["design", "notes", "notes/run", "notes/settle"] {
            fs::create_dir_all(flow.join(sub).join("task-1.md")).expect("a folder");
            fs::write(flow.join(sub).join("task-2.md"), "# Kept\n").expect("a file");
        }
        let mut found = paths(dir.path(), "folders").expect("the paths");
        found.retain(|path| path != BRIEF_FILE);
        assert_eq!(
            found,
            [
                "design/task-2.md",
                "notes/task-2.md",
                "notes/run/task-2.md",
                "notes/settle/task-2.md",
            ]
        );
    }

    #[test]
    fn a_run_note_without_a_status_line_keeps_its_first_line() {
        let (headline, state, task) = headline(&Kind::RunNote(3), "# not a status\n");
        assert_eq!(
            (headline.as_str(), state.as_str(), task),
            ("# not a status", "", 3)
        );
    }
}
