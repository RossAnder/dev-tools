//! A project's design home, `.claude/design.toml`: which document holds the
//! design, how settled it is, and which areas of the project are graded
//! differently. Written by hand in a design session; everything here only reads.

use std::collections::BTreeSet;
use std::fs;
use std::io::ErrorKind as IoErrorKind;
use std::path::Path;

use anyhow::Result;
use globset::{GlobBuilder, GlobMatcher};
use regex::Regex;
use serde_json::{Value as JsonValue, json};
use toml::{Table, Value};

use crate::cli::DesignOp;
use crate::errors::{ErrorKind, tagged_arg_err, tagged_err};
use crate::generated::{canonical_path, is_folder};
use crate::io::{parse_toml_reason, path_under_root, repo_or_cwd_root};
use crate::output::{Rows, print_json, print_report};
use crate::plan::claims::escapes;
use crate::repo_files::{Enumeration, tracked_files};

pub(crate) mod looks;
pub(crate) mod parts;
pub(crate) mod passages;

use parts::{NoTable, PartTable};
use passages::{Documents, Found};

pub(crate) const CONFIG: &str = ".claude/design.toml";

const KEYS: [&str; 10] = [
    "document",
    "grade",
    "graded_on",
    "reason",
    "tokens",
    "parts",
    "core",
    "firm",
    "also",
    "area",
];
const AREA_KEYS: [&str; 5] = ["name", "grade", "reason", "paths", "passages"];

pub(crate) fn dispatch(op: DesignOp) -> Result<()> {
    let root = repo_or_cwd_root()?;
    match op {
        DesignOp::Show { path } => print_json(&show(&root, &path)?)?,
        DesignOp::Passages {
            outline,
            core,
            opens,
        } => print_json(&passages(&root, outline, core, &opens)?)?,
        DesignOp::Looks { path } => {
            inside_repository(&root, &path)?;
            let report = looks::report(&root, &declared(&root)?, &path)?;
            print_report(report, Rows::Field("looks"))?;
        }
        DesignOp::Check => {
            let home = load(&root)?;
            let (problems, warnings) = match &home {
                Some(home) => check(&root, home)?,
                None => (Vec::new(), Vec::new()),
            };
            print_json(&json!({
                "ok": problems.is_empty(),
                "declared": home.is_some(),
                "problems": problems.iter().map(Problem::to_json).collect::<Vec<_>>(),
                "warnings": warnings,
            }))?;
            if !problems.is_empty() {
                return Err(crate::invocation::ExitWith(1).into());
            }
        }
    }
    Ok(())
}

/// A regex written in the source.
fn literal(pattern: &str) -> Regex {
    Regex::new(pattern).expect("the pattern is a literal")
}

/// [`tracked_files`] without the entries that are no file on the disk: git still
/// lists one deleted there but not from the index, and a submodule's folder.
fn listed_on_disk(root: &Path, exclude: &[String]) -> Result<Enumeration> {
    let mut listed = tracked_files(root, exclude)?;
    listed.files.retain(|file| root.join(file).is_file());
    Ok(listed)
}

/// How settled a design is, the least settled first.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Grade {
    Placeholder,
    Forming,
    Settled,
}

impl Grade {
    const ALL: [Self; 3] = [Self::Placeholder, Self::Forming, Self::Settled];

    /// The grade [`Self::as_str`] writes as `word`.
    pub(crate) fn parse(word: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|grade| grade.as_str() == word)
    }

    pub(crate) fn as_str(self) -> &'static str {
        match self {
            Grade::Placeholder => "placeholder",
            Grade::Forming => "forming",
            Grade::Settled => "settled",
        }
    }
}

pub(crate) struct DesignHome {
    /// Repo-relative, as every path and glob here is.
    pub(crate) document: String,
    pub(crate) grade: Grade,
    /// `YYYY-MM-DD`.
    pub(crate) graded_on: String,
    pub(crate) reason: String,
    pub(crate) tokens: Vec<PathGlob>,
    pub(crate) parts: Vec<PathGlob>,
    pub(crate) core: Vec<String>,
    pub(crate) firm: Vec<String>,
    /// Further documents passages may be read from.
    pub(crate) also: Vec<String>,
    pub(crate) areas: Vec<Area>,
}

/// A part of the project with a grade of its own.
pub(crate) struct Area {
    pub(crate) name: String,
    pub(crate) grade: Grade,
    pub(crate) reason: String,
    pub(crate) paths: Vec<PathGlob>,
    pub(crate) passages: Vec<String>,
}

/// A glob over repo-relative paths, matched with letter case folded and `*`
/// stopping at `/`.
pub(crate) struct PathGlob {
    /// As written in the file.
    pub(crate) text: String,
    matcher: GlobMatcher,
}

impl PathGlob {
    fn new(text: &str) -> std::result::Result<Self, String> {
        let matcher = GlobBuilder::new(text.trim_start_matches("./"))
            .literal_separator(true)
            .case_insensitive(true)
            .build()
            .map_err(|e| e.to_string())?
            .compile_matcher();
        Ok(Self {
            text: text.to_string(),
            matcher,
        })
    }

    pub(crate) fn matches(&self, path: &str) -> bool {
        self.matcher.is_match(path)
    }

    fn length(&self) -> usize {
        self.text.trim_start_matches("./").chars().count()
    }
}

impl DesignHome {
    /// The area holding for `paths`, each repo-relative and a file, a folder or
    /// a glob: the one whose matching glob is the longest over all of them, the
    /// first in the file on a tie. `None` leaves the project's own grade.
    pub(crate) fn area_for(&self, root: &Path, paths: &[String]) -> Option<&Area> {
        let mut spellings = Vec::new();
        for path in paths {
            let path = canonical_path(path);
            // `charts/**` matches what is in `charts`, never `charts` itself, so
            // a folder is also asked about as everything beneath it. A folder
            // above an area does not match, since the area is only part of it.
            if is_folder(root, &path) {
                spellings.push(format!("{path}/**"));
            }
            spellings.push(path);
        }
        let mut held: Option<(usize, &Area)> = None;
        for area in &self.areas {
            let longest = area
                .paths
                .iter()
                .filter(|glob| spellings.iter().any(|path| glob.matches(path)))
                .map(PathGlob::length)
                .max();
            if let Some(length) = longest
                && held.is_none_or(|(best, _)| length > best)
            {
                held = Some((length, area));
            }
        }
        held.map(|(_, area)| area)
    }

    /// The grade that counts in `area` and the reason for it, the project's own
    /// outside every area.
    pub(crate) fn graded<'a>(&'a self, area: Option<&'a Area>) -> (Grade, &'a str) {
        area.map_or((self.grade, &self.reason), |a| (a.grade, &a.reason))
    }

    fn to_json(&self) -> JsonValue {
        let areas: Vec<JsonValue> = self
            .areas
            .iter()
            .map(|area| {
                json!({
                    "name": area.name,
                    "grade": area.grade.as_str(),
                    "reason": area.reason,
                    "paths": texts(&area.paths),
                    "passages": area.passages,
                })
            })
            .collect();
        json!({
            "document": self.document,
            "grade": self.grade.as_str(),
            "graded_on": self.graded_on,
            "reason": self.reason,
            "tokens": texts(&self.tokens),
            "parts": texts(&self.parts),
            "core": self.core,
            "firm": self.firm,
            "also": self.also,
            "area": areas,
        })
    }
}

fn texts(globs: &[PathGlob]) -> Vec<&str> {
    globs.iter().map(|glob| glob.text.as_str()).collect()
}

fn inside_repository(root: &Path, paths: &[String]) -> Result<()> {
    for path in paths {
        if let Some(reason) = leaves(root, path) {
            return Err(tagged_arg_err(
                ErrorKind::Validation,
                "path",
                format!("--path {path:?} {reason}; it must name a path inside the repository"),
            ));
        }
    }
    Ok(())
}

/// [`load`] for a verb that has no answer without a declaration.
fn declared(root: &Path) -> Result<DesignHome> {
    load(root)?.ok_or_else(|| {
        tagged_err(
            ErrorKind::NotFound,
            Some(root.join(CONFIG)),
            format!("{CONFIG} is not there, so the project declares no design document"),
        )
    })
}

fn show(root: &Path, paths: &[String]) -> Result<JsonValue> {
    inside_repository(root, paths)?;
    let Some(home) = load(root)? else {
        return Ok(json!({"declared": false}));
    };
    let area = home.area_for(root, paths);
    let (grade, reason) = home.graded(area);
    Ok(json!({
        "declared": true,
        "grade": grade.as_str(),
        "area": area.map(|a| &a.name),
        "reason": reason,
        "declaration": home.to_json(),
    }))
}

fn passages(root: &Path, outline: bool, core: bool, opens: &[String]) -> Result<JsonValue> {
    let home = declared(root)?;
    let documents = Documents::read(root, &home)?;
    let mut found = Vec::new();
    if core {
        for name in &home.core {
            found.push(documents.find(name).map_err(|miss| {
                let message = format!("{CONFIG}: `core` {}", miss.told(name));
                tagged_err(miss.kind(), Some(root.join(CONFIG)), message)
            })?);
        }
    }
    for name in opens {
        found.push(documents.find(name).map_err(|miss| {
            let message = format!("--opens {}", miss.told(name));
            tagged_arg_err(miss.kind(), "opens", message)
        })?);
    }
    let mut shown = serde_json::Map::new();
    if core || !opens.is_empty() {
        shown.insert("passages".to_string(), passages::report(&found));
    }
    if outline {
        shown.insert("outline".to_string(), documents.outline());
    }
    Ok(JsonValue::Object(shown))
}

/// Why `path` names nothing inside the repository at `root`, to follow the path
/// in a message, or `None` when it does.
fn leaves(root: &Path, path: &str) -> Option<&'static str> {
    let canonical = canonical_path(path);
    if canonical.is_empty() {
        return Some("names no file or folder");
    }
    escapes(path).or_else(|| {
        (!path_under_root(root, &root.join(canonical))).then_some("leads out of the repository")
    })
}

/// The design home declared under `root`, `None` with no file. A file that is
/// not TOML fails as `parse`, one with a bad key or value as `validation`.
pub(crate) fn load(root: &Path) -> Result<Option<DesignHome>> {
    let path = root.join(CONFIG);
    let refused = |kind, reason: String| {
        let message = format!("{CONFIG}: {reason}");
        tagged_err(kind, Some(path.clone()), message)
    };
    let text = match fs::read_to_string(&path) {
        Ok(text) => text,
        Err(e) if e.kind() == IoErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(refused(ErrorKind::Other, e.to_string())),
    };
    let table = parse_toml_reason(&text).map_err(|e| refused(ErrorKind::Parse, e))?;
    parse(root, &table)
        .map(Some)
        .map_err(|e| refused(ErrorKind::Validation, e))
}

fn parse(root: &Path, table: &Table) -> std::result::Result<DesignHome, String> {
    known_keys(table, &KEYS)?;
    let document = text(table, "document")?;
    inside(root, "document", &document)?;
    let also = list(table, "also")?;
    for path in &also {
        inside(root, "also", path)?;
    }
    let mut areas: Vec<Area> = Vec::new();
    if let Some(raw) = table.get("area") {
        let entries = raw
            .as_array()
            .ok_or("`area` must be written as `[[area]]` tables")?;
        let mut names = BTreeSet::new();
        for (index, entry) in entries.iter().enumerate() {
            let entry = entry
                .as_table()
                .ok_or("`area` must be written as `[[area]]` tables")?;
            let who = match entry.get("name").and_then(Value::as_str) {
                Some(name) => format!("area {name:?}"),
                None => format!("area[{index}]"),
            };
            let area = parse_area(root, entry).map_err(|e| format!("{who}: {e}"))?;
            if !names.insert(area.name.clone()) {
                return Err(format!("{who}: `name` is given to two areas"));
            }
            areas.push(area);
        }
    }
    Ok(DesignHome {
        document,
        grade: grade(table)?,
        graded_on: graded_on(table)?,
        reason: text(table, "reason")?,
        tokens: globs(root, table, "tokens")?,
        parts: globs(root, table, "parts")?,
        core: list(table, "core")?,
        firm: list(table, "firm")?,
        also,
        areas,
    })
}

fn parse_area(root: &Path, table: &Table) -> std::result::Result<Area, String> {
    known_keys(table, &AREA_KEYS)?;
    let area = Area {
        name: text(table, "name")?,
        grade: grade(table)?,
        reason: text(table, "reason")?,
        paths: globs(root, table, "paths")?,
        passages: list(table, "passages")?,
    };
    if area.paths.is_empty() && area.passages.is_empty() {
        return Err("needs `paths` or `passages`".to_string());
    }
    Ok(area)
}

fn known_keys(table: &Table, known: &[&str]) -> std::result::Result<(), String> {
    match table.keys().find(|key| !known.contains(&key.as_str())) {
        Some(key) => Err(format!("unknown key `{key}`")),
        None => Ok(()),
    }
}

fn text(table: &Table, key: &str) -> std::result::Result<String, String> {
    match table.get(key) {
        None => Err(format!("`{key}` is missing")),
        Some(value) => value
            .as_str()
            .filter(|s| !s.trim().is_empty())
            .map(str::to_string)
            .ok_or_else(|| format!("`{key}` must be a non-blank string")),
    }
}

/// An optional array of strings, empty when the key is not there.
fn list(table: &Table, key: &str) -> std::result::Result<Vec<String>, String> {
    let wrong = || format!("`{key}` must be an array of non-blank strings");
    let Some(raw) = table.get(key) else {
        return Ok(Vec::new());
    };
    raw.as_array()
        .ok_or_else(wrong)?
        .iter()
        .map(|entry| {
            entry
                .as_str()
                .filter(|s| !s.trim().is_empty())
                .map(str::to_string)
                .ok_or_else(wrong)
        })
        .collect()
}

fn globs(root: &Path, table: &Table, key: &str) -> std::result::Result<Vec<PathGlob>, String> {
    list(table, key)?
        .iter()
        .map(|glob| {
            inside(root, key, glob)?;
            PathGlob::new(glob).map_err(|e| format!("`{key}` glob {glob:?}: {e}"))
        })
        .collect()
}

fn inside(root: &Path, key: &str, path: &str) -> std::result::Result<(), String> {
    match leaves(root, path) {
        Some(reason) => Err(format!(
            "`{key}` {path:?} {reason}; it must name a path inside the repository"
        )),
        None => Ok(()),
    }
}

fn grade(table: &Table) -> std::result::Result<Grade, String> {
    let given = text(table, "grade")?;
    Grade::parse(&given).ok_or_else(|| {
        let known = Grade::ALL.map(Grade::as_str).join(", ");
        format!("unknown `grade` {given:?}; it is one of {known}")
    })
}

fn graded_on(table: &Table) -> std::result::Result<String, String> {
    match table.get("graded_on") {
        None => Err("`graded_on` is missing".to_string()),
        Some(Value::Datetime(at)) if at.date.is_some() && at.time.is_none() => Ok(at.to_string()),
        Some(_) => Err("`graded_on` must be a date without quotes, as 2026-01-31".to_string()),
    }
}

/// Something in the declaration that does not hold.
struct Problem {
    key: &'static str,
    /// The area whose key it is, `None` for a key of the project.
    area: Option<String>,
    value: String,
    detail: String,
}

impl Problem {
    fn to_json(&self) -> JsonValue {
        json!({
            "key": self.key,
            "area": self.area,
            "value": self.value,
            "detail": self.detail,
        })
    }
}

/// What is wrong with the declaration, and the warnings beside it.
fn check(root: &Path, home: &DesignHome) -> Result<(Vec<Problem>, Vec<String>)> {
    const NO_FILE: &str = "no such file";
    const NO_MATCH: &str = "matches no file git tracks or would track";

    let is_file = |path: &str| root.join(canonical_path(path)).is_file();
    let mut found = Vec::new();
    let documents = std::iter::once(("document", &home.document))
        .chain(home.also.iter().map(|path| ("also", path)));
    for (key, path) in documents {
        if !is_file(path) {
            found.push(Problem {
                key,
                area: None,
                value: path.clone(),
                detail: NO_FILE.to_string(),
            });
        }
    }

    // A passage may stand in the document that is missing, so none is looked
    // for until all are there.
    let mut warnings = Vec::new();
    let mut table = None;
    if found.is_empty() {
        let documents = Documents::read(root, home)?;
        found.extend(passage_problems(home, &documents));
        table = match part_table(home, &documents) {
            Ok(table) => Some(table),
            Err(PartsUnread::Untold(warning)) => {
                warnings.push(warning);
                None
            }
            Err(PartsUnread::Wrong(problem)) => {
                found.push(problem);
                None
            }
        };
    }

    // A token file on disk needs no listing, so a generated one that git
    // ignores is still there.
    let tokens = home.tokens.iter().filter(|glob| !is_file(&glob.text));
    let unsettled: Vec<(&'static str, Option<&Area>, &PathGlob)> = tokens
        .map(|glob| ("tokens", None, glob))
        .chain(
            home.areas
                .iter()
                .flat_map(|area| area.paths.iter().map(move |g| ("paths", Some(area), g))),
        )
        .collect();
    if unsettled.is_empty() && table.is_none() {
        return Ok((found, warnings));
    }
    let files = listed_on_disk(root, &[])?.files;
    for (key, area, glob) in unsettled {
        if !files.iter().any(|file| glob.matches(file)) {
            let is_pattern = glob.text.contains(['*', '?', '[', '{']);
            found.push(Problem {
                key,
                area: area.map(|a| a.name.clone()),
                value: glob.text.clone(),
                detail: if area.is_some() || is_pattern {
                    NO_MATCH
                } else {
                    NO_FILE
                }
                .to_string(),
            });
        }
    }
    if let Some(table) = table {
        found.extend(part_problems(home, &table, &files));
    }
    Ok((found, warnings))
}

fn passage_problems(home: &DesignHome, documents: &Documents) -> Vec<Problem> {
    let named = |key, area: Option<&Area>, names: &[String]| {
        names
            .iter()
            .filter_map(|name| {
                let miss = documents.find(name).err()?;
                Some(Problem {
                    key,
                    area: area.map(|a| a.name.clone()),
                    value: name.clone(),
                    detail: miss.detail(),
                })
            })
            .collect::<Vec<_>>()
    };
    let mut found = named("core", None, &home.core);
    found.extend(named("firm", None, &home.firm));
    for area in &home.areas {
        found.extend(named("passages", Some(area), &area.passages));
    }
    found
}

/// Why the shared parts cannot be held against the document.
enum PartsUnread {
    /// The project has not written them down, which is a warning.
    Untold(String),
    Wrong(Problem),
}

fn part_table(
    home: &DesignHome,
    documents: &Documents,
) -> std::result::Result<PartTable, PartsUnread> {
    let title = parts::TITLE;
    let wrong = |detail: String| {
        PartsUnread::Wrong(Problem {
            key: "parts",
            area: None,
            value: title.to_string(),
            detail,
        })
    };
    let headed: Vec<&str> = documents.headed(title).iter().map(Found::text).collect();
    let table = PartTable::only(&headed).map_err(|none| match none {
        NoTable::Unwritten => PartsUnread::Untold(format!(
            "{} has no passage headed {title:?}, so the shared parts are not checked",
            home.document
        )),
        NoTable::Several(count) => wrong(format!("heads {count} passages")),
        NoTable::Tableless => {
            wrong("holds no table with the columns Job, Part, Not for and Use instead".to_string())
        }
    })?;
    if home.parts.is_empty() {
        return Err(PartsUnread::Untold(format!(
            "{CONFIG} has no `parts`, so the table under {title:?} is not checked"
        )));
    }
    Ok(table)
}

/// Where the table and the files matching `parts` differ.
fn part_problems(home: &DesignHome, table: &PartTable, files: &[String]) -> Vec<Problem> {
    let problem = |value: &str, detail: &str| Problem {
        key: "parts",
        area: None,
        value: value.to_string(),
        detail: detail.to_string(),
    };
    let stem = |file: &str| {
        Path::new(file)
            .file_stem()
            .map(|stem| stem.to_string_lossy().into_owned())
    };
    let shared: Vec<(&String, String)> = files
        .iter()
        .filter(|file| home.parts.iter().any(|glob| glob.matches(file)))
        .filter_map(|file| Some((file, stem(file)?)))
        .collect();
    let mut found = Vec::new();
    let mut listed: BTreeSet<&String> = BTreeSet::new();
    for row in &table.rows {
        if row.parts.is_empty() {
            let detail = "the row of this job names no part in backticks";
            found.push(problem(&row.job, detail));
        }
        for part in &row.parts {
            if listed.insert(part) && !shared.iter().any(|(_, stem)| stem == part) {
                found.push(problem(part, "no file matching `parts` has this stem"));
            }
        }
    }
    for (file, stem) in &shared {
        if !listed.contains(stem) && !table.internal.contains(stem) {
            let detail = "in no row of the \"Choosing a part\" table nor on its `Internal:` line";
            found.push(problem(file, detail));
        }
    }
    found
}
