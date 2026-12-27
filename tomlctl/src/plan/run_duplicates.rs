//! The `plan run duplicates` leaf: joins the `toml duplicates` block of a
//! duplicate check's note with the outcomes the orchestrator gives, and stores
//! them as one `[[duplicates]]` row.
//!
//! It decides no outcome. Every fault in the block and in the outcomes is named
//! in one refusal, so one correction is enough.

use anyhow::Result;
use serde_json::{Map, Value as JsonValue, json};
use toml::{Table, Value as TomlValue};

use super::claims::escapes;
use super::emit::load_milestone_store;
use super::milestone::refuse;
use super::run_look::check_keys;
use super::run_note::{self, Placement};
use super::run_notes::{NoteRead, read_note};
use super::schema::PlanStore;
use super::schema_duplicates::{
    Duplicate, DuplicateCheck, DuplicateClass, DuplicateOutcome, DuplicateSource,
};
use super::store;
use crate::cli::PlanRunDuplicatesArgs;
use crate::errors::{ErrorKind, tagged_err};
use crate::generated::canonical_path;
use crate::io::{parse_toml_reason, read_ndjson_source, relativise, repo_or_cwd_root};
use crate::items::{parse_ndjson_objects, row_err, row_ids, row_string};
use crate::output::print_json_compact;
use crate::tasks::schema::{Store, normal_path};

type Row = Map<String, JsonValue>;

const INFO_STRING: &str = "toml duplicates";
const ROWS_KEY: &str = "duplicate";
const OUTCOME_KEYS: [&str; 5] = ["n", "outcome", "tasks", "item", "why"];

/// A duplicate as the note names it, before its outcome is known.
struct Noted {
    what: String,
    copies: Vec<String>,
    home: String,
    class: DuplicateClass,
    shipped: bool,
    older: bool,
}

struct Settled {
    outcome: DuplicateOutcome,
    tasks: Vec<u32>,
    item: String,
    why: String,
}

pub(super) fn run(args: PlanRunDuplicatesArgs) -> Result<()> {
    let PlanRunDuplicatesArgs {
        target,
        milestone,
        source,
        folder,
        note,
        ndjson,
        integrity,
    } = args;
    let slug = target.slug.as_str();
    let source = DuplicateSource::parse(&source).ok_or_else(|| {
        refuse(format!(
            "`--source` is `{source}` — expected one of {}",
            DuplicateSource::VOCABULARY.join(", ")
        ))
    })?;
    let folder = folder_of(source, folder.as_deref())?;
    let tasks = load_milestone_store(slug, &milestone, integrity.verify_integrity)?;
    let root = repo_or_cwd_root()?;
    let path = root.join(normal_path(&note));
    let text = match read_note(&store::authored_dir(slug)?, &path.to_string_lossy())? {
        NoteRead::Text(text) => text,
        NoteRead::Missing => {
            return Err(tagged_err(
                ErrorKind::NotFound,
                None,
                format!("the note `{note}` is missing"),
            ));
        }
        NoteRead::Outside => {
            return Err(refuse(format!(
                "the note `{note}` resolves outside the flow's `docs/flows/{slug}/`"
            )));
        }
    };
    let noted =
        read_block(&text).map_err(|reason| refuse(format!("the note `{note}`: {reason}")))?;
    let rows = match ndjson {
        Some(src) => parse_ndjson_objects(&read_ndjson_source(&src)?)?,
        None => Vec::new(),
    };
    let found = join(noted, &rows, &tasks)
        .map_err(|faults| refuse(format!("nothing was stored: {}", faults.join("; "))))?;

    let check = DuplicateCheck {
        milestone,
        source,
        folder,
        note: relativise(&root, &path),
        at: crate::time::now_toml_datetime()?,
        found,
    };
    let mut report = json!({
        "ok": true,
        "milestone": check.milestone,
        "source": check.source.as_str(),
    });
    if let Some(object) = report.as_object_mut() {
        object.extend(check.counts().to_json());
    }
    store::mutate(&store::resolve(slug)?, &integrity, |plan| {
        upsert(plan, check);
        Ok(())
    })?;
    print_json_compact(&report)
}

/// The folder as it is stored, so that two spellings of one folder share a row.
fn folder_of(source: DuplicateSource, given: Option<&str>) -> Result<String> {
    let folder = match (source, given.map(str::trim)) {
        (DuplicateSource::Check, None) => return Ok(String::new()),
        (DuplicateSource::Check, Some(_)) => {
            return Err(refuse(
                "`--folder` goes with `--source survey`: a check reads its whole milestone"
                    .to_string(),
            ));
        }
        (DuplicateSource::Survey, None | Some("")) => {
            return Err(refuse(
                "`--source survey` needs `--folder`, the folder that was surveyed".to_string(),
            ));
        }
        (DuplicateSource::Survey, Some(folder)) => folder,
    };
    if let Some(reason) = escapes(folder) {
        return Err(refuse(format!(
            "`--folder` `{folder}` {reason}: it takes a repo-relative folder"
        )));
    }
    let canonical = canonical_path(folder);
    Ok(if canonical.is_empty() {
        ".".to_string()
    } else {
        canonical
    })
}

/// The duplicates of the note's block in order, a faulty entry as its faults.
/// `Err` when there is no block to read.
fn read_block(text: &str) -> Result<Vec<Result<Noted, Vec<String>>>, String> {
    let lines: Vec<&str> = text.lines().collect();
    let body = run_note::find_block(&lines, INFO_STRING, Placement::Anywhere).ok_or_else(|| {
        format!(
            "it holds no `{INFO_STRING}` block, which is not the same as no duplicates: a check \
             that found none leaves an empty block"
        )
    })??;
    let table = parse_toml_reason(&body)
        .map_err(|e| format!("the `{INFO_STRING}` block is not valid TOML: {e}"))?;
    if let Some(key) = table.keys().find(|key| *key != ROWS_KEY) {
        return Err(format!(
            "the `{INFO_STRING}` block holds the unknown key `{key}`"
        ));
    }
    let Some(entries) = table.get(ROWS_KEY) else {
        return Ok(Vec::new());
    };
    let entries = entries
        .as_array()
        .ok_or_else(|| format!("`{ROWS_KEY}` is not an array of tables"))?;
    Ok(entries.iter().map(noted).collect())
}

/// The value read, or `None` with its fault added to `faults`.
fn kept<T, E: ToString>(faults: &mut Vec<String>, read: Result<T, E>) -> Option<T> {
    read.map_err(|fault| faults.push(fault.to_string())).ok()
}

/// One `[[duplicate]]` entry. `Err` names everything that is wrong with it.
fn noted(item: &TomlValue) -> Result<Noted, Vec<String>> {
    let mut entry = item
        .as_table()
        .ok_or_else(|| vec!["it is not a table".to_string()])?
        .clone();
    let mut faults = Vec::new();

    let mut flag = |key: &str| {
        let read = entry
            .remove(key)
            .and_then(|value| value.as_bool())
            .ok_or_else(|| format!("its `{key}` must be true or false"));
        kept(&mut faults, read)
    };
    let shipped = flag("shipped");
    let older = flag("older");

    let mut text = |key: &str| {
        let alone: Table = entry
            .remove(key)
            .map(|value| (key.to_string(), value))
            .into_iter()
            .collect();
        run_note::strings(&alone, ROWS_KEY, [key]).map(|[text]| text)
    };
    let what = text("what").and_then(|what| {
        run_note::require(&[("what", &what)])?;
        Ok(what)
    });
    let what = kept(&mut faults, what);
    let home = kept(&mut faults, text("home"));
    let class = text("class").and_then(|class| {
        DuplicateClass::parse(&class).ok_or_else(|| {
            format!(
                "its `class` is `{class}`, expected one of {}",
                DuplicateClass::VOCABULARY.join(", ")
            )
        })
    });
    let class = kept(&mut faults, class);

    let copies = entry
        .remove("copies")
        .map(|value| run_note::string_list(&value, "copies"))
        .transpose()
        .and_then(|copies| {
            copies
                .filter(|copies| !copies.is_empty())
                .ok_or_else(|| "it has no `copies`".to_string())
        });
    let copies = kept(&mut faults, copies);

    // Only unknown keys are left; one at a time, since `strings` names one.
    for unknown in entry {
        kept(
            &mut faults,
            run_note::strings(&Table::from_iter([unknown]), ROWS_KEY, []),
        );
    }
    match (what, copies, home, class, shipped, older) {
        (Some(what), Some(copies), Some(home), Some(class), Some(shipped), Some(older))
            if faults.is_empty() =>
        {
            Ok(Noted {
                what,
                copies,
                home,
                class,
                shipped,
                older,
            })
        }
        _ => Err(faults),
    }
}

/// Each duplicate with the outcome whose `n` is its place, or every fault.
fn join(
    noted: Vec<Result<Noted, Vec<String>>>,
    rows: &[(usize, Row)],
    tasks: &Store,
) -> Result<Vec<Duplicate>, Vec<String>> {
    let mut faults = Vec::new();
    let mut given: Vec<Option<Result<Settled, Vec<String>>>> = noted.iter().map(|_| None).collect();
    for (line, row) in rows {
        let settled = settle(*line, row, tasks);
        let fault = match place_of(*line, row, given.len()) {
            Err(err) => err.to_string(),
            Ok(place) if given[place].is_some() => {
                format!(
                    "line {line}: duplicate {} already has an outcome",
                    place + 1
                )
            }
            Ok(place) => {
                given[place] = Some(settled);
                continue;
            }
        };
        faults.push(fault);
        faults.extend(settled.err().unwrap_or_default());
    }

    let mut found = Vec::with_capacity(noted.len());
    for (index, (noted, settled)) in noted.into_iter().zip(given).enumerate() {
        let n = index + 1;
        let settled = settled.unwrap_or_else(|| Err(vec![format!("duplicate {n} has no outcome")]));
        match (noted, settled) {
            (Ok(noted), Ok(settled)) => found.push(joined(noted, settled)),
            (noted, settled) => {
                let in_note = noted.err().unwrap_or_default();
                faults.extend(
                    in_note
                        .iter()
                        .map(|fault| format!("duplicate {n} in the note: {fault}")),
                );
                faults.extend(settled.err().unwrap_or_default());
            }
        }
    }
    if faults.is_empty() {
        Ok(found)
    } else {
        Err(faults)
    }
}

/// The 0-based place of the duplicate a row answers for.
fn place_of(line: usize, row: &Row, count: usize) -> Result<usize> {
    let raw = row
        .get("n")
        .ok_or_else(|| row_err(line, "it has no `n`, the duplicate's place in the note"))?;
    raw.as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .filter(|n| (1..=count).contains(n))
        .map(|n| n - 1)
        .ok_or_else(|| {
            row_err(
                line,
                format!("`n` is `{raw}`, which is no place in the note: it names {count}"),
            )
        })
}

/// What a row says became of its duplicate, or everything wrong with the row
/// but its place.
fn settle(line: usize, row: &Row, tasks: &Store) -> Result<Settled, Vec<String>> {
    let mut faults = Vec::new();
    // One key at a time, since `check_keys` names one.
    for (key, value) in row {
        let alone = Row::from_iter([(key.clone(), value.clone())]);
        kept(
            &mut faults,
            check_keys(&alone, &OUTCOME_KEYS, &format!("line {line}")),
        );
    }
    let text = |key: &str| -> Result<String> {
        Ok(row_string(line, key, row.get(key))?
            .map(|text| text.trim().to_string())
            .unwrap_or_default())
    };
    let outcome = text("outcome").and_then(|word| {
        DuplicateOutcome::parse(&word).ok_or_else(|| {
            row_err(
                line,
                format!(
                    "`outcome` is `{word}` — expected one of {}",
                    DuplicateOutcome::VOCABULARY.join(", ")
                ),
            )
        })
    });
    let outcome = kept(&mut faults, outcome);
    let ids =
        kept(&mut faults, row_ids(line, "tasks", row.get("tasks"))).map(Option::unwrap_or_default);
    let item = kept(&mut faults, text("item"));
    let why = kept(&mut faults, text("why"));

    let blank = |text: &Option<String>| text.as_ref().is_some_and(String::is_empty);
    let missing = match outcome {
        Some(DuplicateOutcome::Fixed) if ids.as_ref().is_some_and(Vec::is_empty) => {
            Some("`tasks`, the tasks that fix it")
        }
        Some(DuplicateOutcome::Deferred) if blank(&item) => {
            Some("`item`, the backlog item that holds it")
        }
        Some(DuplicateOutcome::Dropped | DuplicateOutcome::Left) if blank(&why) => Some("`why`"),
        _ => None,
    };
    if let Some((outcome, missing)) = outcome.zip(missing) {
        faults.push(format!(
            "line {line}: `{}` needs {missing}",
            outcome.as_str()
        ));
    }
    let unknown: Vec<String> = ids
        .iter()
        .flatten()
        .filter(|id| !tasks.items.iter().any(|row| row.id == **id))
        .map(u32::to_string)
        .collect();
    if !unknown.is_empty() {
        faults.push(format!(
            "line {line}: the task store has no task {}",
            unknown.join(", ")
        ));
    }
    match (outcome, ids, item, why) {
        (Some(outcome), Some(tasks), Some(item), Some(why)) if faults.is_empty() => Ok(Settled {
            outcome,
            tasks,
            item,
            why,
        }),
        _ => Err(faults),
    }
}

fn joined(noted: Noted, settled: Settled) -> Duplicate {
    let Noted {
        what,
        copies,
        home,
        class,
        shipped,
        older,
    } = noted;
    let Settled {
        outcome,
        tasks,
        item,
        why,
    } = settled;
    Duplicate {
        what,
        copies,
        home,
        class,
        shipped,
        older,
        outcome,
        tasks,
        item,
        why,
    }
}

/// Replaces the row of the same `(milestone, source, folder)` in place, or
/// appends one, so a rerun leaves one row.
fn upsert(plan: &mut PlanStore, check: DuplicateCheck) {
    match plan.duplicates.iter_mut().find(|known| {
        known.milestone == check.milestone
            && known.source == check.source
            && known.folder == check.folder
    }) {
        Some(existing) => *existing = check,
        None => plan.duplicates.push(check),
    }
}
