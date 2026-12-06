//! `gate extract` and `gate rerun`: a gate log's facts and a filled rerun
//! command, as text lines, from the runner module. Neither runs a command;
//! `extract` writes only the `.ids` and `.passed` files beside its log.

use std::fs;
use std::path::Path;

use anyhow::{Context, Result, bail};

use super::runner::{fill_rerun, parse_log};
use crate::cli::{GateExtractArgs, GateRerunArgs};
use crate::output::print_text;

/// How many failed ids the `FAILED_IDS` line names, and how many log lines
/// the tail keeps.
const SHOWN_IDS: usize = 20;
const TAIL_LINES: usize = 20;

pub(super) fn extract(args: GateExtractArgs) -> Result<()> {
    let log = &args.log;
    let bytes = match fs::read(log) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            fs::write(log, b"").with_context(|| format!("creating {}", log.display()))?;
            Vec::new()
        }
        Err(e) => return Err(e).with_context(|| format!("reading {}", log.display())),
    };
    let facts = parse_log(&bytes, args.runner.as_deref());
    write_ids(log, "ids", &facts.failed)?;
    write_ids(log, "passed", &facts.passed)?;
    print_text(&report(
        &facts.summary,
        facts.passed_any,
        &facts.failed,
        facts.flaky_markers,
        &bytes,
    ))
}

/// Writes `ids` one per line to `<log>.<suffix>`.
fn write_ids(log: &Path, suffix: &str, ids: &[String]) -> Result<()> {
    let mut name = log.as_os_str().to_owned();
    name.push(".");
    name.push(suffix);
    let path = Path::new(&name);
    let body: String = ids.iter().map(|id| format!("{id}\n")).collect();
    fs::write(path, body).with_context(|| format!("writing {}", path.display()))
}

/// The extractor's lines: each header line, then the log's last lines as
/// they are, with no newline added after a last line that lacks one.
fn report(
    summary: &str,
    passed_any: bool,
    failed: &[String],
    flaky_markers: usize,
    log: &[u8],
) -> String {
    let summary = if summary.is_empty() { "none" } else { summary };
    let shown: String = failed
        .iter()
        .take(SHOWN_IDS)
        .map(|id| format!("{id} "))
        .collect();
    format!(
        "SUMMARY: {summary}\nPASSED_ANY: {}\nFAILED_COUNT: {}\nFAILED_IDS: {shown}\n\
         FLAKY_MARKERS: {flaky_markers}\n--- tail ---\n{}",
        if passed_any { "yes" } else { "no" },
        failed.len(),
        String::from_utf8_lossy(tail(log, TAIL_LINES)),
    )
}

/// The last `count` lines of `bytes`, as `tail -n` gives them: a last line
/// with no newline counts as a line.
fn tail(bytes: &[u8], count: usize) -> &[u8] {
    let body = bytes.strip_suffix(b"\n").unwrap_or(bytes);
    let mut seen = 0;
    for (at, byte) in body.iter().enumerate().rev() {
        if *byte == b'\n' {
            seen += 1;
            if seen == count {
                return &bytes[at + 1..];
            }
        }
    }
    bytes
}

pub(super) fn rerun(args: GateRerunArgs) -> Result<()> {
    let path = &args.ids_file;
    let text = fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let ids: Vec<String> = text
        .lines()
        .map(|line| line.trim_end_matches('\r'))
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect();
    let Some(filled) = fill_rerun(&args.form, &ids) else {
        bail!(
            "the ids in {} cannot fill the template: there are none, or one holds a `'`",
            path.display()
        );
    };
    print_text(&format!("{filled}\n"))
}

#[cfg(test)]
mod tests {
    use super::tail;

    #[test]
    fn tail_keeps_the_last_lines_as_tail_does() {
        assert_eq!(tail(b"a\nb\nc\n", 2), b"b\nc\n");
        assert_eq!(tail(b"a\nb\nc", 2), b"b\nc");
        assert_eq!(tail(b"a\nb\n", 5), b"a\nb\n");
        assert_eq!(tail(b"", 2), b"");
        assert_eq!(tail(b"\n\n\n", 2), b"\n\n");
    }
}
