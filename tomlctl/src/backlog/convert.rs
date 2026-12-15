//! The old backlog format, and its conversion to the current one. The old keys
//! and kind names it needs are its own constants, so the whole file can be
//! deleted once no old store is left.
//!
//! [`convert`] is pure: it takes a document, returns a document and touches no
//! file. [`back_up`] copies the original bytes aside; persisting is
//! `schema::mutate_store`'s work.

use std::fs;
use std::io::{ErrorKind as IoErrorKind, Write};
use std::path::{Path, PathBuf};
use std::process::Command;

use anyhow::Result;
use toml::{Table, Value as TomlValue};

use super::ids;
use super::schema::{
    ARRAY_BACKLOG, ARRAY_COMPACTED, FIELD_AREA, FIELD_FINGERPRINTS, FIELD_KIND, FIELD_NEED,
    FIELD_PROBLEM, FIELD_STATUS, FIELD_SUMMARY, FIELD_TAGS, KIND_DEFECT, KIND_UNSORTED, ROW_KINDS,
    SCHEMA_VERSION, is_live,
};
use crate::errors::{ErrorKind, tagged_err};

const FIELD_SCHEMA_VERSION: &str = "schema_version";

/// Where the original bytes go, under the repository's git directory so they
/// are never committed and survive a clean.
const BACKUP_DIR: &str = "backlog-backup";

const OLD_FIELD_DEDUP_ID: &str = "dedup_id";
const OLD_FIELD_CONTEXT: &str = "context";

const OLD_KIND_BUG: &str = "bug";
const OLD_KIND_FLAKY_TEST: &str = "flaky-test";
const OLD_KIND_ANNOYANCE: &str = "annoyance";
const OLD_KIND_OTHER: &str = "other";

/// The old kinds the current vocabulary lacks.
const RETIRED_KINDS: &[&str] = &[
    OLD_KIND_BUG,
    OLD_KIND_FLAKY_TEST,
    OLD_KIND_ANNOYANCE,
    OLD_KIND_OTHER,
];

/// What a conversion changed.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct Tally {
    /// Rows rewritten, live and compacted.
    pub(crate) rows: usize,
    /// Rewritten live rows a triage still has to sort.
    pub(crate) unsorted: usize,
}

/// Bring `doc` to the current format; a `None` tally means it came back
/// unchanged. Each row is judged by its own shape, not the document's version,
/// because an older tomlctl or a merge with an unconverted branch can leave
/// both shapes under either version.
pub(crate) fn convert(mut doc: TomlValue) -> Result<(TomlValue, Option<Tally>)> {
    let Some(root) = doc.as_table_mut() else {
        return Err(refused("the backlog store's root is not a table".into()));
    };
    let outdated = is_outdated(root)?;

    let mut tally = Tally::default();
    for array in [ARRAY_BACKLOG, ARRAY_COMPACTED] {
        let Some(rows) = root.get_mut(array).and_then(TomlValue::as_array_mut) else {
            continue;
        };
        for row in rows.iter_mut().filter_map(TomlValue::as_table_mut) {
            if !is_old_shape(row) {
                continue;
            }
            convert_row(row);
            tally.rows += 1;
            if array == ARRAY_BACKLOG && is_live(text(row, FIELD_STATUS)) && is_unsorted(row) {
                tally.unsorted += 1;
            }
        }
    }

    if !outdated && tally.rows == 0 {
        return Ok((doc, None));
    }
    if let Some(root) = doc.as_table_mut() {
        root.insert(
            FIELD_SCHEMA_VERSION.to_string(),
            TomlValue::Integer(SCHEMA_VERSION),
        );
    }
    Ok((doc, Some(tally)))
}

/// The current kind an old or unknown one becomes, with the tag that keeps
/// what the new name no longer says. A current kind is itself, untagged.
fn current_kind(kind: &str) -> (&'static str, Option<&str>) {
    if let Some(current) = ROW_KINDS.iter().copied().find(|known| *known == kind) {
        return (current, None);
    }
    match kind {
        OLD_KIND_BUG => (KIND_DEFECT, None),
        OLD_KIND_FLAKY_TEST => (KIND_DEFECT, Some(kind)),
        "" => (KIND_UNSORTED, None),
        _ => (KIND_UNSORTED, Some(kind)),
    }
}

/// Copy the bytes of `store`, in the repository at `root`, to a new file and
/// return its path. An earlier backup is never overwritten.
pub(crate) fn back_up(store: &Path, root: &Path) -> Result<PathBuf> {
    let failed = |what: &str, e: &dyn std::fmt::Display| {
        tagged_err(
            ErrorKind::Io,
            Some(store.to_path_buf()),
            format!(
                "the backlog store needs converting and could not be backed up, so nothing was \
                 written: {what}: {e}"
            ),
        )
    };
    let bytes = fs::read(store).map_err(|e| failed("reading it", &e))?;
    let dir = backup_dir(root).map_err(|e| failed("finding the git directory", &e))?;
    fs::create_dir_all(&dir).map_err(|e| failed(&format!("creating {}", dir.display()), &e))?;

    let stamp = crate::time::now().strftime("%Y%m%dT%H%M%SZ").to_string();
    let mut attempt = 1;
    loop {
        let name = match attempt {
            1 => format!("backlog.v1.{stamp}.toml"),
            n => format!("backlog.v1.{stamp}-{n}.toml"),
        };
        let path = dir.join(name);
        let mut file = match fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&path)
        {
            Ok(file) => file,
            Err(e) if e.kind() == IoErrorKind::AlreadyExists => {
                attempt += 1;
                continue;
            }
            Err(e) => return Err(failed(&format!("creating {}", path.display()), &e)),
        };
        if let Err(e) = file.write_all(&bytes).and_then(|()| file.sync_all()) {
            drop(file);
            let _ = fs::remove_file(&path);
            return Err(failed(&format!("writing {}", path.display()), &e));
        }
        return Ok(path);
    }
}

/// The git common directory's backup directory, which linked worktrees share,
/// or `.claude/`'s own outside a repository. An error when `root` is in a
/// linked worktree whose common directory git cannot name: a copy under
/// `.claude/` could then be committed.
fn backup_dir(root: &Path) -> std::result::Result<PathBuf, String> {
    let answer = Command::new("git")
        .current_dir(root)
        .env_remove("GIT_DIR")
        .env_remove("GIT_WORK_TREE")
        .env_remove("GIT_COMMON_DIR")
        .args(["rev-parse", "--git-common-dir"])
        .output();
    if let Ok(out) = &answer
        && out.status.success()
        && let Ok(common) = std::str::from_utf8(&out.stdout)
    {
        return Ok(root.join(common.trim()).join(BACKUP_DIR));
    }
    match root
        .ancestors()
        .map(|dir| dir.join(".git"))
        .find(|git| git.exists())
    {
        None => Ok(root.join(".claude").join(BACKUP_DIR)),
        Some(git) if git.is_dir() => Ok(git.join(BACKUP_DIR)),
        Some(git) => Err(format!(
            "`git rev-parse --git-common-dir` failed and {} is a linked worktree's",
            git.display()
        )),
    }
}

fn refused(msg: String) -> anyhow::Error {
    tagged_err(ErrorKind::Validation, None, msg)
}

/// Whether the document's version predates [`SCHEMA_VERSION`]. A later one is
/// refused, since this build cannot know what it would lose.
fn is_outdated(root: &Table) -> Result<bool> {
    match root.get(FIELD_SCHEMA_VERSION) {
        None | Some(TomlValue::Integer(1)) => Ok(true),
        Some(TomlValue::Integer(SCHEMA_VERSION)) => Ok(false),
        Some(TomlValue::Integer(later)) if *later > SCHEMA_VERSION => Err(refused(format!(
            "the backlog store is at {FIELD_SCHEMA_VERSION} {later}, and this tomlctl reads up to \
             {SCHEMA_VERSION}; reinstall it with `cargo xtask install tomlctl` from the dev-tools \
             repo root"
        ))),
        Some(other) => Err(refused(format!(
            "the backlog store has {FIELD_SCHEMA_VERSION} {other}; expected 1 or {SCHEMA_VERSION}"
        ))),
    }
}

fn is_old_shape(row: &Table) -> bool {
    row.contains_key(OLD_FIELD_DEDUP_ID)
        || row.contains_key(OLD_FIELD_CONTEXT)
        || !row.contains_key(FIELD_FINGERPRINTS)
        || RETIRED_KINDS.contains(&text(row, FIELD_KIND))
}

fn is_unsorted(row: &Table) -> bool {
    text(row, FIELD_KIND) == KIND_UNSORTED || text(row, FIELD_NEED).is_empty()
}

/// Rewrite one row, each new key in the place of the old one it replaces and
/// every other key as it was.
fn convert_row(row: &mut Table) {
    let fingerprints = fingerprints(row);
    let problem = problem(row);
    let old_kind = row.get(FIELD_KIND).map(rendered).unwrap_or_default();
    let (kind, tag) = current_kind(&old_kind);

    let mut out = Table::new();
    for (key, value) in std::mem::take(row) {
        match key.as_str() {
            OLD_FIELD_DEDUP_ID | FIELD_FINGERPRINTS => {
                out.insert(FIELD_FINGERPRINTS.to_string(), fingerprints.clone());
            }
            OLD_FIELD_CONTEXT | FIELD_PROBLEM => {
                if let Some(problem) = &problem {
                    out.insert(FIELD_PROBLEM.to_string(), problem.clone());
                }
            }
            _ => {
                out.insert(key, value);
            }
        }
    }
    out.insert(FIELD_KIND.to_string(), TomlValue::String(kind.to_string()));
    out.insert(FIELD_FINGERPRINTS.to_string(), fingerprints);
    if let Some(tag) = tag {
        add_tag(&mut out, tag);
    }
    *row = out;
}

/// The digests a row already holds, then its present wording's. An old
/// `dedup_id` also covered `kind`, so it is recomputed rather than carried.
fn fingerprints(row: &Table) -> TomlValue {
    let wording = TomlValue::String(ids::fingerprint(
        text(row, FIELD_AREA),
        text(row, FIELD_SUMMARY),
    ));
    let mut held = row
        .get(FIELD_FINGERPRINTS)
        .and_then(TomlValue::as_array)
        .cloned()
        .unwrap_or_default();
    if !held.contains(&wording) {
        held.push(wording);
    }
    TomlValue::Array(held)
}

/// `context` whole, or `None` when it is empty. An older tomlctl editing a
/// converted row leaves a `context` beside its `problem`; both texts are kept.
fn problem(row: &Table) -> Option<TomlValue> {
    let held = |field| {
        row.get(field)
            .filter(|value| value.as_str() != Some(""))
            .cloned()
    };
    match (held(FIELD_PROBLEM), held(OLD_FIELD_CONTEXT)) {
        (Some(problem), Some(context)) if problem != context => Some(TomlValue::String(format!(
            "{}\n\n{}",
            rendered(&problem),
            rendered(&context)
        ))),
        (problem, context) => problem.or(context),
    }
}

fn add_tag(row: &mut Table, tag: &str) {
    let mut tags = match row.get(FIELD_TAGS) {
        None => Vec::new(),
        Some(TomlValue::Array(tags)) => tags.clone(),
        Some(single) => vec![single.clone()],
    };
    if !tags.iter().any(|held| held.as_str() == Some(tag)) {
        tags.push(TomlValue::String(tag.to_string()));
    }
    row.insert(FIELD_TAGS.to_string(), TomlValue::Array(tags));
}

fn rendered(value: &TomlValue) -> String {
    value
        .as_str()
        .map_or_else(|| value.to_string(), str::to_string)
}

fn text<'a>(row: &'a Table, field: &str) -> &'a str {
    row.get(field)
        .and_then(TomlValue::as_str)
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::super::fields;
    use super::*;

    fn doc(text: &str) -> TomlValue {
        toml::from_str(text).unwrap()
    }

    fn converted(text: &str) -> (TomlValue, Tally) {
        let (doc, tally) = convert(doc(text)).unwrap();
        (doc, tally.expect("the document needed converting"))
    }

    fn row<'a>(doc: &'a TomlValue, array: &str, index: usize) -> &'a Table {
        doc[array][index].as_table().unwrap()
    }

    const OLD_STORE: &str = r#"
schema_version = 1
last_updated = 2026-12-01

[[backlog]]
id = "B-11111111"
kind = "flaky-test"
summary = "PTY probe flakes on slow CI"
area = "src/pty.rs"
tags = ["ci"]
status = "promoted"
created = 2026-09-02T10:00:00Z
last_seen = 2026-09-03
seen_count = 4
dedup_id = "1111111111111111"
origin = "implement"
flow = "some-flow"
context = """
First line.

  Second line, "quoted"."""
base_sha = "abc1234"
evidence = ["src/pty.rs:88"]
related = ["B-22222222"]
duplicate_of = "B-33333333"
supersedes = "B-44444444"
promoted = 2026-09-04
promoted_to = "other-flow"
tier = "deep"
focus = 2

[[backlog]]
id = "B-22222222"
kind = "bug"
summary = "a bug"
area = "src"
tags = []
status = "resolved"
dedup_id = "2222222222222222"
context = "why"
resolved = 2026-09-05
resolution = "fixed"
resolved_flow = "some-flow"
resolved_tasks = ["a-task"]
resolved_commits = ["abc1234"]

[[compacted]]
id = "B-33333333"
dedup_id = "3333333333333333"
summary = "an old annoyance"
kind = "annoyance"
area = "src"
status = "dismissed"
terminal_date = 2026-01-01
terminal_reason = "no longer true"
context = ""
compacted_on = 2026-06-01
"#;

    #[test]
    fn a_document_keeps_every_id_link_and_text() {
        let before = doc(OLD_STORE);
        let (after, tally) = converted(OLD_STORE);
        assert_eq!(
            tally,
            Tally {
                rows: 3,
                unsorted: 1
            }
        );
        assert_eq!(after[FIELD_SCHEMA_VERSION].as_integer(), Some(2));
        assert_eq!(after["last_updated"], before["last_updated"]);

        for (array, count) in [(ARRAY_BACKLOG, 2), (ARRAY_COMPACTED, 1)] {
            assert_eq!(after[array].as_array().unwrap().len(), count);
            for index in 0..count {
                let (old, new) = (row(&before, array, index), row(&after, array, index));
                for (key, value) in old {
                    match key.as_str() {
                        "kind" | "tags" | "dedup_id" | "context" => {}
                        _ => assert_eq!(new.get(key), Some(value), "{array} {index} {key}"),
                    }
                }
                assert!(!new.contains_key(FIELD_NEED), "a need is never guessed");
                for key in new.keys() {
                    assert!(fields::field(key).is_some(), "`{key}` is not a row field");
                }
                assert_eq!(
                    new[FIELD_FINGERPRINTS],
                    TomlValue::from(vec![ids::fingerprint(
                        text(old, FIELD_AREA),
                        text(old, FIELD_SUMMARY)
                    )])
                );
            }
        }

        let live = row(&after, ARRAY_BACKLOG, 0);
        assert_eq!(
            live[FIELD_PROBLEM].as_str(),
            Some("First line.\n\n  Second line, \"quoted\".")
        );
        assert_eq!(text(live, FIELD_KIND), "defect");
        assert_eq!(live[FIELD_TAGS], TomlValue::from(vec!["ci", "flaky-test"]));
        let aged = row(&after, ARRAY_COMPACTED, 0);
        assert!(
            !aged.contains_key(FIELD_PROBLEM),
            "an empty text is left out"
        );
        assert_eq!(aged[FIELD_TAGS], TomlValue::from(vec!["annoyance"]));
    }

    #[test]
    fn new_keys_take_the_place_of_the_old_ones() {
        let (after, _) = converted(OLD_STORE);
        let keys: Vec<&str> = row(&after, ARRAY_BACKLOG, 1)
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(
            keys[..8],
            [
                "id",
                "kind",
                "summary",
                "area",
                "tags",
                "status",
                "fingerprints",
                "problem"
            ]
        );
    }

    #[test]
    fn kinds_map_by_the_table() {
        for (old, kind, tag) in [
            ("bug", "defect", None),
            ("flaky-test", "defect", Some("flaky-test")),
            ("debt", "debt", None),
            ("direction", "direction", None),
            ("question", "question", None),
            ("annoyance", "unsorted", Some("annoyance")),
            ("other", "unsorted", Some("other")),
            ("epic", "unsorted", Some("epic")),
            ("defect", "defect", None),
            ("unsorted", "unsorted", None),
            ("", "unsorted", None),
        ] {
            assert_eq!(current_kind(old), (kind, tag), "{old}");
        }
    }

    #[test]
    fn a_store_with_no_version_is_converted() {
        let (after, tally) =
            converted("[[backlog]]\nid = \"B-1\"\nsummary = \"x\"\nstatus = \"open\"\n");
        assert_eq!(after[FIELD_SCHEMA_VERSION].as_integer(), Some(2));
        assert_eq!(
            tally,
            Tally {
                rows: 1,
                unsorted: 1
            }
        );
        let row = row(&after, ARRAY_BACKLOG, 0);
        assert_eq!(text(row, FIELD_KIND), "unsorted");
        assert!(!row.contains_key(FIELD_TAGS));
    }

    const NEW_ROW: &str = r#"
[[backlog]]
id = "B-55555555"
fingerprints = ["5555555555555555", "6666666666666666"]
kind = "direction"
need = "ready"
summary = "a corrected wording"
area = "src"
status = "open"
problem = "what is missing"
"#;

    #[test]
    fn a_version_2_document_with_no_old_row_is_unchanged() {
        let text = format!("schema_version = 2\n{NEW_ROW}");
        let (after, tally) = convert(doc(&text)).unwrap();
        assert_eq!(tally, None);
        assert_eq!(after, doc(&text));
    }

    #[test]
    fn converting_twice_changes_nothing_more() {
        let (once, _) = converted(OLD_STORE);
        assert_eq!(convert(once.clone()).unwrap(), (once, None));
    }

    #[test]
    fn one_old_row_in_a_version_2_document_is_converted_alone() {
        let old_row = r#"
[[backlog]]
id = "B-66666666"
kind = "bug"
summary = "captured by an older tomlctl"
area = "src"
status = "open"
dedup_id = "7777777777777777"
context = "the detail"
"#;
        let before = doc(&format!("schema_version = 2\n{NEW_ROW}{old_row}"));
        let (after, tally) = convert(before.clone()).unwrap();
        assert_eq!(
            tally,
            Some(Tally {
                rows: 1,
                unsorted: 1
            })
        );
        assert_eq!(after[ARRAY_BACKLOG][0], before[ARRAY_BACKLOG][0]);
        let row = row(&after, ARRAY_BACKLOG, 1);
        assert_eq!(text(row, FIELD_KIND), "defect");
        assert_eq!(text(row, FIELD_PROBLEM), "the detail");
        assert!(!row.contains_key("dedup_id") && !row.contains_key("context"));
    }

    #[test]
    fn a_new_row_in_a_version_1_document_is_left_alone() {
        let before = doc(&format!("schema_version = 1\n{NEW_ROW}"));
        let (after, tally) = convert(before.clone()).unwrap();
        assert_eq!(tally, Some(Tally::default()));
        assert_eq!(after[ARRAY_BACKLOG], before[ARRAY_BACKLOG]);
        assert_eq!(after[FIELD_SCHEMA_VERSION].as_integer(), Some(2));
    }

    #[test]
    fn an_older_edit_of_a_new_row_loses_neither_text_nor_wording() {
        let (after, tally) = converted(&format!(
            "schema_version = 2\n{NEW_ROW}context = \"a later note\"\n"
        ));
        assert_eq!(
            tally,
            Tally {
                rows: 1,
                unsorted: 0
            }
        );
        let row = row(&after, ARRAY_BACKLOG, 0);
        assert_eq!(text(row, FIELD_PROBLEM), "what is missing\n\na later note");
        assert_eq!(text(row, FIELD_NEED), "ready");
        assert_eq!(
            row[FIELD_FINGERPRINTS],
            TomlValue::from(vec![
                "5555555555555555".to_string(),
                "6666666666666666".to_string(),
                ids::fingerprint("src", "a corrected wording"),
            ])
        );
    }

    #[test]
    fn a_later_version_is_refused_naming_the_install() {
        let err = convert(doc("schema_version = 3\n")).unwrap_err();
        let tagged = err.downcast_ref::<crate::errors::TaggedError>().unwrap();
        assert_eq!(tagged.kind.as_str(), "validation");
        let msg = err.to_string();
        assert!(msg.contains("cargo xtask install tomlctl"), "{msg}");
    }

    #[test]
    fn a_linked_worktree_backs_up_into_the_common_git_directory() {
        use crate::test_support::{git, git_available};
        if !git_available() {
            return;
        }
        let tmp = tempfile::tempdir().unwrap();
        let base = tmp.path().canonicalize().unwrap();
        let main = base.join("main");
        let linked = base.join("linked");
        fs::create_dir_all(&main).unwrap();
        git(&main, &["init", "-q"]);
        git(
            &main,
            &[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.com",
                "commit",
                "-q",
                "--allow-empty",
                "-m",
                "init",
            ],
        );
        git(
            &main,
            &[
                "worktree",
                "add",
                "-q",
                linked.to_str().unwrap(),
                "-b",
                "side",
            ],
        );
        let store = linked.join("backlog.toml");
        fs::write(&store, b"schema_version = 1\n").unwrap();

        let path = back_up(&store, &linked).unwrap().canonicalize().unwrap();

        let expected = main.join(".git").join(BACKUP_DIR).canonicalize().unwrap();
        assert!(path.starts_with(&expected), "{}", path.display());
        assert_eq!(fs::read(&path).unwrap(), b"schema_version = 1\n");
    }

    #[test]
    fn repeated_backups_never_overwrite_an_earlier_one() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path().canonicalize().unwrap();
        let store = root.join("backlog.toml");
        let mut made = Vec::new();
        for n in 0..3 {
            let bytes = format!("schema_version = 1\n# {n}\n").into_bytes();
            fs::write(&store, &bytes).unwrap();
            made.push((back_up(&store, &root).unwrap(), bytes));
        }
        for (i, (path, bytes)) in made.iter().enumerate() {
            assert_eq!(&fs::read(path).unwrap(), bytes, "{}", path.display());
            for (other, _) in &made[i + 1..] {
                assert_ne!(path, other);
            }
        }
    }

    #[test]
    fn a_version_that_names_no_format_is_refused() {
        for version in ["0", "\"1\""] {
            assert!(
                convert(doc(&format!("schema_version = {version}\n"))).is_err(),
                "{version}"
            );
        }
    }
}
