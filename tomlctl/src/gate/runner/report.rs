//! Readers for the report files a runner writes when its console log does not
//! list the tests it ran: JUnit XML, TRX and vitest JSON.
//!
//! The two XML formats are read by a small reader that follows elements,
//! attributes, the five predefined entities and character references, and
//! skips text, comments, CDATA and processing instructions. Anything else it
//! meets, a document type declaration or an unbalanced tag above all, is an
//! error with the byte offset where reading stopped, never a shorter list.
//! Each case comes back as raw fields; an adapter turns them into its runner's
//! test id.

use std::collections::BTreeMap;
use std::fmt;
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::ReportFormat;

/// How one test case of a report ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Outcome {
    Passed,
    Failed,
    Skipped,
}

/// One test case of a report, its fields as the report gives them.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct ReportCase {
    /// The case's source file, from the case or its nearest suite that names
    /// one; none in TRX.
    pub(crate) file: Option<String>,
    /// The enclosing suite names, outermost first.
    pub(crate) suites: Vec<String>,
    /// JUnit's `classname`; none in the other formats.
    pub(crate) classname: Option<String>,
    pub(crate) name: String,
    pub(crate) outcome: Outcome,
    /// Seconds the case took: JUnit's `time`, TRX's `duration`, vitest's
    /// `duration` in milliseconds; none when the report gives none it reads.
    pub(crate) duration_s: Option<f64>,
    /// TRX's fully qualified name, the `className` and `name` of the
    /// `TestMethod` whose `UnitTest` id is the result's `testId`, joined by
    /// `.`; none in the other formats or when the report defines no such test.
    pub(crate) qualified: Option<String>,
    /// TRX's assembly the test ran from: its `UnitTest`'s `storage`, else its
    /// `TestMethod`'s `codeBase`.
    pub(crate) storage: Option<String>,
}

/// The summed duration of the failed cases of the report at `path` that give
/// one, a lower bound when some do not; none when the report cannot be read
/// or no failed case gives a duration.
pub(crate) fn failed_duration_s(path: &Path, format: ReportFormat) -> Option<f64> {
    let cases = read_report(path, format).ok()?;
    cases
        .iter()
        .filter(|case| case.outcome == Outcome::Failed)
        .filter_map(|case| case.duration_s)
        .reduce(|sum, duration| sum + duration)
}

/// Where in a report reading stopped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Location {
    /// The file could not be read at all.
    File,
    Byte(usize),
    /// A JSON pointer, for a vitest report that parses but lacks a field.
    Pointer(String),
}

#[derive(Debug)]
pub(crate) struct ReportError {
    pub(crate) path: PathBuf,
    pub(crate) location: Location,
    pub(crate) reason: String,
}

impl fmt::Display for ReportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let path = self.path.display();
        match &self.location {
            Location::File => write!(f, "{path}: {}", self.reason),
            Location::Byte(offset) => write!(f, "{path}: at byte {offset}: {}", self.reason),
            Location::Pointer(pointer) => write!(f, "{path}: at {pointer}: {}", self.reason),
        }
    }
}

impl std::error::Error for ReportError {}

/// Why a console report is refused rather than read as holding no case.
const CONSOLE: &str = "a console report is no file: its ids are the lines the runner prints \
                       to its log, which parse_log reads";

/// The cases of the report at `path`, read as `format`. A directory is read as
/// every file of the format's extension directly inside it, their cases in
/// file-name order, since a solution writes one report per project; one that
/// holds none, or any file that cannot be read, is an error. A console report
/// is refused without reading `path`.
pub(crate) fn read_report(
    path: &Path,
    format: ReportFormat,
) -> Result<Vec<ReportCase>, ReportError> {
    if format == ReportFormat::Console {
        return Err(ReportError {
            path: path.to_path_buf(),
            location: Location::File,
            reason: CONSOLE.to_string(),
        });
    }
    if path.is_dir() {
        return read_report_dir(path, format);
    }
    read_report_file(path, format)
}

/// The extension a file of `format` takes in a report directory.
fn extension(format: ReportFormat) -> &'static str {
    match format {
        ReportFormat::Junit => "xml",
        ReportFormat::Trx => "trx",
        ReportFormat::VitestJson | ReportFormat::Console => "json",
    }
}

fn read_report_dir(dir: &Path, format: ReportFormat) -> Result<Vec<ReportCase>, ReportError> {
    let refused = |reason: String| ReportError {
        path: dir.to_path_buf(),
        location: Location::File,
        reason,
    };
    let wanted = extension(format);
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir)
        .map_err(|error| refused(format!("cannot read the report directory: {error}")))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|file| {
            file.is_file()
                && file
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case(wanted))
        })
        .collect();
    if files.is_empty() {
        return Err(refused(format!(
            "the report directory holds no `.{wanted}` file"
        )));
    }
    files.sort();
    let mut cases = Vec::new();
    for file in &files {
        cases.extend(read_report_file(file, format)?);
    }
    Ok(cases)
}

fn read_report_file(path: &Path, format: ReportFormat) -> Result<Vec<ReportCase>, ReportError> {
    let bytes = std::fs::read(path).map_err(|error| ReportError {
        path: path.to_path_buf(),
        location: Location::File,
        reason: format!("cannot read the report: {error}"),
    })?;
    parse_report(&bytes, format).map_err(|(location, reason)| ReportError {
        path: path.to_path_buf(),
        location,
        reason,
    })
}

type Failure = (Location, String);

fn parse_report(bytes: &[u8], format: ReportFormat) -> Result<Vec<ReportCase>, Failure> {
    match format {
        ReportFormat::Junit => junit(&xml_events(bytes)?),
        ReportFormat::Trx => trx(&xml_events(bytes)?),
        ReportFormat::VitestJson => vitest(bytes),
        ReportFormat::Console => Err((Location::File, CONSOLE.to_string())),
    }
}

fn at(offset: usize, reason: impl Into<String>) -> Failure {
    (Location::Byte(offset), reason.into())
}

/// A start tag, with its local name (any prefix dropped) and its attributes
/// unescaped.
#[derive(Debug)]
struct Element {
    name: String,
    attrs: Vec<(String, String)>,
    offset: usize,
}

impl Element {
    fn attr(&self, name: &str) -> Option<&str> {
        self.attrs
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.as_str())
    }
}

#[derive(Debug)]
enum Event {
    Start(Element),
    End,
}

fn is_space(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\r' | b'\n')
}

fn is_name_byte(byte: u8) -> bool {
    !is_space(byte) && !matches!(byte, b'/' | b'>' | b'<' | b'=' | b'"' | b'\'')
}

/// The start and end tags of a well-formed document, an empty-element tag
/// yielding both.
fn xml_events(bytes: &[u8]) -> Result<Vec<Event>, Failure> {
    let text = std::str::from_utf8(bytes)
        .map_err(|error| at(error.valid_up_to(), "the report is not UTF-8"))?;
    let mut pos = if text.starts_with('\u{FEFF}') { 3 } else { 0 };
    let mut events = Vec::new();
    let mut open: Vec<(&str, usize)> = Vec::new();
    let mut root_seen = false;
    loop {
        let next = memchr::memchr(b'<', &bytes[pos..]).map(|i| pos + i);
        let text_end = next.unwrap_or(bytes.len());
        if open.is_empty()
            && let Some(i) = bytes[pos..text_end].iter().position(|b| !is_space(*b))
        {
            return Err(at(pos + i, "text outside the root element"));
        }
        let Some(start) = next else { break };
        pos = start;
        let rest = &text[pos..];
        if rest.starts_with("<?") {
            pos = skip_past(text, pos + 2, "?>", "processing instruction")?;
        } else if rest.starts_with("<!--") {
            pos = skip_past(text, pos + 4, "-->", "comment")?;
        } else if rest.starts_with("<![CDATA[") {
            if open.is_empty() {
                return Err(at(pos, "a CDATA section outside the root element"));
            }
            pos = skip_past(text, pos + 9, "]]>", "CDATA section")?;
        } else if rest.starts_with("<!") {
            return Err(at(
                pos,
                "a document type declaration, which this reader does not follow",
            ));
        } else if rest.starts_with("</") {
            let (name, after) = read_name(bytes, pos + 2)?;
            let close = skip_spaces(bytes, after);
            if bytes.get(close) != Some(&b'>') {
                return Err(at(close, format!("the end tag </{name}> is not closed")));
            }
            match open.pop() {
                Some((expected, _)) if expected == name => {}
                Some((expected, _)) => {
                    return Err(at(
                        pos,
                        format!("the end tag </{name}> closes <{expected}>"),
                    ));
                }
                None => return Err(at(pos, format!("the end tag </{name}> closes nothing"))),
            }
            events.push(Event::End);
            pos = close + 1;
        } else {
            if open.is_empty() && root_seen {
                return Err(at(pos, "a second root element"));
            }
            let tag = pos;
            let (name, mut cursor) = read_name(bytes, pos + 1)?;
            let mut attrs: Vec<(String, String)> = Vec::new();
            let empty = loop {
                let spaced = cursor;
                cursor = skip_spaces(bytes, cursor);
                match bytes.get(cursor) {
                    None => return Err(at(cursor, format!("the report ends inside <{name}>"))),
                    Some(b'>') => break false,
                    Some(b'/') if bytes.get(cursor + 1) == Some(&b'>') => break true,
                    Some(_) if cursor == spaced => {
                        return Err(at(cursor, format!("a malformed attribute in <{name}>")));
                    }
                    Some(_) => {
                        let (key, value, after) = read_attr(text, cursor)?;
                        if attrs.iter().any(|(seen, _)| *seen == key) {
                            return Err(at(cursor, format!("the attribute {key} is repeated")));
                        }
                        attrs.push((key, value));
                        cursor = after;
                    }
                }
            };
            root_seen = true;
            events.push(Event::Start(Element {
                name: local(name).to_string(),
                attrs,
                offset: tag,
            }));
            if empty {
                events.push(Event::End);
                pos = cursor + 2;
            } else {
                open.push((name, tag));
                pos = cursor + 1;
            }
        }
    }
    if let Some((name, _)) = open.last() {
        return Err(at(
            bytes.len(),
            format!("the report ends inside <{name}>, so it is truncated"),
        ));
    }
    if !root_seen {
        return Err(at(bytes.len(), "the report holds no element"));
    }
    Ok(events)
}

fn local(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

fn skip_spaces(bytes: &[u8], mut pos: usize) -> usize {
    while bytes.get(pos).is_some_and(|b| is_space(*b)) {
        pos += 1;
    }
    pos
}

fn skip_past(text: &str, from: usize, end: &str, what: &str) -> Result<usize, Failure> {
    text[from..]
        .find(end)
        .map(|i| from + i + end.len())
        .ok_or_else(|| at(from, format!("the report ends inside a {what}")))
}

fn read_name(bytes: &[u8], from: usize) -> Result<(&str, usize), Failure> {
    let len = bytes[from..]
        .iter()
        .position(|b| !is_name_byte(*b))
        .unwrap_or(bytes.len() - from);
    if len == 0 {
        return Err(at(from, "a tag or attribute with no name"));
    }
    // Only ASCII bytes end a name, so the slice is on character boundaries.
    let name = std::str::from_utf8(&bytes[from..from + len]).expect("checked as UTF-8");
    Ok((name, from + len))
}

/// The attribute at `from`: its name, its unescaped value and the offset after
/// its closing quote.
fn read_attr(text: &str, from: usize) -> Result<(String, String, usize), Failure> {
    let bytes = text.as_bytes();
    let (name, after) = read_name(bytes, from)?;
    let equals = skip_spaces(bytes, after);
    if bytes.get(equals) != Some(&b'=') {
        return Err(at(equals, format!("the attribute {name} has no value")));
    }
    let open = skip_spaces(bytes, equals + 1);
    let quote = match bytes.get(open) {
        Some(q @ (b'"' | b'\'')) => *q,
        None => return Err(at(open, "the report ends inside a tag")),
        Some(_) => return Err(at(open, format!("the value of {name} is not quoted"))),
    };
    let start = open + 1;
    let Some(len) = memchr::memchr(quote, &bytes[start..]) else {
        return Err(at(start, format!("the value of {name} is not closed")));
    };
    let value = unescape(&text[start..start + len], start)?;
    Ok((name.to_string(), value, start + len + 1))
}

/// An attribute value with its references replaced and its line breaks and
/// tabs turned into spaces, as an XML processor normalises it.
fn unescape(raw: &str, base: usize) -> Result<String, Failure> {
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.char_indices().peekable();
    while let Some((i, c)) = chars.next() {
        match c {
            '<' => return Err(at(base + i, "a < inside an attribute value")),
            '\r' => {
                chars.next_if(|(_, next)| *next == '\n');
                out.push(' ');
            }
            '\t' | '\n' => out.push(' '),
            '&' => {
                let Some(len) = raw[i..].find(';') else {
                    return Err(at(base + i, "a reference with no closing ;"));
                };
                let entity = &raw[i + 1..i + len];
                out.push(reference(entity).ok_or_else(|| {
                    at(
                        base + i,
                        format!("the reference &{entity}; is not one this reader follows"),
                    )
                })?);
                while chars.next_if(|(j, _)| *j <= i + len).is_some() {}
            }
            _ => out.push(c),
        }
    }
    Ok(out)
}

fn reference(entity: &str) -> Option<char> {
    let code = match entity {
        "lt" => return Some('<'),
        "gt" => return Some('>'),
        "amp" => return Some('&'),
        "quot" => return Some('"'),
        "apos" => return Some('\''),
        _ => match entity.strip_prefix("#x") {
            Some(hex) => u32::from_str_radix(hex, 16).ok()?,
            None => entity.strip_prefix('#')?.parse().ok()?,
        },
    };
    char::from_u32(code).filter(|c| *c != '\0')
}

enum Frame {
    Suite { name: String, file: Option<String> },
    Case(ReportCase),
    Other,
}

fn junit(events: &[Event]) -> Result<Vec<ReportCase>, Failure> {
    let mut cases = Vec::new();
    let mut stack: Vec<Frame> = Vec::new();
    for event in events {
        match event {
            Event::Start(element) => {
                let name = element.name.as_str();
                if stack.is_empty() && !matches!(name, "testsuites" | "testsuite") {
                    return Err(at(
                        element.offset,
                        format!("the root element is <{name}>, not <testsuites> or <testsuite>"),
                    ));
                }
                let in_case = stack.iter().any(|frame| matches!(frame, Frame::Case(_)));
                let frame = match name {
                    "testsuite" if !in_case => Frame::Suite {
                        name: element.attr("name").unwrap_or_default().to_string(),
                        file: element.attr("file").map(str::to_string),
                    },
                    "testcase" if !in_case => Frame::Case(junit_case(element, &stack)?),
                    "failure" | "error" | "skipped" => {
                        if let Some(Frame::Case(case)) = stack.last_mut() {
                            case.outcome = match (case.outcome, name) {
                                (_, "failure" | "error") | (Outcome::Failed, _) => Outcome::Failed,
                                _ => Outcome::Skipped,
                            };
                        }
                        Frame::Other
                    }
                    _ => Frame::Other,
                };
                stack.push(frame);
            }
            Event::End => {
                if let Some(Frame::Case(case)) = stack.pop() {
                    cases.push(case);
                }
            }
        }
    }
    Ok(cases)
}

fn junit_case(element: &Element, stack: &[Frame]) -> Result<ReportCase, Failure> {
    let Some(name) = element.attr("name") else {
        return Err(at(element.offset, "a <testcase> with no name"));
    };
    let suites = stack.iter().filter_map(|frame| match frame {
        Frame::Suite { name, file } => Some((name, file)),
        _ => None,
    });
    let file = element.attr("file").map(str::to_string).or_else(|| {
        suites
            .clone()
            .filter_map(|(_, file)| file.clone())
            .next_back()
    });
    Ok(ReportCase {
        file,
        suites: suites.map(|(name, _)| name.clone()).collect(),
        classname: element.attr("classname").map(str::to_string),
        name: name.to_string(),
        outcome: Outcome::Passed,
        duration_s: element.attr("time").and_then(seconds),
        qualified: None,
        storage: None,
    })
}

/// A non-negative, finite number of seconds.
fn seconds(text: &str) -> Option<f64> {
    text.trim()
        .parse::<f64>()
        .ok()
        .filter(|s| s.is_finite() && *s >= 0.0)
}

/// A TRX `duration`, a .NET time span `[d.]hh:mm:ss[.fffffff]`, in seconds.
fn time_span(text: &str) -> Option<f64> {
    let mut parts = text.trim().split(':');
    let (hours, minutes, secs) = (parts.next()?, parts.next()?, parts.next()?);
    if parts.next().is_some() {
        return None;
    }
    let (days, hours) = match hours.split_once('.') {
        Some((days, hours)) => (days.parse::<u64>().ok()?, hours),
        None => (0, hours),
    };
    let hours = hours.parse::<u64>().ok()?;
    let minutes = minutes.parse::<u64>().ok()?;
    let whole = (days * 24 + hours) * 3600 + minutes * 60;
    Some(whole as f64 + seconds(secs)?)
}

/// The qualified name and assembly of each `UnitTest` id a TRX report
/// defines. VSTest writes the definitions after the results, so they are read
/// first.
fn trx_definitions(events: &[Event]) -> BTreeMap<String, (Option<String>, Option<String>)> {
    let mut definitions = BTreeMap::new();
    let mut current: Option<(String, Option<String>)> = None;
    for event in events {
        let Event::Start(element) = event else {
            continue;
        };
        match element.name.as_str() {
            "UnitTest" => {
                current = element
                    .attr("id")
                    .map(|id| (id.to_string(), element.attr("storage").map(str::to_string)));
            }
            "TestMethod" => {
                let Some((id, storage)) = current.take() else {
                    continue;
                };
                let qualified = match (element.attr("className"), element.attr("name")) {
                    (Some(class), Some(name)) if !class.is_empty() && !name.is_empty() => {
                        Some(format!("{class}.{name}"))
                    }
                    _ => None,
                };
                let storage = storage.or_else(|| element.attr("codeBase").map(str::to_string));
                definitions.insert(id, (qualified, storage));
            }
            _ => {}
        }
    }
    definitions
}

fn trx(events: &[Event]) -> Result<Vec<ReportCase>, Failure> {
    let definitions = trx_definitions(events);
    let mut cases = Vec::new();
    for (index, event) in events.iter().enumerate() {
        let Event::Start(element) = event else {
            continue;
        };
        if index == 0 && element.name != "TestRun" {
            return Err(at(
                element.offset,
                format!("the root element is <{}>, not <TestRun>", element.name),
            ));
        }
        if element.name != "UnitTestResult" {
            continue;
        }
        let (Some(name), Some(outcome)) = (element.attr("testName"), element.attr("outcome"))
        else {
            return Err(at(
                element.offset,
                "a <UnitTestResult> without testName or outcome",
            ));
        };
        let outcome = match outcome {
            "Passed" | "PassedButRunAborted" | "Warning" | "Completed" => Outcome::Passed,
            "Failed" | "Error" | "Timeout" | "Aborted" | "Disconnected" | "InProgress" => {
                Outcome::Failed
            }
            "NotExecuted" | "Inconclusive" | "NotRunnable" | "Pending" => Outcome::Skipped,
            other => {
                return Err(at(
                    element.offset,
                    format!("the outcome {other} is not one this reader knows"),
                ));
            }
        };
        let (qualified, storage) = element
            .attr("testId")
            .and_then(|id| definitions.get(id))
            .cloned()
            .unwrap_or_default();
        cases.push(ReportCase {
            file: None,
            suites: Vec::new(),
            classname: None,
            name: name.to_string(),
            outcome,
            duration_s: element.attr("duration").and_then(time_span),
            qualified,
            storage,
        });
    }
    Ok(cases)
}

fn vitest(bytes: &[u8]) -> Result<Vec<ReportCase>, Failure> {
    let root: Value = serde_json::from_slice(bytes).map_err(|error| {
        let offset = byte_offset(bytes, error.line(), error.column());
        at(offset, format!("the report is not JSON: {error}"))
    })?;
    let missing = |pointer: String, what: &str| {
        (
            Location::Pointer(pointer),
            format!("the report has no {what} there"),
        )
    };
    let files = root
        .get("testResults")
        .and_then(Value::as_array)
        .ok_or_else(|| missing(String::new(), "testResults array"))?;
    let mut cases = Vec::new();
    for (f, file) in files.iter().enumerate() {
        let here = format!("/testResults/{f}");
        let path = file
            .get("name")
            .and_then(Value::as_str)
            .ok_or_else(|| missing(here.clone(), "name string"))?;
        let results = file
            .get("assertionResults")
            .and_then(Value::as_array)
            .ok_or_else(|| missing(here.clone(), "assertionResults array"))?;
        for (a, result) in results.iter().enumerate() {
            let here = format!("{here}/assertionResults/{a}");
            let suites = result
                .get("ancestorTitles")
                .and_then(Value::as_array)
                .and_then(|titles| {
                    titles
                        .iter()
                        .map(|title| title.as_str().map(str::to_string))
                        .collect::<Option<Vec<_>>>()
                })
                .ok_or_else(|| missing(here.clone(), "ancestorTitles array of strings"))?;
            let name = result
                .get("title")
                .and_then(Value::as_str)
                .ok_or_else(|| missing(here.clone(), "title string"))?;
            let outcome = match result.get("status").and_then(Value::as_str) {
                Some("passed") => Outcome::Passed,
                Some("failed") => Outcome::Failed,
                Some("skipped" | "pending" | "todo" | "disabled") => Outcome::Skipped,
                _ => return Err(missing(here, "status this reader knows")),
            };
            cases.push(ReportCase {
                file: Some(path.to_string()),
                suites,
                classname: None,
                name: name.to_string(),
                outcome,
                duration_s: result
                    .get("duration")
                    .and_then(Value::as_f64)
                    .filter(|ms| ms.is_finite() && *ms >= 0.0)
                    .map(|ms| ms / 1000.0),
                qualified: None,
                storage: None,
            });
        }
    }
    Ok(cases)
}

/// The byte offset of serde_json's one-based line and column, clamped to the
/// input.
fn byte_offset(bytes: &[u8], line: usize, column: usize) -> usize {
    let line_start = if line <= 1 {
        0
    } else {
        memchr::memchr_iter(b'\n', bytes)
            .nth(line - 2)
            .map_or(bytes.len(), |i| i + 1)
    };
    (line_start + column.saturating_sub(1)).min(bytes.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fixture(name: &str) -> PathBuf {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures/gate_runner/report")
            .join(name)
    }

    /// The fixture's cases with their durations and TRX definitions dropped,
    /// which `each_format_gives_each_case_its_duration` and
    /// `a_trx_result_is_joined_to_its_definition_by_test_id` check on their own.
    fn read(name: &str, format: ReportFormat) -> Vec<ReportCase> {
        read_report(&fixture(name), format)
            .expect("the fixture reads")
            .into_iter()
            .map(|case| ReportCase {
                duration_s: None,
                qualified: None,
                storage: None,
                ..case
            })
            .collect()
    }

    fn durations(name: &str, format: ReportFormat) -> Vec<Option<f64>> {
        read_report(&fixture(name), format)
            .expect("the fixture reads")
            .into_iter()
            .map(|case| case.duration_s)
            .collect()
    }

    #[test]
    fn each_format_gives_each_case_its_duration() {
        assert_eq!(
            durations("junit-bun-nested.xml", ReportFormat::Junit),
            [
                Some(0.001),
                Some(0.002),
                Some(0.0),
                Some(0.001),
                Some(0.001)
            ]
        );
        assert_eq!(
            durations("tests.trx", ReportFormat::Trx),
            [Some(0.001), Some(0.002), Some(0.0)]
        );
        let vitest = durations("vitest.json", ReportFormat::VitestJson);
        assert_eq!(vitest[..2], [Some(0.002), Some(0.003)]);
        assert_eq!(time_span("1.02:03:04.5"), Some(93_784.5));
        assert_eq!(time_span("00:01:30"), Some(90.0));
        assert_eq!(time_span("90"), None);
        assert_eq!(seconds("-1"), None);
    }

    #[test]
    fn the_failed_duration_sums_the_failed_cases_alone() {
        let sum = failed_duration_s(&fixture("junit-bun-nested.xml"), ReportFormat::Junit);
        assert_eq!(sum, Some(0.002));
        let sum = failed_duration_s(&fixture("tests.trx"), ReportFormat::Trx);
        assert_eq!(sum, Some(0.002));
        let missing = fixture("no-such-report.xml");
        assert_eq!(failed_duration_s(&missing, ReportFormat::Junit), None);
    }

    fn case(
        file: Option<&str>,
        suites: &[&str],
        classname: Option<&str>,
        name: &str,
        outcome: Outcome,
    ) -> ReportCase {
        ReportCase {
            file: file.map(str::to_string),
            suites: suites.iter().map(|s| s.to_string()).collect(),
            classname: classname.map(str::to_string),
            name: name.to_string(),
            outcome,
            duration_s: None,
            qualified: None,
            storage: None,
        }
    }

    #[test]
    fn a_trx_result_is_joined_to_its_definition_by_test_id() {
        let text = br#"<TestRun><Results>
            <UnitTestResult testId="t2" testName="Ns.C.M(x: 1)" outcome="Passed"/>
            <UnitTestResult testId="t9" testName="Ns.C.Gone" outcome="Failed"/>
            <UnitTestResult testName="Ns.C.NoId" outcome="Passed"/>
          </Results><TestDefinitions>
            <UnitTest id="t1" storage="c:\b\one.dll"><TestMethod className="Ns.B" name="N"/></UnitTest>
            <UnitTest id="t2" storage="c:\b\app.tests.dll">
              <Execution id="e"/><TestMethod codeBase="ignored.dll" className="Ns.C" name="M"/>
            </UnitTest>
            <UnitTest id="t3"><TestMethod codeBase="/b/Code.dll" className="Ns.D" name="K"/></UnitTest>
          </TestDefinitions></TestRun>"#;
        let joined: Vec<(Option<String>, Option<String>)> = parse_report(text, ReportFormat::Trx)
            .unwrap()
            .into_iter()
            .map(|case| (case.qualified, case.storage))
            .collect();
        assert_eq!(
            joined,
            [
                (Some("Ns.C.M".into()), Some(r"c:\b\app.tests.dll".into())),
                (None, None),
                (None, None),
            ]
        );
        let definitions = trx_definitions(&xml_events(text).unwrap());
        assert_eq!(
            definitions.get("t3"),
            Some(&(Some("Ns.D.K".into()), Some("/b/Code.dll".into()))),
            "the codeBase stands in for a missing storage"
        );
    }

    fn refused(bytes: &[u8], format: ReportFormat) -> Failure {
        parse_report(bytes, format).expect_err("the report is refused")
    }

    #[test]
    fn a_nested_bun_junit_report_yields_each_case_with_its_file_and_suites() {
        let file = Some("src/math.test.ts");
        assert_eq!(
            read("junit-bun-nested.xml", ReportFormat::Junit),
            vec![
                case(
                    file,
                    &["src/math.test.ts", "add"],
                    Some("add"),
                    "returns the sum",
                    Outcome::Passed
                ),
                case(
                    file,
                    &["src/math.test.ts", "add", "negative numbers"],
                    Some("negative numbers"),
                    "keeps the sign",
                    Outcome::Failed
                ),
                case(
                    file,
                    &["src/math.test.ts", "add", "negative numbers"],
                    Some("negative numbers"),
                    "rounds toward zero",
                    Outcome::Skipped
                ),
                case(
                    file,
                    &["src/math.test.ts"],
                    Some("src/math.test.ts"),
                    "loads",
                    Outcome::Passed
                ),
                case(
                    Some("src/other.test.ts"),
                    &["src/other.test.ts"],
                    Some("src/other.test.ts"),
                    "inherits its file from the suite",
                    Outcome::Passed
                ),
            ]
        );
    }

    #[test]
    fn escaped_attribute_text_is_unescaped() {
        let cases = read("junit-escaped.xml", ReportFormat::Junit);
        assert_eq!(
            cases,
            vec![
                case(
                    Some("tests/parse.py"),
                    &["parse"],
                    Some("tests.parse"),
                    r#"test_quote["a<b>" & 'c'] AB"#,
                    Outcome::Failed
                ),
                case(
                    Some("tests/parse.py"),
                    &["parse"],
                    Some("tests.parse"),
                    "test_spaces joined",
                    Outcome::Passed
                ),
            ]
        );
    }

    #[test]
    fn a_truncated_junit_report_is_refused_with_its_path_and_offset() {
        let path = fixture("junit-truncated.xml");
        let error = read_report(&path, ReportFormat::Junit).expect_err("refused");
        let len = std::fs::read(&path).unwrap().len();
        assert_eq!(error.location, Location::Byte(len));
        let message = error.to_string();
        assert!(message.contains("junit-truncated.xml"), "{message}");
        assert!(message.contains(&format!("at byte {len}")), "{message}");
    }

    #[test]
    fn a_trx_report_yields_each_result_with_its_outcome() {
        assert_eq!(
            read("tests.trx", ReportFormat::Trx),
            vec![
                case(
                    None,
                    &[],
                    None,
                    "Shop.Tests.CartTests.AddsAnItem",
                    Outcome::Passed
                ),
                case(
                    None,
                    &[],
                    None,
                    "Shop.Tests.CartTests.Totals(amount: \"1<2\")",
                    Outcome::Failed
                ),
                case(
                    None,
                    &[],
                    None,
                    "Shop.Tests.CartTests.Later",
                    Outcome::Skipped
                ),
            ]
        );
    }

    #[test]
    fn a_truncated_trx_report_is_refused() {
        let error =
            read_report(&fixture("tests-truncated.trx"), ReportFormat::Trx).expect_err("refused");
        assert!(matches!(error.location, Location::Byte(_)), "{error}");
    }

    #[test]
    fn a_vitest_json_report_yields_each_case_with_its_file_and_suites() {
        let file = Some("/repo/src/cart.test.ts");
        assert_eq!(
            read("vitest.json", ReportFormat::VitestJson),
            vec![
                case(file, &["cart", "totals"], None, "adds tax", Outcome::Passed),
                case(
                    file,
                    &["cart", "totals"],
                    None,
                    "rounds \"half\" <up>",
                    Outcome::Failed
                ),
                case(file, &["cart"], None, "later", Outcome::Skipped),
                case(
                    Some("/repo/src/empty.test.ts"),
                    &[],
                    None,
                    "top level",
                    Outcome::Passed
                ),
            ]
        );
    }

    #[test]
    fn a_truncated_vitest_report_is_refused_with_its_offset() {
        let path = fixture("vitest-truncated.json");
        let error = read_report(&path, ReportFormat::VitestJson).expect_err("refused");
        let len = std::fs::read(&path).unwrap().len();
        let Location::Byte(offset) = error.location else {
            panic!("no byte offset: {error}");
        };
        assert!(offset + 1 >= len, "{error}");
    }

    #[test]
    fn a_vitest_report_missing_a_field_names_where() {
        let (location, _) = refused(
            br#"{"testResults":[{"name":"a.test.ts","assertionResults":[{"ancestorTitles":[],"status":"passed"}]}]}"#,
            ReportFormat::VitestJson,
        );
        assert_eq!(
            location,
            Location::Pointer("/testResults/0/assertionResults/0".to_string())
        );
    }

    #[test]
    fn markup_the_reader_does_not_follow_is_refused() {
        let doctype =
            b"<!DOCTYPE x [<!ENTITY e \"y\">]><testsuite><testcase name=\"&e;\"/></testsuite>";
        assert_eq!(refused(doctype, ReportFormat::Junit).0, Location::Byte(0));
        let entity = b"<testsuite><testcase name=\"&nbsp;\"/></testsuite>";
        assert_eq!(refused(entity, ReportFormat::Junit).0, Location::Byte(27));
        let crossed = b"<testsuite><testcase name=\"a\"></testsuite></testcase>";
        assert_eq!(refused(crossed, ReportFormat::Junit).0, Location::Byte(30));
        let unquoted = b"<testsuite><testcase name=a/></testsuite>";
        assert_eq!(refused(unquoted, ReportFormat::Junit).0, Location::Byte(26));
        let trailing = b"<testsuite/>junk";
        assert_eq!(refused(trailing, ReportFormat::Junit).0, Location::Byte(12));
    }

    #[test]
    fn a_report_of_another_format_is_refused() {
        let trx = b"<TestRun><Results/></TestRun>";
        assert!(parse_report(trx, ReportFormat::Junit).is_err());
        let junit = b"<testsuites/>";
        assert!(parse_report(junit, ReportFormat::Trx).is_err());
    }

    #[test]
    fn a_console_report_is_refused_with_a_reason_and_no_read() {
        let error = read_report(Path::new("no/such/report"), ReportFormat::Console)
            .expect_err("a console report is refused");
        assert_eq!(error.location, Location::File);
        assert!(error.reason.contains("parse_log"), "{error}");
        let (location, reason) = refused(b"<testsuite/>", ReportFormat::Console);
        assert_eq!(location, Location::File);
        assert_eq!(reason, error.reason);
    }

    #[test]
    fn a_bom_and_namespace_prefixes_are_read_through() {
        let text = "\u{FEFF}<?xml version=\"1.0\"?><t:TestRun xmlns:t=\"urn:x\"><t:UnitTestResult testName=\"A\" outcome=\"Passed\"/></t:TestRun>";
        assert_eq!(
            parse_report(text.as_bytes(), ReportFormat::Trx).unwrap(),
            vec![case(None, &[], None, "A", Outcome::Passed)]
        );
    }
}
