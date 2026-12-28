//! `backlog check` — the already-known verdict an agent reads before deciding
//! whether to mint.
//!
//! Only an identical wording counts as the same item: a fingerprint the row
//! holds, or its normalised summary under any area. Everything else is ranked
//! by summary trigram and left to the reader, because no score separates a
//! repeat from a similar but different problem. What a row shares with the
//! probe in area, evidence and tags is shown and decides nothing.
//!
//! The probe's fingerprint is the one `add` would take, so a candidate matched
//! by `fingerprint` is the row `add` would land on.
//!
//! Read-only, and a missing store is a `novel` answer rather than an error:
//! the first capture in a repo runs this before anything exists to read.

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::Result;
use serde_json::{Map as JsonMap, Value as JsonValue, json};
use toml::Value as TomlValue;

use super::evidence;
use super::fields::settled_entries;
use super::ids::{fingerprint, fingerprints_of};
use super::normalise::{
    SIMILARITY_READ, char_trigrams, evidence_components, jaccard, normalise, path_components,
};
use super::schema::{
    self, ARRAY_BACKLOG, ARRAY_COMPACTED, FIELD_AREA, FIELD_EVIDENCE, FIELD_ID, FIELD_KIND,
    FIELD_PROBLEM, FIELD_PROMOTED_TO, FIELD_SEEN_COUNT, FIELD_STATUS, FIELD_SUMMARY, FIELD_TAGS,
    FIELD_TERMINAL_REASON, KIND_DIRECTION, STATUS_DISMISSED, STATUS_OPEN, STATUS_PARKED,
    STATUS_PROMOTED,
};
use crate::cli::ReadIntegrityArgs;
use crate::convert::item_str;
use crate::errors::{ErrorKind, tagged_arg_err, tagged_err};
use crate::io::{items_array, read_ndjson_source, read_text_arg};
use crate::items::{check_row_keys, parse_ndjson_batch, row_err, row_string, row_strings};
use crate::output::{Rows, print_report};

/// The answer to one probe. Declaration order is precedence: a probe takes the
/// first verdict any candidate earns, so a live item outranks a decided one.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Verdict {
    Duplicate,
    InFlight,
    Parked,
    Rejected,
    PreviouslyResolved,
    DuplicateId,
    ReadFirst,
    Novel,
}

impl Verdict {
    /// What an identical wording on `row` means.
    fn of_known(row: Row<'_>) -> Self {
        match (row.array, row.text(FIELD_STATUS)) {
            (_, STATUS_DISMISSED) => Self::Rejected,
            (ARRAY_COMPACTED, _) => Self::PreviouslyResolved,
            (_, STATUS_PROMOTED) => Self::InFlight,
            (_, STATUS_PARKED) => Self::Parked,
            _ => Self::Duplicate,
        }
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Duplicate => "duplicate",
            Self::InFlight => "in-flight",
            Self::Parked => "parked",
            Self::Rejected => "rejected",
            Self::PreviouslyResolved => "previously-resolved",
            Self::DuplicateId => "duplicate-id",
            Self::ReadFirst => "read-first",
            Self::Novel => "novel",
        }
    }
}

/// The rule that matched a candidate.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Reason {
    Fingerprint,
    Summary,
    DuplicateId,
    Trigram,
}

impl Reason {
    fn as_str(self) -> &'static str {
        match self {
            Self::Fingerprint => "fingerprint",
            Self::Summary => "summary",
            Self::DuplicateId => "duplicate-id",
            Self::Trigram => "trigram",
        }
    }
}

/// `--summary` value that means "the summary is on stdin".
const SUMMARY_STDIN: &str = "-";

/// The candidate cap when `--limit` is not given.
const DEFAULT_LIMIT: usize = 5;

/// The discovery being weighed, with its comparison sets folded once rather
/// than per candidate.
struct Probe {
    fingerprint: String,
    wording: String,
    trigrams: BTreeSet<String>,
    is_direction: bool,
    area: Vec<String>,
    evidence: Vec<Vec<String>>,
    tags: BTreeSet<String>,
}

impl Probe {
    fn new(
        summary: &str,
        kind: Option<&str>,
        area: Option<&str>,
        evidence: &[String],
        tags: &[String],
    ) -> Self {
        let area = area.unwrap_or_default();
        Self {
            fingerprint: fingerprint(area, summary),
            wording: normalise(summary),
            trigrams: char_trigrams(summary),
            is_direction: kind.map(str::trim) == Some(KIND_DIRECTION),
            area: path_components(area),
            evidence: settled_entries(evidence.to_vec())
                .iter()
                .map(|cite| evidence_components(cite))
                .collect(),
            tags: settled_entries(tags.to_vec()).into_iter().collect(),
        }
    }

    /// Which of `area`, `evidence` and `tags` the row has in common with the
    /// probe.
    fn shares(&self, row: Row<'_>) -> Vec<&'static str> {
        let mut shared = Vec::new();
        if nested(&self.area, &path_components(row.text(FIELD_AREA))) {
            shared.push(FIELD_AREA);
        }
        if row
            .list(FIELD_EVIDENCE)
            .map(evidence_components)
            .any(|path| !path.is_empty() && self.evidence.contains(&path))
        {
            shared.push(FIELD_EVIDENCE);
        }
        if row.list(FIELD_TAGS).any(|tag| self.tags.contains(tag)) {
            shared.push(FIELD_TAGS);
        }
        shared
    }

    /// Whether the row's area, or a file its evidence names, is, contains or
    /// lies under the probe's area or a file the probe's evidence names.
    fn on_same_ground(&self, row: Row<'_>) -> bool {
        std::iter::once(path_components(row.text(FIELD_AREA)))
            .chain(row.list(FIELD_EVIDENCE).map(evidence_components))
            .any(|path| {
                std::iter::once(&self.area)
                    .chain(&self.evidence)
                    .any(|own| nested(own, &path))
            })
    }
}

/// Whether one path is the other or contains it. An empty path names nothing,
/// so it is nested with nothing.
fn nested(a: &[String], b: &[String]) -> bool {
    !a.is_empty() && !b.is_empty() && a.iter().zip(b).all(|(x, y)| x == y)
}

/// One stored row and the array it came from, which is what separates a
/// resolved row from one aged out.
#[derive(Clone, Copy)]
struct Row<'a> {
    array: &'static str,
    item: &'a TomlValue,
}

impl<'a> Row<'a> {
    fn text(self, key: &str) -> &'a str {
        item_str(self.item, key)
    }

    fn list(self, key: &str) -> impl Iterator<Item = &'a str> {
        self.item
            .get(key)
            .and_then(TomlValue::as_array)
            .into_iter()
            .flatten()
            .filter_map(TomlValue::as_str)
    }

    /// The field saying why the row left `open`, under its stored name, with
    /// its text. `None` when the row is open or holds no such text.
    fn decision(self) -> Option<(&'static str, &'a str)> {
        let field = if self.array == ARRAY_COMPACTED {
            FIELD_TERMINAL_REASON
        } else {
            schema::terminal_pair(self.text(FIELD_STATUS))?.1
        };
        Some((field, self.text(field))).filter(|(_, why)| !why.is_empty())
    }

    /// The keys every printed row carries.
    fn summary_json(self) -> JsonMap<String, JsonValue> {
        let mut entry = self.brief_json();
        entry.insert(FIELD_PROBLEM.to_owned(), json!(self.text(FIELD_PROBLEM)));
        if let Some((field, why)) = self.decision() {
            entry.insert(field.to_owned(), json!(why));
        }
        entry
    }

    /// What tells whether a row is worth opening: its summary, and why it was
    /// set aside or turned down. Most near wordings are another problem, so
    /// the long texts are left for `backlog show`.
    fn brief_json(self) -> JsonMap<String, JsonValue> {
        let mut entry = JsonMap::new();
        for key in [FIELD_ID, FIELD_SUMMARY, FIELD_STATUS] {
            entry.insert(key.to_owned(), json!(self.text(key)));
        }
        if [STATUS_PARKED, STATUS_DISMISSED].contains(&self.text(FIELD_STATUS))
            && let Some((field, why)) = self.decision()
        {
            entry.insert(field.to_owned(), json!(why));
        }
        entry
    }
}

struct Candidate<'a> {
    row: Row<'a>,
    verdict: Verdict,
    reason: Reason,
    score: f64,
    shares: Vec<&'static str>,
}

struct Findings<'a> {
    candidates: Vec<Candidate<'a>>,
    /// The directions on the probe's ground, for a direction probe only.
    directions: Option<Vec<Row<'a>>>,
}

impl Findings<'_> {
    fn verdict(&self) -> Verdict {
        self.candidates
            .first()
            .map_or(Verdict::Novel, |candidate| candidate.verdict)
    }
}

/// Rows sharing an `id` with a row of a different birth fingerprint — the
/// shape a text merge of two worktrees leaves behind. Reported whatever the
/// probe asked, because it makes every later id lookup ambiguous. Two copies
/// of one item that differ only in later wordings are not such a pair.
fn colliding_ids(rows: &[Row<'_>]) -> BTreeSet<usize> {
    let mut by_id: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
    for (position, row) in rows.iter().enumerate() {
        let id = row.text(FIELD_ID);
        if !id.is_empty() {
            by_id.entry(id).or_default().push(position);
        }
    }
    by_id
        .values()
        .filter(|positions| {
            positions
                .iter()
                .map(|&position| fingerprints_of(rows[position].item).next())
                .collect::<BTreeSet<_>>()
                .len()
                > 1
        })
        .flatten()
        .copied()
        .collect()
}

/// Everything about a store read that does not depend on the probe. Each
/// row's trigrams are folded on first use, so a probe that resolves on an
/// identical wording folds none.
struct Store<'a> {
    rows: Vec<Row<'a>>,
    by_fingerprint: BTreeMap<&'a str, Vec<usize>>,
    by_wording: BTreeMap<String, Vec<usize>>,
    colliding: BTreeSet<usize>,
    trigrams: Vec<OnceCell<BTreeSet<String>>>,
}

impl<'a> Store<'a> {
    fn new(doc: &'a TomlValue) -> Self {
        let rows: Vec<Row<'a>> = [ARRAY_BACKLOG, ARRAY_COMPACTED]
            .into_iter()
            .flat_map(|array| {
                items_array(doc, array)
                    .iter()
                    .map(move |item| Row { array, item })
            })
            .collect();
        let mut by_fingerprint: BTreeMap<&str, Vec<usize>> = BTreeMap::new();
        let mut by_wording: BTreeMap<String, Vec<usize>> = BTreeMap::new();
        for (position, row) in rows.iter().enumerate() {
            for held in fingerprints_of(row.item) {
                by_fingerprint.entry(held).or_default().push(position);
            }
            let wording = normalise(row.text(FIELD_SUMMARY));
            // Two summaries of stopwords alone are not the same wording.
            if !wording.is_empty() {
                by_wording.entry(wording).or_default().push(position);
            }
        }
        Self {
            colliding: colliding_ids(&rows),
            trigrams: rows.iter().map(|_| OnceCell::new()).collect(),
            rows,
            by_fingerprint,
            by_wording,
        }
    }

    fn score(&self, probe: &Probe, position: usize) -> f64 {
        let held = self.trigrams[position]
            .get_or_init(|| char_trigrams(self.rows[position].text(FIELD_SUMMARY)));
        jaccard(&probe.trigrams, held)
    }

    fn evaluate(&self, probe: &Probe) -> Findings<'a> {
        Findings {
            candidates: self.candidates(probe),
            directions: probe.is_direction.then(|| self.directions(probe)),
        }
    }

    fn candidates(&self, probe: &Probe) -> Vec<Candidate<'a>> {
        let mut graded: BTreeMap<usize, (Verdict, Reason, f64)> = BTreeMap::new();
        let known = [
            (
                Reason::Fingerprint,
                self.by_fingerprint.get(probe.fingerprint.as_str()),
            ),
            (Reason::Summary, self.by_wording.get(probe.wording.as_str())),
        ];
        for (reason, positions) in known {
            for &position in positions.into_iter().flatten() {
                graded.entry(position).or_insert((
                    Verdict::of_known(self.rows[position]),
                    reason,
                    1.0,
                ));
            }
        }
        let exact = !graded.is_empty();

        for &position in &self.colliding {
            graded
                .entry(position)
                .or_insert((Verdict::DuplicateId, Reason::DuplicateId, 1.0));
        }
        // An identical wording answers the question the caller asked; the near
        // ones behind it are noise.
        if !exact {
            for position in 0..self.rows.len() {
                if graded.contains_key(&position) {
                    continue;
                }
                let score = self.score(probe, position);
                if score >= SIMILARITY_READ {
                    graded.insert(position, (Verdict::ReadFirst, Reason::Trigram, score));
                }
            }
        }

        let mut candidates: Vec<Candidate> = graded
            .into_iter()
            .map(|(position, (verdict, reason, score))| {
                let row = self.rows[position];
                Candidate {
                    row,
                    verdict,
                    reason,
                    score,
                    shares: probe.shares(row),
                }
            })
            .collect();
        // Verdict outranks score, so a cut drops the weaker matches and the
        // first candidate is always one that earned the overall verdict.
        candidates.sort_by(|a, b| {
            a.verdict
                .cmp(&b.verdict)
                .then_with(|| a.reason.cmp(&b.reason))
                .then_with(|| b.score.total_cmp(&a.score))
                .then_with(|| a.row.text(FIELD_ID).cmp(b.row.text(FIELD_ID)))
        });
        candidates
    }

    /// Every open, parked and dismissed direction on the probe's ground,
    /// closest wording first, whatever its score.
    fn directions(&self, probe: &Probe) -> Vec<Row<'a>> {
        let mut found: Vec<(f64, Row)> = self
            .rows
            .iter()
            .enumerate()
            .filter(|(_, row)| {
                row.text(FIELD_KIND) == KIND_DIRECTION
                    && [STATUS_OPEN, STATUS_PARKED, STATUS_DISMISSED]
                        .contains(&row.text(FIELD_STATUS))
                    && probe.on_same_ground(**row)
            })
            .map(|(position, row)| (self.score(probe, position), *row))
            .collect();
        found.sort_by(|(a, x), (b, y)| {
            b.total_cmp(a)
                .then_with(|| x.text(FIELD_ID).cmp(y.text(FIELD_ID)))
        });
        found.into_iter().map(|(_, row)| row).collect()
    }
}

/// Four decimals, because a raw Jaccard prints seventeen significant digits
/// and the caller compares it against a two-decimal threshold.
fn round4(score: f64) -> f64 {
    (score * 10_000.0).round() / 10_000.0
}

fn thresholds() -> JsonValue {
    json!({ "read_first": SIMILARITY_READ })
}

impl Candidate<'_> {
    fn render(&self) -> Result<JsonValue> {
        let mut entry = match self.reason {
            Reason::Trigram => self.row.brief_json(),
            _ => self.row.summary_json(),
        };
        entry.insert("score".to_owned(), json!(round4(self.score)));
        entry.insert("reason".to_owned(), json!(self.reason.as_str()));
        entry.insert("shares".to_owned(), json!(self.shares));
        let seen = self
            .row
            .item
            .get(FIELD_SEEN_COUNT)
            .and_then(TomlValue::as_integer)
            .unwrap_or_default();
        entry.insert(FIELD_SEEN_COUNT.to_owned(), json!(seen));
        let files = evidence::files_of(self.row.text(FIELD_ID))?.map_or(0, |files| files.len());
        entry.insert("evidence_files".to_owned(), json!(files));
        let target = self.row.text(FIELD_PROMOTED_TO);
        if !target.is_empty() {
            entry.insert(FIELD_PROMOTED_TO.to_owned(), json!(target));
        }
        Ok(JsonValue::Object(entry))
    }
}

/// The answer to one probe, without the thresholds. An explicit `--limit` is
/// left to the output layer, which cuts the rows and reports the cut; without
/// one the default cap applies here and the answer carries the same `limited`
/// shape the output layer would have written.
fn answer(
    probe: &Probe,
    findings: &Findings<'_>,
    limit: Option<usize>,
) -> Result<JsonMap<String, JsonValue>> {
    let total = findings.candidates.len();
    let shown = match limit {
        None => total.min(DEFAULT_LIMIT),
        Some(_) => total,
    };
    let candidates = findings.candidates[..shown]
        .iter()
        .map(Candidate::render)
        .collect::<Result<Vec<_>>>()?;
    let mut out = JsonMap::new();
    out.insert("verdict".to_owned(), json!(findings.verdict().as_str()));
    out.insert("fingerprint".to_owned(), json!(probe.fingerprint));
    out.insert("candidates".to_owned(), json!(candidates));
    if shown < total {
        out.insert(
            "limited".to_owned(),
            json!({ "shown": shown, "total": total }),
        );
    }
    if let Some(directions) = &findings.directions {
        let rows: Vec<_> = directions.iter().map(|row| row.summary_json()).collect();
        out.insert("directions".to_owned(), json!(rows));
    }
    Ok(out)
}

/// The summary a caller passed, or the whole of stdin under the `-` sentinel.
///
/// A summary is text somebody else wrote — the caller is relaying a discovery,
/// not composing a command — and a flag value is the one place a shell gets to
/// re-tokenise it. The sentinel is what lets the text stay data end to end.
///
/// One trailing newline is dropped, so a heredoc and a staging file fingerprint
/// identically.
fn resolve_summary(raw: String) -> Result<String> {
    if raw != SUMMARY_STDIN {
        return Ok(raw);
    }
    // Routed through the shared funnel so the single-consumption guard and the
    // stdin byte cap hold on this path too.
    let buf = read_text_arg(SUMMARY_STDIN)?;
    let text = buf.strip_suffix('\n').unwrap_or(&buf);
    let text = text.strip_suffix('\r').unwrap_or(text);
    Ok(text.to_string())
}

/// Refuse a `--summary` of `@<path>` when `<path>`, resolved against `base`,
/// is an existing file. The value would otherwise be probed as the literal
/// string and answer a confident `novel` for a summary nobody wrote, while
/// an `@handle` mention that names no file is still ordinary text.
fn refuse_at_file(raw: &str, base: &Path) -> Result<()> {
    let Some(name) = raw.strip_prefix('@') else {
        return Ok(());
    };
    if name.is_empty() || !base.join(name).is_file() {
        return Ok(());
    }
    Err(tagged_err(
        ErrorKind::Validation,
        None,
        format!(
            "--summary `{raw}` names a file, but backlog check probes --summary as literal \
             text; stage the text and pass `--summary - < {name}`"
        ),
    ))
}

pub(crate) fn dispatch(
    summary: Option<String>,
    ndjson: Option<String>,
    area: Option<String>,
    kind: Option<String>,
    tag: Vec<String>,
    evidence: Vec<String>,
    integrity: ReadIntegrityArgs,
) -> Result<()> {
    if let Some(src) = ndjson {
        return dispatch_batch(&src, &integrity);
    }
    // The parser requires one of the two, so this is unreachable from the CLI.
    let summary = summary.ok_or_else(|| {
        tagged_err(
            ErrorKind::Validation,
            None,
            "backlog check needs --summary or --ndjson",
        )
    })?;
    refuse_at_file(&summary, Path::new("."))?;
    let summary = resolve_summary(summary)?;
    if summary.trim().is_empty() {
        return Err(tagged_arg_err(
            ErrorKind::Validation,
            "summary",
            "`--summary` is blank",
        ));
    }
    let probe = Probe::new(&summary, kind.as_deref(), area.as_deref(), &evidence, &tag);

    let doc = schema::read_store(&integrity)?;
    let findings = Store::new(&doc).evaluate(&probe);

    let mut report = answer(&probe, &findings, crate::output::opts().limit)?;
    report.insert("thresholds".to_owned(), thresholds());
    print_report(JsonValue::Object(report), Rows::Field("candidates"))?;
    Ok(())
}

/// The keys a batch line may carry. Anything else is refused: a typo'd
/// `are` would otherwise fingerprint the probe without its area and miss
/// the stored row silently.
const BATCH_KEYS: &[&str] = &["summary", "kind", "area", "evidence", "tags"];

/// One parsed batch line and the 1-based source line it came from.
struct BatchProbe {
    line: usize,
    summary: String,
    probe: Probe,
}

/// A probe reads `null` as an absent key.
fn batch_value<'a>(payload: &'a JsonMap<String, JsonValue>, key: &str) -> Option<&'a JsonValue> {
    payload.get(key).filter(|value| !value.is_null())
}

fn batch_str(
    payload: &JsonMap<String, JsonValue>,
    key: &str,
    line: usize,
) -> Result<Option<String>> {
    row_string(line, key, batch_value(payload, key))
}

fn batch_list(payload: &JsonMap<String, JsonValue>, key: &str, line: usize) -> Result<Vec<String>> {
    Ok(row_strings(line, key, batch_value(payload, key))?.unwrap_or_default())
}

/// Every line is parsed before the store is read, so a malformed line fails
/// the batch without a partial answer.
fn parse_probes(text: &str) -> Result<Vec<BatchProbe>> {
    let mut probes = Vec::new();
    for (line, payload) in parse_ndjson_batch(text)? {
        check_row_keys(line, &payload, BATCH_KEYS)?;
        let summary = batch_str(&payload, "summary", line)?
            .ok_or_else(|| row_err(line, "`summary` is required"))?;
        if summary.trim().is_empty() {
            return Err(row_err(line, "`summary` is blank"));
        }
        let probe = Probe::new(
            &summary,
            batch_str(&payload, "kind", line)?.as_deref(),
            batch_str(&payload, "area", line)?.as_deref(),
            &batch_list(&payload, "evidence", line)?,
            &batch_list(&payload, "tags", line)?,
        );
        probes.push(BatchProbe {
            line,
            summary,
            probe,
        });
    }
    Ok(probes)
}

/// One result row per probe. The per-row candidate cap is the default one
/// whatever `--limit` says, because the output layer applies `--limit` to the
/// result rows instead.
fn batch_report(probes: &[BatchProbe], findings: &[Findings<'_>]) -> Result<JsonValue> {
    let results = probes
        .iter()
        .zip(findings)
        .map(|(batch, findings)| {
            let mut row = JsonMap::new();
            row.insert("line".to_owned(), json!(batch.line));
            row.insert("summary".to_owned(), json!(batch.summary));
            row.extend(answer(&batch.probe, findings, None)?);
            Ok(JsonValue::Object(row))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(json!({ "thresholds": thresholds(), "results": results }))
}

/// Every probe is graded against one read of the store.
fn dispatch_batch(src: &str, integrity: &ReadIntegrityArgs) -> Result<()> {
    let probes = parse_probes(&read_ndjson_source(src)?)?;
    let doc = schema::read_store(integrity)?;
    let store = Store::new(&doc);
    let findings: Vec<Findings> = probes
        .iter()
        .map(|batch| store.evaluate(&batch.probe))
        .collect();
    print_report(batch_report(&probes, &findings)?, Rows::Field("results"))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::backlog::schema::{
        FIELD_COMPACTED_ON, FIELD_DISMISS_REASON, FIELD_FINGERPRINTS, FIELD_PARK_REASON,
        FIELD_PROMOTED, FIELD_RESOLUTION, FIELD_TERMINAL_DATE, KIND_DEFECT, SCHEMA_VERSION,
        STATUS_RESOLVED,
    };
    use crate::test_support::with_root;
    use std::fs;

    const FLAKE_AREA: &str = "lumina/server/tests/pty_readiness_probe.rs";
    const FLAKE_SUMMARY: &str = "PTY readiness probe flakes on slow CI";
    const FLAKE_PROBLEM: &str = "Only reproduces when the readiness gate races the first write.";

    const COMPACTED_AREA: &str = "lumina/server/src/pty/spawn.rs";
    const COMPACTED_SUMMARY: &str = "spawning claude fails with CreateProcessW error 5";
    const COMPACTED_PROBLEM: &str = "An empty entry in HKLM PATH; resolve the binary absolutely.";
    const COMPACTED_REASON: &str = "fixed by resolving the binary absolutely";

    const RENAME_SUMMARY: &str = "the sidecar rename fails with access denied on windows";
    const UNRELATED: &str = "nothing whatever in common";

    fn read_args() -> ReadIntegrityArgs {
        ReadIntegrityArgs {
            verify_integrity: false,
            strict_read: false,
        }
    }

    fn set(mut row: TomlValue, key: &str, value: impl Into<TomlValue>) -> TomlValue {
        row.as_table_mut()
            .unwrap()
            .insert(key.to_owned(), value.into());
        row
    }

    fn live_row(id: &str, area: &str, summary: &str) -> TomlValue {
        [
            (FIELD_ID, id),
            (FIELD_KIND, KIND_DEFECT),
            (FIELD_AREA, area),
            (FIELD_SUMMARY, summary),
            (FIELD_STATUS, STATUS_OPEN),
        ]
        .into_iter()
        .fold(
            set(
                set(
                    TomlValue::Table(toml::Table::new()),
                    FIELD_FINGERPRINTS,
                    vec![fingerprint(area, summary)],
                ),
                FIELD_SEEN_COUNT,
                1,
            ),
            |row, (key, value)| set(row, key, value),
        )
    }

    fn flake_row() -> TomlValue {
        set(
            live_row("B-a1b2c3d4", FLAKE_AREA, FLAKE_SUMMARY),
            FIELD_PROBLEM,
            FLAKE_PROBLEM,
        )
    }

    fn compacted_row() -> TomlValue {
        [
            (FIELD_STATUS, STATUS_RESOLVED),
            (FIELD_TERMINAL_DATE, "2026-08-01"),
            (FIELD_TERMINAL_REASON, COMPACTED_REASON),
            (FIELD_PROBLEM, COMPACTED_PROBLEM),
            (FIELD_COMPACTED_ON, "2026-08-20"),
        ]
        .into_iter()
        .fold(
            live_row("B-c0ffee11", COMPACTED_AREA, COMPACTED_SUMMARY),
            |row, (key, value)| set(row, key, value),
        )
    }

    fn store(backlog: Vec<TomlValue>, compacted: Vec<TomlValue>) -> TomlValue {
        let mut doc = toml::map::Map::new();
        doc.insert(
            "schema_version".to_owned(),
            TomlValue::Integer(SCHEMA_VERSION),
        );
        doc.insert(ARRAY_BACKLOG.to_owned(), TomlValue::Array(backlog));
        doc.insert(ARRAY_COMPACTED.to_owned(), TomlValue::Array(compacted));
        TomlValue::Table(doc)
    }

    fn populated() -> TomlValue {
        store(
            vec![
                flake_row(),
                live_row(
                    "B-7f0e2d91",
                    "tomlctl/src/backlog/add.rs",
                    "sqlite migration checksum drifts after a renormalise",
                ),
            ],
            vec![compacted_row()],
        )
    }

    /// `count` rows under different areas, none worded exactly as
    /// `RENAME_SUMMARY`.
    fn near_rows(count: usize) -> TomlValue {
        store(
            (0..count)
                .map(|n| {
                    live_row(
                        &format!("B-{n:08x}"),
                        &format!("tomlctl/src/backlog/leaf{n}.rs"),
                        "the sidecar rename fails with access denied",
                    )
                })
                .collect(),
            vec![],
        )
    }

    fn probe(summary: &str, area: &str) -> Probe {
        Probe::new(summary, None, Some(area), &[], &[])
    }

    fn verdict_of(doc: &TomlValue, probe: &Probe) -> (&'static str, Vec<(String, &'static str)>) {
        let findings = Store::new(doc).evaluate(probe);
        (
            findings.verdict().as_str(),
            findings
                .candidates
                .iter()
                .map(|c| (c.row.text(FIELD_ID).to_owned(), c.reason.as_str()))
                .collect(),
        )
    }

    fn report_of(doc: &TomlValue, probe: &Probe, limit: Option<usize>) -> JsonValue {
        let findings = Store::new(doc).evaluate(probe);
        JsonValue::Object(with_root(|_| answer(probe, &findings, limit).unwrap()))
    }

    fn batch_of(doc: &TomlValue, text: &str) -> JsonValue {
        let probes = parse_probes(text).unwrap();
        let store = Store::new(doc);
        let findings: Vec<_> = probes.iter().map(|b| store.evaluate(&b.probe)).collect();
        with_root(|_| batch_report(&probes, &findings).unwrap())
    }

    fn kind_of(err: &anyhow::Error) -> &'static str {
        err.downcast_ref::<crate::errors::TaggedError>()
            .map_or("other", |tagged| tagged.kind.as_str())
    }

    #[test]
    fn the_probe_fingerprint_is_the_one_add_would_store() {
        assert_eq!(
            probe(FLAKE_SUMMARY, FLAKE_AREA).fingerprint,
            fingerprint(FLAKE_AREA, FLAKE_SUMMARY)
        );
        assert_eq!(
            Probe::new("a summary", None, None, &[], &[]).fingerprint,
            fingerprint("", "a summary")
        );
    }

    #[test]
    fn a_row_is_a_duplicate_under_any_wording_it_is_known_by() {
        let later = "the readiness gate loses to the first prompt write";
        let row = set(
            flake_row(),
            FIELD_FINGERPRINTS,
            vec![
                fingerprint(FLAKE_AREA, FLAKE_SUMMARY),
                fingerprint(FLAKE_AREA, later),
            ],
        );
        let doc = store(vec![row], vec![]);
        for wording in [FLAKE_SUMMARY, later] {
            let (verdict, candidates) = verdict_of(&doc, &probe(wording, FLAKE_AREA));
            assert_eq!(verdict, "duplicate", "{wording}");
            assert_eq!(candidates.len(), 1, "{wording}");
        }
    }

    #[test]
    fn a_punctuation_and_case_rephrasing_is_the_same_wording() {
        let rephrased = "  PTY-READINESS-PROBE   flakes,  on  slow CI!! ";
        for (area, reason) in [(FLAKE_AREA, "fingerprint"), ("elsewhere", "summary")] {
            assert_eq!(
                verdict_of(&populated(), &probe(rephrased, area)),
                ("duplicate", vec![("B-a1b2c3d4".to_owned(), reason)])
            );
        }
    }

    #[test]
    fn two_summaries_with_no_words_left_are_not_the_same_wording() {
        let doc = store(vec![live_row("B-11111111", "a", "the and of")], vec![]);
        assert_eq!(verdict_of(&doc, &probe("with the", "b")).0, "novel");
    }

    /// Each status and array an identical wording can sit on, with the field
    /// that says why the row was decided.
    #[test]
    fn an_identical_wording_answers_by_what_became_of_the_row() {
        let moved = |status: &str, field: &str| {
            set(
                set(flake_row(), FIELD_STATUS, status),
                field,
                "the recorded reason",
            )
        };
        let live = |row| store(vec![row], vec![]);
        let aged = |row| store(vec![], vec![row]);
        let cases = [
            (live(flake_row()), "duplicate", None),
            (
                live(moved(STATUS_RESOLVED, FIELD_RESOLUTION)),
                "duplicate",
                Some(FIELD_RESOLUTION),
            ),
            (
                live(moved(STATUS_PROMOTED, FIELD_PROMOTED_TO)),
                "in-flight",
                Some(FIELD_PROMOTED_TO),
            ),
            (
                live(moved(STATUS_PARKED, FIELD_PARK_REASON)),
                "parked",
                Some(FIELD_PARK_REASON),
            ),
            (
                live(moved(STATUS_DISMISSED, FIELD_DISMISS_REASON)),
                "rejected",
                Some(FIELD_DISMISS_REASON),
            ),
            (
                aged(moved(STATUS_DISMISSED, FIELD_TERMINAL_REASON)),
                "rejected",
                Some(FIELD_TERMINAL_REASON),
            ),
            (
                aged(moved(STATUS_RESOLVED, FIELD_TERMINAL_REASON)),
                "previously-resolved",
                Some(FIELD_TERMINAL_REASON),
            ),
        ];
        for (doc, verdict, why) in cases {
            for area in [FLAKE_AREA, "elsewhere"] {
                let report = report_of(&doc, &probe(FLAKE_SUMMARY, area), None);
                assert_eq!(report["verdict"], verdict, "{area}: {report}");
                let hit = &report["candidates"][0];
                assert_eq!(hit["problem"], FLAKE_PROBLEM);
                if let Some(field) = why {
                    assert_eq!(hit[field], "the recorded reason", "{verdict}: {report}");
                }
            }
        }
    }

    #[test]
    fn a_live_item_outranks_a_decided_one_under_the_same_wording() {
        let rejected = set(
            live_row("B-11111111", "tomlctl/src/io.rs", FLAKE_SUMMARY),
            FIELD_STATUS,
            STATUS_DISMISSED,
        );
        let doc = store(vec![rejected, flake_row()], vec![]);
        assert_eq!(
            verdict_of(&doc, &probe(FLAKE_SUMMARY, "tomlctl/src/io.rs")),
            (
                "duplicate",
                vec![
                    ("B-a1b2c3d4".to_owned(), "summary"),
                    ("B-11111111".to_owned(), "fingerprint"),
                ]
            )
        );
    }

    #[test]
    fn a_row_keeping_its_promotion_claim_shows_it_beside_its_resolution() {
        let row = [
            (FIELD_STATUS, STATUS_RESOLVED),
            (FIELD_RESOLUTION, "the gate now waits"),
            (FIELD_PROMOTED, "2026-09-20"),
            (FIELD_PROMOTED_TO, "pty-readiness"),
        ]
        .into_iter()
        .fold(flake_row(), |row, (key, value)| set(row, key, value));
        let doc = store(vec![row], vec![]);
        let hit = &report_of(&doc, &probe(FLAKE_SUMMARY, FLAKE_AREA), None)["candidates"][0];
        assert_eq!(hit[FIELD_PROMOTED_TO], "pty-readiness");
        assert_eq!(hit[FIELD_RESOLUTION], "the gate now waits");
    }

    #[test]
    fn the_verdict_falls_through_the_statuses_in_precedence_order() {
        let at = |id: &str, area: &str, status: &str| {
            set(live_row(id, area, FLAKE_SUMMARY), FIELD_STATUS, status)
        };
        let mut live = vec![
            at("B-00000001", "a", STATUS_OPEN),
            at("B-00000002", "b", STATUS_PROMOTED),
            at("B-00000003", "c", STATUS_PARKED),
            at("B-00000004", "d", STATUS_DISMISSED),
        ];
        let aged = vec![at("B-00000005", "e", STATUS_RESOLVED)];
        for verdict in ["duplicate", "in-flight", "parked", "rejected"] {
            let doc = store(live.clone(), aged.clone());
            assert_eq!(verdict_of(&doc, &probe(FLAKE_SUMMARY, "f")).0, verdict);
            live.remove(0);
        }
        let doc = store(live, aged);
        assert_eq!(
            verdict_of(&doc, &probe(FLAKE_SUMMARY, "f")).0,
            "previously-resolved"
        );
    }

    #[test]
    fn an_id_collision_outranks_a_near_wording() {
        let doc = store(
            vec![
                live_row("B-11111111", "a", "an unrelated capture"),
                live_row("B-11111111", "b", "legend overlaps footer"),
                live_row(
                    "B-22222222",
                    "c",
                    "the sidecar rename fails with access denied",
                ),
            ],
            vec![],
        );
        let collision = ("B-11111111".to_owned(), "duplicate-id");
        assert_eq!(
            verdict_of(&doc, &probe(RENAME_SUMMARY, "d")),
            (
                "duplicate-id",
                vec![
                    collision.clone(),
                    collision,
                    ("B-22222222".to_owned(), "trigram"),
                ]
            )
        );
    }

    #[test]
    fn an_identical_wording_hides_the_near_ones() {
        let doc = store(
            vec![
                live_row("B-11111111", "a", RENAME_SUMMARY),
                live_row(
                    "B-22222222",
                    "b",
                    "the sidecar rename fails with access denied",
                ),
            ],
            vec![],
        );
        assert_eq!(
            verdict_of(&doc, &probe(RENAME_SUMMARY, "a")),
            ("duplicate", vec![("B-11111111".to_owned(), "fingerprint")])
        );
    }

    #[test]
    fn near_wordings_are_read_first_closest_first_whatever_they_share() {
        let doc = store(
            vec![
                live_row(
                    "B-11111111",
                    "tomlctl/src/backlog/check.rs",
                    "the sidecar rename fails intermittently",
                ),
                live_row(
                    "B-22222222",
                    "lumina/server",
                    "the sidecar rename fails with access denied",
                ),
            ],
            vec![],
        );
        let probe = probe(RENAME_SUMMARY, "tomlctl/src/backlog/check.rs");
        assert_eq!(
            verdict_of(&doc, &probe),
            (
                "read-first",
                vec![
                    ("B-22222222".to_owned(), "trigram"),
                    ("B-11111111".to_owned(), "trigram"),
                ]
            )
        );
        let report = report_of(&doc, &probe, None);
        let score = |n: usize| report["candidates"][n]["score"].as_f64().unwrap();
        assert!(score(0) > score(1), "{report}");
        assert_eq!(report["candidates"][0]["shares"], json!([]));
        assert_eq!(report["candidates"][1]["shares"], json!(["area"]));
        assert!(report.get("directions").is_none(), "{report}");
    }

    #[test]
    fn a_near_wording_leaves_out_its_long_texts_but_not_a_refusal() {
        let near = |status: &str, field: &str| {
            [
                (FIELD_PROBLEM, "a long problem"),
                (FIELD_STATUS, status),
                (field, "the recorded reason"),
            ]
            .into_iter()
            .fold(
                live_row("B-11111111", "a", "the sidecar rename fails intermittently"),
                |row, (key, value)| set(row, key, value),
            )
        };
        let live = |status, field| store(vec![near(status, field)], vec![]);
        let aged = |status| store(vec![], vec![near(status, FIELD_TERMINAL_REASON)]);
        for (doc, field, kept) in [
            (
                live(STATUS_PARKED, FIELD_PARK_REASON),
                FIELD_PARK_REASON,
                true,
            ),
            (
                live(STATUS_DISMISSED, FIELD_DISMISS_REASON),
                FIELD_DISMISS_REASON,
                true,
            ),
            (aged(STATUS_DISMISSED), FIELD_TERMINAL_REASON, true),
            (
                live(STATUS_RESOLVED, FIELD_RESOLUTION),
                FIELD_RESOLUTION,
                false,
            ),
            (aged(STATUS_RESOLVED), FIELD_TERMINAL_REASON, false),
        ] {
            let report = report_of(&doc, &probe(RENAME_SUMMARY, "a"), None);
            assert_eq!(report["verdict"], "read-first", "{report}");
            let hit = &report["candidates"][0];
            assert!(hit.get(FIELD_PROBLEM).is_none(), "{report}");
            assert_eq!(hit.get(field).is_some(), kept, "{field}: {report}");
        }
    }

    #[test]
    fn shared_area_evidence_and_tags_never_make_a_match() {
        let row = set(
            set(
                live_row("B-11111111", "tomlctl/src/io.rs", "an unrelated capture"),
                FIELD_TAGS,
                vec!["ci", "windows"],
            ),
            FIELD_EVIDENCE,
            vec!["tomlctl/src/io.rs:88"],
        );
        let doc = store(vec![row], vec![]);
        let probe = Probe::new(
            "sidecar lock times out",
            None,
            Some("tomlctl/src/io.rs"),
            &["tomlctl/src/io.rs:12".to_owned()],
            &["ci".to_owned(), "windows".to_owned()],
        );
        assert_eq!(verdict_of(&doc, &probe), ("novel", vec![]));
        assert_eq!(
            probe.shares(Store::new(&doc).rows[0]),
            ["area", "evidence", "tags"]
        );
    }

    #[test]
    fn outer_spaces_and_blank_entries_change_no_answer() {
        let row = set(
            set(
                live_row("B-11111111", "tomlctl/src/io.rs", "an unrelated capture"),
                FIELD_TAGS,
                vec!["ci", ""],
            ),
            FIELD_EVIDENCE,
            vec!["tomlctl/src/io.rs:88"],
        );
        let doc = store(vec![row], vec![]);
        let shares = |probe: &Probe| probe.shares(Store::new(&doc).rows[0]);

        let spaced = Probe::new(
            "sidecar lock times out",
            Some(&format!(" {KIND_DIRECTION} ")),
            None,
            &[" tomlctl/src/io.rs:12 ".to_owned()],
            &[" ci ".to_owned()],
        );
        assert!(spaced.is_direction);
        assert_eq!(shares(&spaced), ["evidence", "tags"]);

        let blank = Probe::new(
            "sidecar lock times out",
            None,
            None,
            &["  ".to_owned()],
            &[String::new()],
        );
        assert!(blank.evidence.is_empty());
        assert!(shares(&blank).is_empty());
    }

    #[test]
    fn paths_nest_on_whole_components_and_an_empty_one_nests_with_nothing() {
        let cases = [
            ("src/gate", "src/gate", true),
            ("src", "src/gate/run.rs", true),
            ("src/gate/run.rs", "src/gate/", true),
            ("src\\gate", "./src/gate", true),
            ("src/gate", "src/gateway", false),
            ("src/a.rs", "src/b.rs", false),
            ("", "src", false),
            ("", "", false),
        ];
        for (a, b, expected) in cases {
            let (left, right) = (path_components(a), path_components(b));
            assert_eq!(nested(&left, &right), expected, "{a} {b}");
            assert_eq!(nested(&right, &left), expected, "{b} {a}");
        }
    }

    #[test]
    fn an_evidence_path_drops_its_line_numbers_only() {
        for cite in [
            "src/io.rs",
            "src/io.rs:88",
            "src/io.rs:88-120",
            "src/io.rs:88:4",
        ] {
            assert_eq!(evidence_components(cite), ["src", "io.rs"], "{cite}");
        }
        assert_eq!(evidence_components("src/io.rs:main"), ["src", "io.rs:main"]);
    }

    #[test]
    fn rows_sharing_an_id_with_different_fingerprints_are_reported() {
        let doc = store(
            vec![
                flake_row(),
                live_row(
                    "B-a1b2c3d4",
                    "tomlctl/src/io.rs",
                    "guard_write_path refuses a symlinked leaf",
                ),
            ],
            vec![],
        );
        let hit = ("B-a1b2c3d4".to_owned(), "duplicate-id");
        assert_eq!(
            verdict_of(&doc, &probe(UNRELATED, "")),
            ("duplicate-id", vec![hit.clone(), hit])
        );
    }

    #[test]
    fn one_id_with_one_fingerprint_is_not_a_collision() {
        let reworded = set(
            flake_row(),
            FIELD_FINGERPRINTS,
            vec![
                fingerprint(FLAKE_AREA, FLAKE_SUMMARY),
                fingerprint(FLAKE_AREA, "another wording"),
            ],
        );
        let doc = store(vec![flake_row(), reworded], vec![]);
        assert_eq!(verdict_of(&doc, &probe(UNRELATED, "")).0, "novel");
    }

    #[test]
    fn an_empty_store_is_novel() {
        for doc in [store(vec![], vec![]), TomlValue::Table(toml::Table::new())] {
            assert_eq!(
                verdict_of(&doc, &probe(FLAKE_SUMMARY, FLAKE_AREA)),
                ("novel", vec![])
            );
        }
    }

    #[test]
    fn a_missing_store_reads_as_novel_unless_strict() {
        let check = |strict_read: bool| {
            dispatch(
                Some(FLAKE_SUMMARY.to_owned()),
                None,
                Some(FLAKE_AREA.to_owned()),
                Some("flaky-test".to_owned()),
                vec![],
                vec![],
                ReadIntegrityArgs {
                    strict_read,
                    ..read_args()
                },
            )
        };
        let (lenient, strict) = with_root(|_| (check(false), check(true)));
        assert!(lenient.is_ok(), "{:#}", lenient.unwrap_err());
        assert_eq!(kind_of(&strict.unwrap_err()), "not_found");
    }

    #[test]
    fn a_row_whose_id_names_no_folder_does_not_stop_the_check() {
        let doc = store(
            vec![live_row("B-a1b2/c3d4", FLAKE_AREA, FLAKE_SUMMARY)],
            vec![],
        );

        let report = report_of(&doc, &probe(FLAKE_SUMMARY, FLAKE_AREA), None);

        assert_eq!(report["candidates"][0]["id"], "B-a1b2/c3d4");
        assert_eq!(report["candidates"][0]["evidence_files"], 0);
    }

    #[test]
    fn the_evidence_count_is_read_from_the_directory_at_call_time() {
        let doc = populated();
        let probe = probe(FLAKE_SUMMARY, FLAKE_AREA);
        let findings = Store::new(&doc).evaluate(&probe);

        let (absent, present) = with_root(|root| {
            let dir = root
                .join(".claude")
                .join(evidence::EVIDENCE_ROOT_NAME)
                .join("B-a1b2c3d4");
            let absent = answer(&probe, &findings, None).unwrap();
            fs::create_dir_all(&dir).unwrap();
            fs::write(
                dir.join(evidence::MARKER_NAME),
                evidence::marker_text("B-a1b2c3d4", FLAKE_SUMMARY, Some(true)),
            )
            .unwrap();
            fs::write(dir.join("probe.log"), b"tail").unwrap();
            fs::write(dir.join("run-2026-09-01.png"), b"bytes").unwrap();
            (absent, answer(&probe, &findings, None).unwrap())
        });

        assert_eq!(absent["candidates"][0]["evidence_files"], 0);
        assert_eq!(present["candidates"][0]["evidence_files"], 2);
    }

    #[test]
    fn an_at_summary_naming_an_existing_file_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        fs::write(dir.path().join("notes.txt"), "the real summary\n").unwrap();

        let err = refuse_at_file("@notes.txt", dir.path()).unwrap_err();
        assert_eq!(kind_of(&err), "validation");
        assert!(err.to_string().contains("--summary - < notes.txt"), "{err}");
    }

    #[test]
    fn an_at_mention_naming_no_file_stays_literal() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir(dir.path().join("handle")).unwrap();

        for raw in ["@handle mention", "@handle", "@", "plain text"] {
            assert!(refuse_at_file(raw, dir.path()).is_ok(), "{raw}");
        }
    }

    #[test]
    fn the_default_cap_reports_a_limited_header_only_when_it_cuts() {
        let probe = probe(RENAME_SUMMARY, "tomlctl/src/backlog/check.rs");
        let over = DEFAULT_LIMIT + 2;
        let build = |count: usize, limit| report_of(&near_rows(count), &probe, limit);

        let cut = build(over, None);
        assert_eq!(cut["verdict"], "read-first");
        assert_eq!(cut["candidates"].as_array().unwrap().len(), DEFAULT_LIMIT);
        assert_eq!(
            cut["limited"],
            json!({ "shown": DEFAULT_LIMIT, "total": over })
        );
        assert!(build(DEFAULT_LIMIT, None).get("limited").is_none());
        let explicit = build(over, Some(2));
        assert_eq!(explicit["candidates"].as_array().unwrap().len(), over);
        assert!(explicit.get("limited").is_none());
    }

    #[test]
    fn a_direction_probe_lists_open_and_decided_directions_on_its_ground() {
        let direction = |id: &str, status: &str, area: &str| {
            set(
                set(live_row(id, area, id), FIELD_KIND, KIND_DIRECTION),
                FIELD_STATUS,
                status,
            )
        };
        let cited = set(
            direction("B-00000004", STATUS_OPEN, ""),
            FIELD_EVIDENCE,
            vec!["glimpse/src/app.rs:40"],
        );
        let doc = store(
            vec![
                direction("B-00000001", STATUS_OPEN, "glimpse"),
                direction("B-00000002", STATUS_PROMOTED, "glimpse/src"),
                direction("B-00000003", STATUS_PARKED, "glimpse/src/view/items.rs"),
                cited,
                direction("B-00000005", STATUS_OPEN, "glimpse-extras"),
                direction("B-00000006", STATUS_RESOLVED, "glimpse/src"),
                live_row("B-00000007", "glimpse/src", UNRELATED),
            ],
            vec![
                direction("B-00000008", STATUS_DISMISSED, "glimpse/src"),
                direction("B-00000009", STATUS_RESOLVED, "glimpse/src"),
            ],
        );
        let ids = |area: &str, evidence: &[String]| {
            let probe = Probe::new("zzz", Some(KIND_DIRECTION), Some(area), evidence, &[]);
            let found = Store::new(&doc).evaluate(&probe).directions.unwrap();
            let mut ids: Vec<_> = found.iter().map(|row| row.text(FIELD_ID)).collect();
            ids.sort_unstable();
            ids
        };
        let all = ["B-00000001", "B-00000003", "B-00000004", "B-00000008"];
        assert_eq!(ids("glimpse/src", &[]), all);
        assert_eq!(
            ids("", &["glimpse/src/app.rs:9".to_owned()]),
            ["B-00000001", "B-00000004", "B-00000008"]
        );
        assert!(ids("", &[]).is_empty());
    }

    #[test]
    fn a_direction_probe_lists_the_closest_wording_first() {
        let direction = |id: &str, summary: &str| {
            set(
                live_row(id, "glimpse/src", summary),
                FIELD_KIND,
                KIND_DIRECTION,
            )
        };
        let doc = store(
            vec![
                direction("B-00000001", "colour rows by age"),
                direction("B-00000002", "zoom on ctrl and scroll"),
            ],
            vec![],
        );
        let probe = Probe::new(
            "zoom with ctrl plus",
            Some(KIND_DIRECTION),
            Some("glimpse/src"),
            &[],
            &[],
        );
        let found = Store::new(&doc).evaluate(&probe).directions.unwrap();
        let ids: Vec<_> = found.iter().map(|row| row.text(FIELD_ID)).collect();
        assert_eq!(ids, ["B-00000002", "B-00000001"]);
    }

    #[test]
    fn a_batch_grades_each_probe_on_its_own_line() {
        let text = format!(
            "{}\n\n{}\n",
            json!({"summary": FLAKE_SUMMARY, "kind": KIND_DEFECT, "area": FLAKE_AREA}),
            json!({"summary": UNRELATED, "tags": ["ci"], "evidence": ["src/a.rs:1"]}),
        );
        let report = batch_of(&populated(), &text);
        let results = report["results"].as_array().unwrap();
        assert_eq!(results.len(), 2);
        assert_eq!(results[0]["line"], 1);
        assert_eq!(results[0]["verdict"], "duplicate");
        assert_eq!(results[0]["candidates"][0]["id"], "B-a1b2c3d4");
        assert_eq!(results[1]["line"], 3);
        assert_eq!(results[1]["summary"], UNRELATED);
        assert_eq!(results[1]["verdict"], "novel");
        assert_eq!(report["thresholds"]["read_first"], SIMILARITY_READ);
    }

    #[test]
    fn a_batch_row_caps_its_candidates_at_the_default() {
        let total = DEFAULT_LIMIT + 2;
        let report = batch_of(
            &near_rows(total),
            &json!({"summary": RENAME_SUMMARY}).to_string(),
        );
        let row = &report["results"][0];
        assert_eq!(row["candidates"].as_array().unwrap().len(), DEFAULT_LIMIT);
        assert_eq!(
            row["limited"],
            json!({ "shown": DEFAULT_LIMIT, "total": total })
        );
    }

    #[test]
    fn a_row_with_two_stray_keys_is_refused_naming_both() {
        let err = parse_probes(r#"{"summary":"x","are":"y","knd":"bug"}"#)
            .err()
            .expect("stray keys are refused");
        assert_eq!(
            err.to_string(),
            "line 1: unknown keys `are`, `knd` — expected one of summary, kind, area, evidence, \
             tags"
        );
    }

    #[test]
    fn a_bad_batch_line_is_refused_by_its_line_number() {
        let cases = [
            ("{\"summary\":\"ok\"}\n{\"summary\":", "line 2: "),
            ("[1]", "line 1: "),
            ("\n{\"kind\":\"bug\"}", "line 2: `summary` is required"),
            (
                "{\"summary\":\"x\",\"are\":\"y\"}",
                "line 1: unknown key `are`",
            ),
            (
                "{\"summary\":\"x\",\"tags\":\"ci\"}",
                "line 1: `tags` must be an array",
            ),
            (
                "{\"summary\":\"x\",\"evidence\":[1]}",
                "line 1: `evidence` holds a non-string entry",
            ),
            ("{\"summary\":3}", "line 1: `summary` must be a string"),
            (
                "{\"summary\":\"x\"}\n{\"summary\":\" \"}",
                "line 2: `summary` is blank",
            ),
            ("\n  \n", "names no rows"),
        ];
        for (text, expected) in cases {
            let err = parse_probes(text)
                .err()
                .unwrap_or_else(|| panic!("{text:?}"));
            assert_eq!(kind_of(&err), "validation", "{text:?}");
            let message = format!("{err:#}");
            assert!(message.contains(expected), "{text:?}: {message}");
            let tagged = err
                .downcast_ref::<crate::errors::TaggedError>()
                .map(|t| t.arg);
            // A line that is not a JSON object is refused before any row
            // exists, by the shared parser, which names no flag.
            if !matches!(text, "[1]") && !text.ends_with("\"summary\":") {
                assert_eq!(tagged, Some(Some("ndjson")), "{text:?}");
            }
        }
    }

    #[test]
    fn round4_keeps_a_threshold_comparison_readable() {
        assert_eq!(round4(2.0 / 3.0), 0.6667);
        assert_eq!(round4(1.0), 1.0);
    }
}
