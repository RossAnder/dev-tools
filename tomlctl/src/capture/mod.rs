//! Judging a capture directory: the pictures, grids, `geometry.json` and
//! `capture.json` a project's capture command wrote. The report keeps apart
//! what is wrong with the capture (`faults`), what is wrong with the screen
//! (`breaks`) and what is only told (`evidence`). Everything here only reads.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io::{ErrorKind as IoErrorKind, Read};
use std::path::{Path, PathBuf};

use anyhow::Result;
use serde_json::{Map, Value as JsonValue, json};

use crate::cli::{CaptureCheckArgs, CaptureOp};
use crate::errors::{ErrorKind, tagged_err};
use crate::io::{read_dir_sorted, repo_or_cwd_root};
use crate::output::print_json;

mod compare;
mod grid;
mod picture;
mod shapes;

const GEOMETRY: &str = "geometry.json";
const CAPTURE: &str = "capture.json";

/// The kinds of fault a critique goes by.
pub(crate) const MISSING: &str = "missing";
pub(crate) const UNREADABLE: &str = "unreadable";
/// The key `capture.json` lists them under too.
pub(crate) const COVERED: &str = "covered";
pub(crate) const DID_NOT_FIT: &str = "did-not-fit";

/// What the shipped `geometry-probe.js` and `geometry-walker.js` write as
/// `probe`: raised with each script's own version.
const WEB_PROBE: &str = "web-3";
const QML_PROBE: &str = "qml-2";

pub(crate) fn dispatch(op: CaptureOp) -> Result<()> {
    match op {
        CaptureOp::Check(args) => {
            let CaptureCheckArgs {
                dir,
                state,
                must_fit,
                against,
            } = args;
            let asked = Asked {
                dir,
                states: state,
                must_fit,
                against,
            };
            let report = check(&repo_or_cwd_root()?, &asked)?;
            print_json(&report.to_json())?;
            if !report.ok() {
                return Err(crate::invocation::ExitWith(1).into());
            }
        }
    }
    Ok(())
}

/// What to judge. A relative directory is taken from the repository root.
pub(crate) struct Asked {
    pub(crate) dir: PathBuf,
    /// By captured name; with none, every state found is judged.
    pub(crate) states: Vec<String>,
    /// Judged beside `states`, whatever `capture.json` says of their fit.
    pub(crate) must_fit: Vec<String>,
    /// An earlier capture to compare with.
    pub(crate) against: Option<PathBuf>,
}

/// One line of the report. `state` is empty when the whole capture is meant,
/// `locator` when the whole state is.
pub(crate) struct Entry {
    pub(crate) state: String,
    pub(crate) kind: String,
    pub(crate) locator: String,
    pub(crate) detail: String,
}

impl Entry {
    fn new(state: &str, kind: &str, locator: &str, detail: impl Into<String>) -> Self {
        Self {
            state: state.to_string(),
            kind: kind.to_string(),
            locator: locator.to_string(),
            detail: detail.into(),
        }
    }

    fn to_json(&self) -> JsonValue {
        json!({
            "state": self.state,
            "kind": self.kind,
            "locator": self.locator,
            "detail": self.detail,
        })
    }
}

#[derive(Default)]
pub(crate) struct Report {
    states: usize,
    pub(crate) faults: Vec<Entry>,
    pub(crate) breaks: Vec<Entry>,
    pub(crate) evidence: Vec<Entry>,
    /// `None` when no earlier capture was given to compare with.
    pub(crate) unchanged: Option<Vec<String>>,
}

impl Report {
    fn ok(&self) -> bool {
        self.faults.is_empty() && self.breaks.is_empty()
    }

    fn to_json(&self) -> JsonValue {
        let list = |entries: &[Entry]| entries.iter().map(Entry::to_json).collect::<Vec<_>>();
        let mut report = json!({
            "ok": self.ok(),
            "states": self.states,
            "faults": list(&self.faults),
            "breaks": list(&self.breaks),
            "evidence": list(&self.evidence),
        });
        if let Some(unchanged) = &self.unchanged {
            report["unchanged"] = json!(unchanged);
        }
        report
    }

    fn unreadable(&mut self, state: &str, file: &str, detail: impl Into<String>) {
        self.faults
            .push(Entry::new(state, UNREADABLE, file, detail));
    }
}

/// The files one state was captured to.
#[derive(Default)]
struct StateFiles {
    picture: Option<PathBuf>,
    grid: Option<PathBuf>,
}

/// One of the two JSON files keyed by state name.
enum Measured {
    Absent,
    /// Already reported.
    Unreadable,
    States(Map<String, JsonValue>),
}

fn check(root: &Path, asked: &Asked) -> Result<Report> {
    let mut report = measure(root, asked)?;
    shapes::check(root, &mut report);
    Ok(report)
}

/// The report on the capture alone. The project's `[[shapes]]` fixtures are no
/// part of it.
pub(crate) fn measure(root: &Path, asked: &Asked) -> Result<Report> {
    let dir = capture_dir(root, &asked.dir)?;
    let against = match &asked.against {
        Some(given) => Some(capture_dir(root, given)?),
        None => None,
    };
    let mut report = Report::default();
    check_states(&dir, against.as_deref(), asked, &mut report)?;
    Ok(report)
}

fn capture_dir(root: &Path, given: &Path) -> Result<PathBuf> {
    let dir = root.join(given);
    if !dir.is_dir() {
        let message = format!("capture directory does not exist: {}", dir.display());
        return Err(tagged_err(ErrorKind::NotFound, Some(dir), message));
    }
    Ok(dir)
}

fn check_states(
    dir: &Path,
    against: Option<&Path>,
    asked: &Asked,
    report: &mut Report,
) -> Result<()> {
    let files = state_files(dir)?;
    let mut names: BTreeSet<&str> = if asked.states.is_empty() {
        files.keys().map(String::as_str).collect()
    } else {
        asked.states.iter().map(String::as_str).collect()
    };
    // A state that must fit and was never captured must not pass unseen.
    names.extend(asked.must_fit.iter().map(String::as_str));

    report.states = names.len();
    if names.is_empty() {
        let detail = "the directory holds no picture and no grid";
        report.faults.push(Entry::new("", MISSING, "", detail));
        report.unchanged = against.map(|_| Vec::new());
        return Ok(());
    }
    let geometry = read_measured(dir, GEOMETRY, report);
    let capture = read_measured(dir, CAPTURE, report);
    if matches!(capture, Measured::Absent) {
        report.evidence.push(Entry::new(
            "",
            "not-read",
            CAPTURE,
            "not there, so size, fit, logged errors and covered content were not judged",
        ));
    }

    for &name in &names {
        let Some(found) = files.get(name) else {
            let detail = "no picture and no grid";
            report.faults.push(Entry::new(name, MISSING, "", detail));
            continue;
        };
        let picture = found
            .picture
            .as_deref()
            .and_then(|path| match png_size(path) {
                Ok(size) => Some(size),
                Err(reason) => {
                    report.unreadable(name, &format!("{name}.png"), reason);
                    None
                }
            });
        let grid = found
            .grid
            .as_deref()
            .and_then(|path| match fs::read_to_string(path) {
                Ok(text) => Some(text),
                Err(e) => {
                    report.unreadable(name, &format!("{name}.txt"), e.to_string());
                    None
                }
            });
        check_geometry(name, found.picture.is_some(), &geometry, report);
        let must_fit = asked.must_fit.iter().any(|s| s == name);
        check_measured(name, picture, must_fit, &capture, report);
        if let Some(text) = grid {
            // Beside a picture, `size` is in pixels and says nothing of the grid.
            let declared = match &capture {
                Measured::States(states) if found.picture.is_none() => {
                    states.get(name).and_then(|entry| pair(entry, "size"))
                }
                _ => None,
            };
            grid::check(name, &text, declared, report);
        }
    }
    if let Some(against) = against {
        let same = compare::unchanged(&names, &files, &geometry, against, report)?;
        report.unchanged = Some(same);
    }
    Ok(())
}

/// The states `dir` holds a picture or a grid of, by their captured names.
pub(crate) fn state_names(dir: &Path) -> Result<BTreeSet<String>> {
    Ok(state_files(dir)?.into_keys().collect())
}

/// The capture in `dir` cut to `states`: each file's name and bytes, the two
/// JSON files holding the keys of those states alone. A state that is not there
/// is left out.
pub(crate) fn files_of(dir: &Path, states: &[String]) -> Result<Vec<(String, Vec<u8>)>> {
    let unreadable = |path: PathBuf, reason: String| {
        let message = format!("{}: {reason}", path.display());
        tagged_err(ErrorKind::Validation, Some(path), message)
    };
    let held = state_files(dir)?;
    let mut files = Vec::new();
    for state in states {
        let Some(found) = held.get(state) else {
            continue;
        };
        for (path, extension) in [(&found.picture, "png"), (&found.grid, "txt")] {
            if let Some(path) = path {
                let bytes = fs::read(path).map_err(|e| unreadable(path.clone(), e.to_string()))?;
                files.push((format!("{state}.{extension}"), bytes));
            }
        }
    }
    for file in [GEOMETRY, CAPTURE] {
        let path = dir.join(file);
        let Some(mut keys) = read_states(&path).map_err(|e| unreadable(path, e))? else {
            continue;
        };
        keys.retain(|state, _| states.contains(state));
        files.push((file.to_string(), serde_json::to_vec_pretty(&keys)?));
    }
    Ok(files)
}

fn state_files(dir: &Path) -> Result<BTreeMap<String, StateFiles>> {
    let mut states: BTreeMap<String, StateFiles> = BTreeMap::new();
    for entry in read_dir_sorted(dir)? {
        let path = entry.path();
        let file = entry.file_name().to_string_lossy().into_owned();
        // Cut from the name, not `file_stem`, so a file called `.png` is no state.
        if let Some(state) = file.strip_suffix(".png").filter(|s| !s.is_empty()) {
            states.entry(state.to_string()).or_default().picture = Some(path);
        } else if let Some(state) = file.strip_suffix(".txt").filter(|s| !s.is_empty()) {
            states.entry(state.to_string()).or_default().grid = Some(path);
        }
    }
    Ok(states)
}

fn read_measured(dir: &Path, file: &str, report: &mut Report) -> Measured {
    match read_states(&dir.join(file)) {
        Ok(Some(states)) => Measured::States(states),
        Ok(None) => Measured::Absent,
        Err(reason) => {
            report.unreadable("", file, reason);
            Measured::Unreadable
        }
    }
}

/// The object keyed by state name at `path`, `None` when there is no file.
fn read_states(path: &Path) -> std::result::Result<Option<Map<String, JsonValue>>, String> {
    match load_json(path)? {
        Some(JsonValue::Object(states)) => Ok(Some(states)),
        Some(_) => Err("not an object keyed by state name".to_string()),
        None => Ok(None),
    }
}

/// The JSON value in the file at `path`, `None` when there is no file, or why it
/// cannot be read.
fn load_json(path: &Path) -> std::result::Result<Option<JsonValue>, String> {
    match fs::read(path) {
        Ok(bytes) => serde_json::from_slice(&bytes)
            .map(Some)
            .map_err(|e| e.to_string()),
        Err(e) if e.kind() == IoErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}

/// A picture's own width and height, from the IHDR chunk the PNG format puts
/// first: an 8-byte signature, the chunk's length and name, then both sizes as
/// big-endian 32-bit numbers.
fn png_size(path: &Path) -> std::result::Result<(u32, u32), String> {
    let mut head = Vec::with_capacity(24);
    fs::File::open(path)
        .and_then(|file| file.take(24).read_to_end(&mut head))
        .map_err(|e| e.to_string())?;
    if head.len() < 24 || !head.starts_with(b"\x89PNG\r\n\x1a\n") || &head[12..16] != b"IHDR" {
        return Err("not a PNG picture".to_string());
    }
    let number =
        |at: usize| u32::from_be_bytes([head[at], head[at + 1], head[at + 2], head[at + 3]]);
    Ok((number(16), number(20)))
}

/// The state's `geometry.json` entries as breaks. Only a picture owes a key; a
/// grid that carries one is read the same way.
fn check_geometry(name: &str, is_picture: bool, geometry: &Measured, report: &mut Report) {
    let states = match geometry {
        Measured::States(states) => Some(states),
        Measured::Absent => None,
        Measured::Unreadable => return,
    };
    let Some(value) = states.and_then(|s| s.get(name)) else {
        if is_picture {
            let detail = if states.is_some() {
                "no key in geometry.json"
            } else {
                "no key, since there is no geometry.json"
            };
            report
                .faults
                .push(Entry::new(name, MISSING, GEOMETRY, detail));
        }
        return;
    };
    let Some(found) = value.as_array() else {
        report.unreadable(name, GEOMETRY, "the state's value is not an array");
        return;
    };
    for item in found {
        match (text(item, "kind"), located(item)) {
            (Some(kind), Some((locator, detail))) => {
                report.breaks.push(Entry::new(name, kind, locator, detail));
            }
            _ => report.unreadable(
                name,
                GEOMETRY,
                format!("an entry without a `kind`, `locator` and `detail` text: {item}"),
            ),
        }
    }
}

/// Everything `capture.json` says of one state, `picture` being the size its
/// PNG was measured at.
fn check_measured(
    name: &str,
    picture: Option<(u32, u32)>,
    must_fit_asked: bool,
    capture: &Measured,
    report: &mut Report,
) {
    let entry = match capture {
        Measured::States(states) => states.get(name),
        Measured::Absent => None,
        Measured::Unreadable => return,
    };
    let Some(entry) = entry else {
        if matches!(capture, Measured::States(_)) {
            let detail = "no key in capture.json";
            report
                .evidence
                .push(Entry::new(name, "not-read", CAPTURE, detail));
        }
        if must_fit_asked {
            fit_unknown(name, report);
        }
        return;
    };
    if !entry.is_object() {
        report.unreadable(name, CAPTURE, "the state's value is not an object");
        return;
    }

    let size = pair(entry, "size");
    match (size, picture) {
        (None, _) => report.unreadable(name, CAPTURE, "`size` is not two numbers"),
        (Some((w, h)), Some((pw, ph))) if (f64::from(pw), f64::from(ph)) != (w, h) => {
            let detail = format!("picture is {pw}x{ph}, declared {w}x{h}");
            report.faults.push(Entry::new(name, "size", "", detail));
        }
        _ => {}
    }

    let must_fit = match entry.get("must_fit") {
        None => false,
        Some(JsonValue::Bool(b)) => *b,
        Some(_) => {
            report.unreadable(name, CAPTURE, "`must_fit` is not true or false");
            false
        }
    };
    let content = pair(entry, "content");
    if entry.get("content").is_some() && content.is_none() {
        report.unreadable(name, CAPTURE, "`content` is not two numbers");
    } else if must_fit || must_fit_asked {
        match (size, content) {
            // A layout may measure a fraction of a pixel over, which nobody sees.
            (Some((w, h)), Some((cw, ch))) if cw - w >= 1.0 || ch - h >= 1.0 => {
                let detail = format!("content is {cw}x{ch}, its window {w}x{h}");
                report
                    .faults
                    .push(Entry::new(name, DID_NOT_FIT, "", detail));
            }
            (Some(_), None) => fit_unknown(name, report),
            _ => {}
        }
    }

    for error in listed(name, entry, "errors", report) {
        let detail = error
            .as_str()
            .map_or_else(|| error.to_string(), str::to_string);
        report
            .faults
            .push(Entry::new(name, "error-logged", "", detail));
    }
    let covered = located_entries(name, entry, COVERED, report);
    report.faults.extend(covered);
    for key in ["alignment", "truncated"] {
        let told = located_entries(name, entry, key, report);
        report.evidence.extend(told);
    }
    match entry.get("probe") {
        None => {}
        Some(JsonValue::String(probe)) => check_probe(name, probe, report),
        Some(_) => report.unreadable(name, CAPTURE, "`probe` is not text"),
    }
}

/// Tells of a state measured by an older copy of a shipped script. A script of
/// the project's own, under another name, has nothing to be compared with.
fn check_probe(name: &str, probe: &str, report: &mut Report) {
    let Some((script, version)) = probe_version(probe) else {
        return;
    };
    for shipped in [WEB_PROBE, QML_PROBE] {
        if probe_version(shipped).is_some_and(|(s, newest)| s == script && version < newest) {
            let detail = format!("measured by {probe}, and the shipped script is {shipped}");
            report
                .evidence
                .push(Entry::new(name, "old-probe", "", detail));
        }
    }
}

/// `web-3` as `("web", 3)`.
fn probe_version(probe: &str) -> Option<(&str, u32)> {
    let (script, version) = probe.rsplit_once('-')?;
    Some((script, version.parse().ok()?))
}

fn fit_unknown(name: &str, report: &mut Report) {
    let detail =
        "the state must fit its window, and capture.json holds no `content` to judge it by";
    report
        .evidence
        .push(Entry::new(name, "not-read", CAPTURE, detail));
}

/// The array at `key`, empty when the key is absent; anything else there is a
/// fault.
fn listed<'a>(name: &str, entry: &'a JsonValue, key: &str, report: &mut Report) -> &'a [JsonValue] {
    match entry.get(key) {
        None => &[],
        Some(JsonValue::Array(items)) => items,
        Some(_) => {
            report.unreadable(name, CAPTURE, format!("`{key}` is not an array"));
            &[]
        }
    }
}

/// The `{locator, detail}` items at `key`, as entries of the kind `key` names.
fn located_entries(name: &str, entry: &JsonValue, key: &str, report: &mut Report) -> Vec<Entry> {
    let mut entries = Vec::new();
    for item in listed(name, entry, key, report) {
        match located(item) {
            Some((locator, detail)) => entries.push(Entry::new(name, key, locator, detail)),
            None => report.unreadable(
                name,
                CAPTURE,
                format!("a `{key}` item without a `locator` and `detail` text: {item}"),
            ),
        }
    }
    entries
}

fn located(item: &JsonValue) -> Option<(&str, &str)> {
    Some((text(item, "locator")?, text(item, "detail")?))
}

fn text<'a>(item: &'a JsonValue, key: &str) -> Option<&'a str> {
    item.get(key)?.as_str()
}

fn pair(entry: &JsonValue, key: &str) -> Option<(f64, f64)> {
    match entry.get(key)?.as_array()?.as_slice() {
        [w, h] => Some((w.as_f64()?, h.as_f64()?)),
        _ => None,
    }
}
