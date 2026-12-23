//! Whether the fixtures a capture is made from still have the shape of the
//! real data: the same keys, holding values of the same JSON type.

use std::path::Path;

use serde_json::Value as JsonValue;

use super::{Entry, Report, load_json};
use crate::convert::json_type_name;
use crate::io::recorded_under_root;
use crate::repo_files::tracked_files;
use crate::ui_capture::{self, Shape};

/// Compare every `[[shapes]]` entry of the project's capture config under
/// `root`. What is found belongs to the capture as a whole, so no entry names
/// a state.
pub(super) fn check(root: &Path, report: &mut Report) {
    let shapes = match ui_capture::load_shapes(root) {
        Ok(shapes) => shapes,
        Err(reason) => return report.unreadable("", ui_capture::CONFIG, reason),
    };
    if shapes.is_empty() {
        return;
    }
    let files = match tracked_files(root, &[]) {
        Ok(listed) => listed.files,
        Err(e) => {
            let detail = format!("the fixtures of its `[[shapes]]` cannot be listed: {e:#}");
            return report.unreadable("", ui_capture::CONFIG, detail);
        }
    };
    for shape in &shapes {
        check_shape(root, shape, &files, report);
    }
}

fn check_shape(root: &Path, shape: &Shape, files: &[String], report: &mut Report) {
    // Git still lists a file deleted from the disk and not yet from the index.
    let fixtures: Vec<&String> = files
        .iter()
        .filter(|file| shape.fixture.is_match(file) && root.join(file).is_file())
        .collect();
    if fixtures.is_empty() {
        let detail = "no fixture matches, among the files git does not ignore";
        let glob = shape.fixture.glob().glob();
        report.faults.push(Entry::new("", "missing", glob, detail));
    }
    let Some(real) = read_json(root, &shape.real, report) else {
        return;
    };
    for file in fixtures {
        let Some(fixture) = read_json(root, file, report) else {
            continue;
        };
        let mut found = Vec::new();
        compare(&fixture, &real, &mut Vec::new(), &mut found);
        report
            .faults
            .extend(found.iter().map(|d| d.entry(file, &shape.real)));
    }
}

/// The JSON in the repo file `file`, or `None` once the report says why not.
fn read_json(root: &Path, file: &str, report: &mut Report) -> Option<JsonValue> {
    if !recorded_under_root(root, Path::new(file)) {
        report.unreadable("", file, "not a path inside this repository");
        return None;
    }
    match load_json(&root.join(file)) {
        Ok(Some(value)) => return Some(value),
        // Real data may be kept out of the repository, so its absence is told
        // and is no fault.
        Ok(None) => {
            let detail = "not there, so no fixture was compared with it";
            report
                .evidence
                .push(Entry::new("", "not-read", file, detail));
        }
        Err(reason) => report.unreadable("", file, reason),
    }
    None
}

#[derive(Clone, Copy, PartialEq)]
enum Step<'a> {
    Key(&'a str),
    Index(usize),
}

impl Step<'_> {
    /// Whether both lead to the same place once every element of an array is
    /// taken for one.
    fn alike(&self, other: &Self) -> bool {
        matches!((self, other), (Step::Index(_), Step::Index(_))) || self == other
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Problem {
    Missing,
    Unknown,
    Type {
        fixture: &'static str,
        real: &'static str,
    },
}

struct Difference<'a> {
    /// From the top of the document to the first value that differs so.
    path: Vec<Step<'a>>,
    problem: Problem,
    /// How many more elements of the same array differ in the same way.
    more: usize,
}

impl Difference<'_> {
    fn entry(&self, fixture: &str, real: &str) -> Entry {
        let mut detail = match self.problem {
            Problem::Missing => format!("missing, and {real} holds it"),
            Problem::Unknown => format!("not a key of {real}"),
            Problem::Type { fixture, real: was } => format!("{fixture}, and {was} in {real}"),
        };
        if self.more > 0 {
            detail.push_str(&format!("; the same at {} more", self.more));
        }
        let locator = if self.path.is_empty() {
            fixture.to_string()
        } else {
            format!("{fixture}: {}", path_text(&self.path))
        };
        Entry::new("", "shape", &locator, detail)
    }
}

/// `rows[2].title`, a key that would read as more than one step in quotes.
fn path_text(path: &[Step<'_>]) -> String {
    let mut text = String::new();
    for step in path {
        match step {
            Step::Index(at) => text.push_str(&format!("[{at}]")),
            Step::Key(key) if key.is_empty() || key.contains(['.', '[', ']', '"', ' ']) => {
                text.push_str(&format!("[{}]", JsonValue::from(*key)));
            }
            Step::Key(key) => {
                if !text.is_empty() {
                    text.push('.');
                }
                text.push_str(key);
            }
        }
    }
    text
}

/// Every element of a fixture's array is held against the first of the
/// sample's. `null` says nothing of a value's type, so on either side it
/// matches anything.
fn compare<'a>(
    fixture: &'a JsonValue,
    real: &'a JsonValue,
    path: &mut Vec<Step<'a>>,
    found: &mut Vec<Difference<'a>>,
) {
    match (fixture, real) {
        (JsonValue::Null, _) | (_, JsonValue::Null) => {}
        (JsonValue::Object(fixture), JsonValue::Object(real)) => {
            for (key, sample) in real {
                path.push(Step::Key(key));
                match fixture.get(key) {
                    Some(value) => compare(value, sample, path, found),
                    None => add(path, Problem::Missing, found),
                }
                path.pop();
            }
            for key in fixture.keys().filter(|key| !real.contains_key(*key)) {
                path.push(Step::Key(key));
                add(path, Problem::Unknown, found);
                path.pop();
            }
        }
        (JsonValue::Array(fixture), JsonValue::Array(real)) => {
            let Some(sample) = real.first() else {
                return;
            };
            for (at, value) in fixture.iter().enumerate() {
                path.push(Step::Index(at));
                compare(value, sample, path, found);
                path.pop();
            }
        }
        _ => {
            let (fixture, real) = (json_type_name(fixture), json_type_name(real));
            if fixture != real {
                add(path, Problem::Type { fixture, real }, found);
            }
        }
    }
}

/// One difference is one entry however many elements of an array repeat it, so
/// a renamed key in a long list does not bury the rest.
fn add<'a>(path: &[Step<'a>], problem: Problem, found: &mut Vec<Difference<'a>>) {
    let same = |d: &&mut Difference<'a>| {
        d.problem == problem
            && d.path.len() == path.len()
            && d.path.iter().zip(path).all(|(a, b)| a.alike(b))
    };
    match found.iter_mut().find(same) {
        Some(known) => known.more += 1,
        None => found.push(Difference {
            path: path.to_vec(),
            problem,
            more: 0,
        }),
    }
}
