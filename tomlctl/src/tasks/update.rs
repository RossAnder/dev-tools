//! The `update` write verb.
//!
//! Every assignment is compared against what the row already holds, so the
//! returned field list is what actually moved; a re-issued value reports nothing.
//!
//! `ref` moves only through `--ref`: the specs, links and change trail key on
//! it, and it is derived off the title, so a `--set title=` deriving a
//! different ref is refused unless `--ref` moves the key with it.
//!
//! On an audited store each moved plan field needs a `reason` and writes a
//! `Change`, whose `old` and `new` hold a structured value as compact JSON. Only
//! an `--ndjson` row can carry a reason, so the positional form is refused on
//! those fields. A refusal on any row persists nothing.
//!
//! A patch taking a path off `files` drops the row's note on it in the same
//! write, audited as a `file_notes` move.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use anyhow::Result;
use serde_json::{Value as JsonValue, json};

use super::add::{
    SpecMode, SpecPatch, file_notes_from_row, reject_unclaimed_notes, reject_undeclared_milestone,
    reject_unknown_premise_targets, supplied_probe_refusal,
};
use super::graph::{Node, Tense, build_or_refuse, nodes_of};
use super::schema::{
    Accept, BacklogLink, Change, DEFAULT_ACTOR, Effort, FileKind, FileNote, MILESTONE_REF_PREFIX,
    Premise, Status, Store, TaskRow, TaskSpec, unknown_task,
};
use super::show::{accept_json, means_json, premises_json};
use super::{slug, store};
use crate::cli::{WriteIntegrityArgs, strict_read, write_integrity_opts};
use crate::concern_owners::{self, NewOwner};
use crate::convert::{distinct, one_line, same_text};
use crate::errors::{ErrorKind, tagged_err};
use crate::fields::split_pair;
use crate::generated::path_key;
use crate::git_stdin::git_at;
use crate::io::repo_or_cwd_root;
use crate::items::{parse_ndjson_batch, row_err, row_string, row_strings, unknown_keys};
use crate::plan::schema::Provides;

/// Row fields `--set` reaches, in the order the refusal message lists them.
const SETTABLE: [&str; 11] = [
    "action",
    "agent",
    "commit",
    "coupling",
    "detail",
    "effort",
    "files",
    "milestone",
    "needs",
    "status",
    "title",
];

/// Fields taking a comma-separated list rather than a scalar. They leave the
/// row-local assignment path: two are edges the whole store validates, and
/// all three are compared against the row's value before anything moves.
const LISTS: [&str; 3] = ["coupling", "files", "needs"];

pub(crate) struct UpdateFields {
    pub(crate) status: Option<String>,
    pub(crate) agent: Option<String>,
    pub(crate) commit: Option<String>,
    pub(crate) milestone: Option<String>,
    pub(crate) task_ref: Option<String>,
    pub(crate) set: Vec<String>,
}

impl UpdateFields {
    /// Every value given for the row's commit, as `commit` or as `--set commit=`.
    fn commit_values(&self) -> impl Iterator<Item = &str> {
        let set = self
            .set
            .iter()
            .filter_map(|pair| pair.split_once('='))
            .filter(|(key, _)| *key == "commit")
            .map(|(_, value)| value);
        self.commit.as_deref().into_iter().chain(set)
    }
}

#[cfg(test)]
pub(crate) fn update(
    path: &Path,
    integrity: &WriteIntegrityArgs,
    id: u32,
    fields: UpdateFields,
) -> Result<Vec<&'static str>> {
    let ids = [id];
    let group = Patch::positional(&ids, &fields);
    let mut outcomes = run(path, integrity, false, |store| {
        apply(store, std::slice::from_ref(&group))
    })?;
    Ok(outcomes.remove(0).changed)
}

/// Rows patched alike. `row` is `None` for the positional form, which has no
/// `spec` or `reason` channel.
struct Patch<'a> {
    ids: &'a [u32],
    fields: &'a UpdateFields,
    row: Option<&'a RowChannel>,
}

impl<'a> Patch<'a> {
    fn positional(ids: &'a [u32], fields: &'a UpdateFields) -> Self {
        Self {
            ids,
            fields,
            row: None,
        }
    }
}

/// One field a patch moved, as an audit row records it.
struct Move {
    field: &'static str,
    old: String,
    new: String,
}

/// One patched row: its id, its `ref` as the write left it (so a `--ref`
/// rename reports the new key), and the fields that moved.
pub(crate) struct Outcome {
    pub(crate) id: u32,
    pub(crate) r#ref: String,
    pub(crate) changed: Vec<&'static str>,
    /// What the row's file notes declare an owner of, when the patch stamped a
    /// commit on a done row; empty otherwise.
    owned: Vec<Owned>,
}

struct Owned {
    concern: String,
    file: String,
    /// The `files` entries, as stored, whose tasks should see the owner.
    seen_from: Vec<String>,
}

impl Owned {
    /// What answers the concern in the owner's file: the entry whose `owns`
    /// names it, else the file's only entry, else `""`. Also `""` when the file
    /// under `root` does not hold it.
    fn symbol(&self, root: &Path, provides: &[Provides]) -> String {
        let owner = path_key(&self.file);
        let on_file: Vec<&Provides> = provides
            .iter()
            .filter(|p| path_key(&p.path) == owner)
            .collect();
        let named = on_file.iter().find(|p| same_text(&p.owns, &self.concern));
        let entry = match (named, on_file.as_slice()) {
            (Some(entry), _) | (None, [entry]) => entry,
            _ => return String::new(),
        };
        // The owner record refuses a symbol of more than one line.
        let symbol = one_line(&entry.symbol);
        if concern_owners::file_holds_symbol(root, &self.file, &symbol) {
            symbol
        } else {
            String::new()
        }
    }
}

/// Records in the project's owner record what each stamped row of `outcomes`
/// owns, returning the report rows of the entries written and of those refused.
/// The stamps have landed by then, so no failure here is an error of the verb.
pub(crate) fn record_owners(
    slug: &str,
    outcomes: &[Outcome],
    integrity: &WriteIntegrityArgs,
) -> (Vec<JsonValue>, Vec<JsonValue>) {
    // Without a root every append below fails too, and reports why.
    let root = &repo_or_cwd_root().unwrap_or_default();
    let plan = outcomes
        .iter()
        .any(|outcome| !outcome.owned.is_empty())
        .then(|| crate::plan::store::resolve(slug).ok())
        .flatten()
        .and_then(|path| crate::plan::store::load_readable(&path));
    let entries = outcomes.iter().flat_map(|outcome| {
        let attempt = plan
            .as_ref()
            .and_then(|plan| plan.latest_attempt(outcome.id));
        let provides = attempt.map_or(&[][..], |attempt| &attempt.provides);
        outcome.owned.iter().map(move |owned| {
            let files = owned.seen_from.iter().map(String::as_str);
            let entry = NewOwner {
                concern: owned.concern.clone(),
                owner: owned.file.clone(),
                symbol: owned.symbol(root, provides),
                paths: concern_owners::path_globs(root, files),
                source: format!("{slug} task {}", outcome.r#ref),
            };
            (outcome.id, entry)
        })
    });
    concern_owners::record_each("task", entries, write_integrity_opts(integrity))
}

/// Patches every id in one write, returning each id's outcome in the order
/// given (a repeated id is patched once). Every id is resolved before any row
/// moves, and a refusal on any row aborts the write.
pub(crate) fn update_many(
    path: &Path,
    integrity: &WriteIntegrityArgs,
    ids: &[u32],
    fields: UpdateFields,
    dry_run: bool,
) -> Result<Vec<Outcome>> {
    let unique = distinct(ids.iter().copied());
    if unique.len() > 1 && fields.task_ref.is_some() {
        return Err(tagged_err(
            ErrorKind::Validation,
            None,
            "--ref names one row's key, so it takes a single task id".to_string(),
        ));
    }
    verify_commits(path, [&fields])?;
    run(path, integrity, dry_run, |store| {
        apply(store, &[Patch::positional(&unique, &fields)])
    })
}

/// Refuses each non-empty commit value the patches set, as `commit` or as
/// `--set commit=`, that `git rev-parse --verify <value>^{commit}` does not
/// resolve in the repository holding the store. An empty value clears a stamp
/// and is not checked. Each distinct value costs one git process.
fn verify_commits<'a>(
    path: &Path,
    patches: impl IntoIterator<Item = &'a UpdateFields>,
) -> Result<()> {
    let values: BTreeSet<&str> = patches
        .into_iter()
        .flat_map(UpdateFields::commit_values)
        .collect();
    let dir = path
        .parent()
        .filter(|dir| !dir.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    values
        .into_iter()
        .filter(|value| !value.is_empty())
        .try_for_each(|value| verify_commit(dir, value))
}

fn verify_commit(dir: &Path, value: &str) -> Result<()> {
    let refuse = |why: String| {
        tagged_err(
            ErrorKind::Validation,
            None,
            format!("commit `{value}` names no commit: {why}"),
        )
    };
    // A stamp must be a sha: a ref such as `HEAD` or a branch name resolves
    // too, but names a different commit once it moves. Hex alone also keeps a
    // leading `-` from reaching git as an option.
    if !(4..=64).contains(&value.len()) || !value.bytes().all(|b| b.is_ascii_hexdigit()) {
        return Err(refuse(
            "a stamp is a hex sha of 4 to 64 digits, not a ref or revision expression; \
             stamp the sha `git rev-parse HEAD` prints"
                .to_string(),
        ));
    }
    let out = git_at(dir)
        .args(["rev-parse", "--verify", "--quiet"])
        .arg(format!("{value}^{{commit}}"))
        .output()
        .map_err(|err| refuse(format!("git could not be run to verify it ({err})")))?;
    if out.status.success() {
        return Ok(());
    }
    let stderr = String::from_utf8_lossy(&out.stderr);
    let why = match stderr.lines().map(str::trim).find(|line| !line.is_empty()) {
        Some(line) => format!("git rev-parse in {} said: {line}", dir.display()),
        None => format!(
            "`git rev-parse --verify {value}^{{commit}}` resolves nothing in {} — \
             stamp the full sha of a commit that exists, or pass an empty value to clear the stamp",
            dir.display()
        ),
    };
    Err(refuse(why))
}

/// A dry run runs `f` through `store::preview`, which writes nothing. A real
/// update previews first and writes nothing when no row moves, since a write
/// re-serialises the whole store: a spec echoed back unchanged leaves the
/// bytes as they were. A refused preview falls through to the write, which
/// refuses with its own error.
fn run(
    path: &Path,
    integrity: &WriteIntegrityArgs,
    dry_run: bool,
    f: impl Fn(&mut Store) -> Result<Vec<Outcome>>,
) -> Result<Vec<Outcome>> {
    if dry_run {
        return store::preview(path, integrity, f);
    }
    if let Ok(outcomes) = store::preview(path, integrity, &f)
        && outcomes.iter().all(|outcome| outcome.changed.is_empty())
    {
        return Ok(outcomes);
    }
    let outcomes = store::mutate(path, integrity, f)?;
    if store::has_plan_store(path)
        && outcomes
            .iter()
            .any(|outcome| outcome.changed.contains(&"status"))
    {
        crate::plan::progress::refresh_for_store(path);
    }
    Ok(outcomes)
}

/// One `--ndjson` row: the ids it patches and the values it sets on each of them.
pub(crate) struct BatchRow {
    pub(crate) ids: Vec<u32>,
    pub(crate) fields: UpdateFields,
    channel: RowChannel,
}

/// What only an `--ndjson` row can carry, against the source line a refusal names.
/// A row naming several ids applies `spec` to each.
struct RowChannel {
    line: usize,
    spec: Option<SpecPatch>,
    links: RowLinks,
    reason: String,
    actor: String,
}

/// A row's replacements for what it holds in `[[file_notes]]` and
/// `[[backlog_links]]`. `None` leaves the stored value; an empty value clears it.
struct RowLinks {
    file_notes: Option<Vec<(String, String)>>,
    closes: Option<Vec<String>>,
    refs: Option<Vec<String>>,
}

/// Keys an `--ndjson` row may carry, in the order the refusal lists them.
const ROW_KEYS: [&str; 13] = [
    "ids",
    "id",
    "status",
    "agent",
    "commit",
    "ref",
    "set",
    "spec",
    "file_notes",
    "closes",
    "refs",
    "reason",
    "actor",
];

/// Applies every row in one write, reporting each id's outcome in row order.
/// Every id of every row is resolved before any row moves, and a refusal on
/// any row aborts the whole batch.
pub(crate) fn update_rows(
    path: &Path,
    integrity: &WriteIntegrityArgs,
    rows: &[BatchRow],
    dry_run: bool,
) -> Result<Vec<Outcome>> {
    let patches: Vec<_> = rows
        .iter()
        .map(|row| Patch {
            ids: &row.ids,
            fields: &row.fields,
            row: Some(&row.channel),
        })
        .collect();
    verify_commits(path, rows.iter().map(|row| &row.fields))?;
    run(path, integrity, dry_run, |store| apply(store, &patches))
}

/// Reads `update --ndjson` rows into [`BatchRow`]s. A task named by two rows
/// is refused: only one row's values could be the ones that land.
pub(crate) fn rows_from_ndjson(text: &str) -> Result<Vec<BatchRow>> {
    let objects = parse_ndjson_batch(text)?;
    let mut owner: BTreeMap<u32, usize> = BTreeMap::new();
    let mut rows = Vec::with_capacity(objects.len());
    for (line, object) in objects {
        let row = batch_row(line, &object)?;
        for id in &row.ids {
            if let Some(first) = owner.insert(*id, line) {
                return Err(row_err(
                    line,
                    format!(
                        "task {id} is already patched by line {first} — give each task one row"
                    ),
                ));
            }
        }
        rows.push(row);
    }
    Ok(rows)
}

/// The refusal of a row's stray keys: where each one that has a place belongs,
/// then `unknown`, which names them all, unless every one has a place.
fn stray_keys(object: &serde_json::Map<String, serde_json::Value>, unknown: String) -> String {
    let stray = || {
        object
            .keys()
            .filter(|key| !ROW_KEYS.contains(&key.as_str()))
    };
    let mut said: Vec<String> = stray()
        .filter_map(|key| {
            if key.starts_with("spec.") {
                Some(dotted_spec_key(key))
            } else if settable(key).is_ok() {
                Some(format!(
                    "`{key}` is a `set` field — give it inside `set`, as `\"set\":{{\"{key}\":…}}`"
                ))
            } else {
                None
            }
        })
        .collect();
    if said.len() < stray().count() {
        said.push(unknown);
    }
    said.join("; ")
}

fn batch_row(line: usize, object: &serde_json::Map<String, serde_json::Value>) -> Result<BatchRow> {
    use serde_json::Value;
    let refuse = |message: String| row_err(line, message);
    let type_name = crate::convert::json_type_name;

    if let Some(unknown) = unknown_keys(object, &ROW_KEYS) {
        return Err(refuse(stray_keys(object, unknown)));
    }

    let ids = match (object.get("ids"), object.get("id")) {
        (Some(_), Some(_)) => return Err(refuse("give `ids` or `id`, not both".to_string())),
        (None, None) => return Err(refuse("names no task — give `ids` or `id`".to_string())),
        (None, Some(value)) => vec![
            json_id(value).ok_or_else(|| refuse(format!("`id` takes a task id, got {value}")))?,
        ],
        (Some(Value::Array(values)), None) => values
            .iter()
            .map(|value| {
                json_id(value)
                    .ok_or_else(|| refuse(format!("`ids` holds `{value}`, not a task id")))
            })
            .collect::<Result<Vec<_>>>()?,
        (Some(Value::String(list)), None) => list
            .split(',')
            .map(str::trim)
            .filter(|part| !part.is_empty())
            .map(|part| {
                part.parse::<u32>()
                    .map_err(|_| refuse(format!("`ids` holds `{part}`, not a task id")))
            })
            .collect::<Result<Vec<_>>>()?,
        (Some(other), None) => {
            return Err(refuse(format!(
                "`ids` takes an array of task ids or a comma-separated string, got {}",
                type_name(other)
            )));
        }
    };
    let ids = distinct(ids);
    if ids.is_empty() {
        return Err(refuse("`ids` names no task".to_string()));
    }

    let text = |key: &str| row_string(line, key, object.get(key));
    let status = text("status")?;
    let agent = text("agent")?;
    let commit = text("commit")?;
    let task_ref = text("ref")?;
    if task_ref.is_some() && ids.len() > 1 {
        return Err(refuse(
            "`ref` names one row's key, so its row takes a single task id".to_string(),
        ));
    }

    let set = match object.get("set") {
        None => Vec::new(),
        Some(Value::Object(pairs)) => pairs
            .iter()
            .map(|(key, value)| {
                if key == "ref" {
                    return Err(refuse(
                        "`ref` is a row key, not a `set` field — give it beside `ids`".to_string(),
                    ));
                }
                if key.starts_with("spec.") {
                    return Err(refuse(dotted_spec_key(key)));
                }
                if ["status", "agent", "commit"].contains(&key.as_str())
                    && object.contains_key(key.as_str())
                {
                    return Err(refuse(format!(
                        "`{key}` was given both as a row key and in `set`"
                    )));
                }
                settable(key).map_err(|err| err.context(format!("line {line}")))?;
                let value = match value {
                    Value::String(value) => value.clone(),
                    Value::Number(number) if number.is_u64() || number.is_i64() => {
                        number.to_string()
                    }
                    // A list field written as a TOML array; the scalar path
                    // takes the same values comma-separated, so an element
                    // holding a comma would land as two entries.
                    Value::Array(parts) if LISTS.contains(&key.as_str()) => parts
                        .iter()
                        .map(|part| match part {
                            Value::String(part) if part.contains(',') => Err(refuse(format!(
                                "`set.{key}` holds `{part}`, and an entry may not contain a comma"
                            ))),
                            Value::String(part) => Ok(part.clone()),
                            Value::Number(part) if part.is_u64() => Ok(part.to_string()),
                            other => Err(refuse(format!(
                                "`set.{key}` holds {}, not a string or task id",
                                type_name(other)
                            ))),
                        })
                        .collect::<Result<Vec<_>>>()?
                        .join(","),
                    other => {
                        return Err(refuse(format!(
                            "`set.{key}` takes a string, got {}",
                            type_name(other)
                        )));
                    }
                };
                Ok(format!("{key}={value}"))
            })
            .collect::<Result<Vec<_>>>()?,
        Some(other) => {
            return Err(refuse(format!(
                "`set` takes a table of field = value pairs, got {}",
                type_name(other)
            )));
        }
    };

    let spec = object
        .get("spec")
        .map(|raw| SpecPatch::parse(line, raw, SpecMode::Echo))
        .transpose()?;
    if ids.len() > 1 && spec.as_ref().is_some_and(|spec| spec.echoed_ref.is_some()) {
        return Err(refuse(
            "`spec.ref` names one row's key, so its row takes a single task id".to_string(),
        ));
    }

    // Whether a note's path is on the row's `files` waits for `patch_links`,
    // since the same row may move `files` and may name several tasks.
    let present = |key: &str| object.get(key).filter(|value| !value.is_null());
    let links = RowLinks {
        file_notes: present("file_notes")
            .map(|raw| file_notes_from_row(line, Some(raw)))
            .transpose()?,
        closes: row_strings(line, "closes", present("closes"))?,
        refs: row_strings(line, "refs", present("refs"))?,
    };

    Ok(BatchRow {
        ids,
        fields: UpdateFields {
            status,
            agent,
            commit,
            milestone: None,
            task_ref,
            set,
        },
        channel: RowChannel {
            line,
            spec,
            links,
            reason: text("reason")?.unwrap_or_default(),
            actor: text("actor")?.unwrap_or_default(),
        },
    })
}

fn json_id(value: &serde_json::Value) -> Option<u32> {
    value.as_u64().and_then(|id| u32::try_from(id).ok())
}

/// Patches each group in order once every id across all of them is known to
/// exist. `line` prefixes a group's refusals.
///
/// An `--ndjson` batch is judged on the graph it leaves, not row by row: a
/// batch reversing an edge passes in either row order.
fn apply(store: &mut Store, patches: &[Patch<'_>]) -> Result<Vec<Outcome>> {
    if let Some(absent) = patches
        .iter()
        .flat_map(|group| group.ids.iter())
        .find(|id| !store.items.iter().any(|row| row.id == **id))
    {
        return Err(unknown_task(*absent));
    }
    let mut outcomes = Vec::new();
    let mut deferred_edges = false;
    for group in patches {
        for &id in group.ids {
            let before = row_of(store, id)?.clone();
            let moved = patch(store, id, group.fields, group.row.is_none());
            let mut changed = match (moved, group.row) {
                (Err(err), Some(row)) => return Err(err.context(format!("line {}", row.line))),
                (result, _) => result?,
            };
            let mut side_moves = Vec::new();
            if let Some(row) = group.row {
                if let Some(spec) = &row.spec {
                    side_moves.extend(patch_spec(store, id, row.line, spec, &before.r#ref)?);
                }
                side_moves.extend(patch_links(store, id, row.line, &row.links)?);
            }
            side_moves.extend(prune_dropped_notes(store, id, &before.files)?);
            changed.extend(side_moves.iter().map(|moved| moved.field));
            changed.sort_unstable();
            if store.audit {
                record_changes(store, &before, &changed, side_moves, group)?;
            }
            if group.row.is_some()
                && changed
                    .iter()
                    .any(|field| ["coupling", "needs"].contains(field))
            {
                deferred_edges = true;
            }
            let r#ref = row_of(store, id)?.r#ref.clone();
            let owned = match group.fields.commit_values().next() {
                Some(_) => stamped_owners(store, id)?,
                None => Vec::new(),
            };
            outcomes.push(Outcome {
                id,
                r#ref,
                changed,
                owned,
            });
        }
    }
    if deferred_edges {
        build_or_refuse(&nodes_of(&store.items), "the batch", Tense::Candidate)?;
    }
    Ok(outcomes)
}

fn row_of(store: &Store, id: u32) -> Result<&TaskRow> {
    store
        .find(id)
        .ok_or_else(|| anyhow::anyhow!("task {id} vanished from the store during its update"))
}

/// What the row's file notes declare an owner of, or nothing unless the row is
/// done and carries a commit. Each owner is seen from the row's other files and
/// those of the rows that need it, less the files one of these rows deletes.
fn stamped_owners(store: &Store, id: u32) -> Result<Vec<Owned>> {
    let row = row_of(store, id)?;
    if !row.is_committed() {
        return Ok(Vec::new());
    }
    let dependents = store.items.iter().filter(|other| other.needs.contains(&id));
    let rows: Vec<&TaskRow> = std::iter::once(row).chain(dependents).collect();
    let deleted: BTreeSet<String> = store
        .file_notes
        .iter()
        .filter(|note| rows.iter().any(|row| row.r#ref == note.r#ref))
        .filter(|note| FileKind::of_note(&note.note) == Some(FileKind::Delete))
        .map(|note| path_key(&note.file))
        .collect();
    Ok(store
        .file_notes
        .iter()
        .filter(|note| note.r#ref == row.r#ref)
        .filter_map(|note| {
            let concern = note.owned_concern()?.to_string();
            let owner = path_key(&note.file);
            let seen_from = rows
                .iter()
                .flat_map(|row| &row.files)
                .filter(|file| {
                    let key = path_key(file);
                    key != owner && !deleted.contains(&key)
                })
                .cloned()
                .collect();
            Some(Owned {
                concern,
                file: note.file.clone(),
                seen_from,
            })
        })
        .collect())
}

/// Replaces the row's spec fields `spec` supplies. A patch moving nothing leaves
/// a row with no spec still without one. An echoed `ref` must name the row,
/// before or after this row's own `ref` move, and is never written.
fn patch_spec(
    store: &mut Store,
    id: u32,
    line: usize,
    spec: &SpecPatch,
    prior_ref: &str,
) -> Result<Vec<Move>> {
    let r#ref = row_of(store, id)?.r#ref.clone();
    if let Some(echoed) = &spec.echoed_ref
        && echoed != &r#ref
        && echoed != prior_ref
    {
        return Err(row_err(
            line,
            "spec.ref is the row's ref and cannot change here; retitle the row instead",
        ));
    }
    let position = store.specs.iter().position(|entry| entry.r#ref == r#ref);
    let before = match position {
        Some(position) => store.specs[position].clone(),
        None => empty_spec(r#ref),
    };
    let mut after = before.clone();
    spec.clone().apply_to(&mut after);
    refuse_forged_probes(line, &before, &after)?;
    keep_probes(&before.accept, &mut after.accept);
    keep_premise_probes(&before.premises, &mut after.premises);
    if after.premises != before.premises {
        let known: BTreeSet<u32> = store.items.iter().map(|row| row.id).collect();
        reject_unknown_premise_targets(line, &after.premises, &known)?;
    }
    let moves = spec_moves(&before, &after);
    if !moves.is_empty() {
        match position {
            Some(position) => store.specs[position] = after,
            None => store.specs.push(after),
        }
    }
    Ok(moves)
}

fn empty_spec(r#ref: String) -> TaskSpec {
    TaskSpec {
        r#ref,
        outcome: String::new(),
        constraints: Vec::new(),
        accept: Vec::new(),
        premises: Vec::new(),
        means: Vec::new(),
        design: Vec::new(),
        precedent: Vec::new(),
        executor: String::new(),
        surface: String::new(),
    }
}

/// A supplied probe stands only as an echo: some stored entry must match its
/// entry in every field, the probe included. Only `plan probes --record`
/// writes a probe, so any other is refused.
fn refuse_forged_probes(line: usize, before: &TaskSpec, after: &TaskSpec) -> Result<()> {
    for (index, entry) in after.accept.iter().enumerate() {
        if entry.probe.is_some() && !before.accept.contains(entry) {
            let label = format!("spec.accept[{index}].probe");
            return Err(supplied_probe_refusal(line, &label, false));
        }
    }
    for (index, entry) in after.premises.iter().enumerate() {
        if entry.probe.is_some() && !before.premises.contains(entry) {
            let label = format!("spec.premises[{index}].probe");
            return Err(supplied_probe_refusal(line, &label, true));
        }
    }
    Ok(())
}

/// A supplied `accept` entry without a probe that matches a stored entry in
/// every other field keeps that entry's: a re-issued list moves nothing. Any
/// difference leaves it unprobed, since the record no longer describes what
/// would run.
fn keep_probes(before: &[Accept], after: &mut [Accept]) {
    for entry in after.iter_mut().filter(|entry| entry.probe.is_none()) {
        let probe = before
            .iter()
            .find(|stored| {
                let unprobed = Accept {
                    probe: None,
                    ..(*stored).clone()
                };
                unprobed == *entry
            })
            .and_then(|stored| stored.probe.clone());
        entry.probe = probe;
    }
}

/// `keep_probes` for premises: a re-issued premise matching a stored one in
/// every other field keeps its recorded verdict.
fn keep_premise_probes(before: &[Premise], after: &mut [Premise]) {
    for entry in after.iter_mut().filter(|entry| entry.probe.is_none()) {
        let probe = before
            .iter()
            .find(|stored| {
                let unprobed = Premise {
                    probe: None,
                    ..(*stored).clone()
                };
                unprobed == *entry
            })
            .and_then(|stored| stored.probe.clone());
        entry.probe = probe;
    }
}

fn spec_moves(before: &TaskSpec, after: &TaskSpec) -> Vec<Move> {
    let TaskSpec {
        r#ref: _,
        outcome,
        constraints,
        accept,
        premises,
        means,
        design,
        precedent,
        executor,
        surface,
    } = before;
    let mut moves = Vec::new();
    let mut note = |field, old: String, new: String| {
        if old != new {
            moves.push(Move { field, old, new });
        }
    };
    note("spec.outcome", outcome.clone(), after.outcome.clone());
    note(
        "spec.constraints",
        json!(constraints).to_string(),
        json!(after.constraints).to_string(),
    );
    note(
        "spec.accept",
        accept_json(accept).to_string(),
        accept_json(&after.accept).to_string(),
    );
    note(
        "spec.premises",
        premises_json(premises).to_string(),
        premises_json(&after.premises).to_string(),
    );
    note(
        "spec.means",
        means_json(means).to_string(),
        means_json(&after.means).to_string(),
    );
    note(
        "spec.design",
        json!(design).to_string(),
        json!(after.design).to_string(),
    );
    note(
        "spec.precedent",
        json!(precedent).to_string(),
        json!(after.precedent).to_string(),
    );
    note("spec.executor", executor.clone(), after.executor.clone());
    note("spec.surface", surface.clone(), after.surface.clone());
    moves
}

/// Replaces the row's file notes and backlog ids `links` supplies. A note must
/// name a path on the row's `files` as this row's `set` left them. Notes compare
/// by path, so a reordered object moves nothing; id lists compare in order, as
/// `files` and `needs` do.
fn patch_links(store: &mut Store, id: u32, line: usize, links: &RowLinks) -> Result<Vec<Move>> {
    let row = row_of(store, id)?;
    let r#ref = row.r#ref.clone();
    let mut moves = Vec::new();

    if let Some(notes) = &links.file_notes {
        reject_unclaimed_notes(line, notes, &row.files)?;
        let old = stored_notes_json(store, &r#ref);
        let new = notes_json(
            notes
                .iter()
                .map(|(file, note)| (file.as_str(), note.as_str())),
        );
        if old != new {
            store.file_notes.retain(|note| note.r#ref != r#ref);
            store
                .file_notes
                .extend(notes.iter().map(|(file, note)| FileNote {
                    r#ref: r#ref.clone(),
                    file: file.clone(),
                    note: note.clone(),
                }));
            moves.push(Move {
                field: "file_notes",
                old,
                new,
            });
        }
    }

    let (old_closes, old_refs) = store
        .links_for(&r#ref)
        .map(|link| (link.closes.clone(), link.refs.clone()))
        .unwrap_or_default();
    let closes = links.closes.clone().unwrap_or_else(|| old_closes.clone());
    let refs = links.refs.clone().unwrap_or_else(|| old_refs.clone());
    if closes != old_closes || refs != old_refs {
        store.backlog_links.retain(|link| link.r#ref != r#ref);
        if !closes.is_empty() || !refs.is_empty() {
            store.backlog_links.push(BacklogLink {
                r#ref,
                closes: closes.clone(),
                refs: refs.clone(),
            });
        }
    }
    for (field, old, new) in [("closes", old_closes, closes), ("refs", old_refs, refs)] {
        if old != new {
            moves.push(Move {
                field,
                old: json!(old).to_string(),
                new: json!(new).to_string(),
            });
        }
    }
    Ok(moves)
}

/// Drops the row's notes on paths in `before` its `files` no longer hold, so a
/// path added back later does not regain a stale annotation. A row supplying
/// `file_notes` has already replaced them with notes on paths it claims.
fn prune_dropped_notes(store: &mut Store, id: u32, before: &[String]) -> Result<Option<Move>> {
    let row = row_of(store, id)?;
    let r#ref = row.r#ref.clone();
    let dropped: Vec<String> = before
        .iter()
        .filter(|file| !row.files.contains(file))
        .cloned()
        .collect();
    let old = stored_notes_json(store, &r#ref);
    store
        .file_notes
        .retain(|note| note.r#ref != r#ref || !dropped.contains(&note.file));
    let new = stored_notes_json(store, &r#ref);
    Ok((old != new).then_some(Move {
        field: "file_notes",
        old,
        new,
    }))
}

fn stored_notes_json(store: &Store, r#ref: &str) -> String {
    notes_json(
        store
            .file_notes
            .iter()
            .filter(|note| note.r#ref == r#ref)
            .map(|note| (note.file.as_str(), note.note.as_str())),
    )
}

/// Sorted by path, so the text stored in `[[changes]]` does not depend on the
/// order the notes arrived in.
fn notes_json<'a>(notes: impl Iterator<Item = (&'a str, &'a str)>) -> String {
    let sorted: BTreeMap<&str, &str> = notes.collect();
    json!(sorted).to_string()
}

/// Writes one `Change` per moved plan field, or refuses when the group has no
/// reason to give for them. Rows keyed on `ref` take the row's key as it now
/// stands, so a rename's own rows sit with the trail it re-keyed.
fn record_changes(
    store: &mut Store,
    before: &TaskRow,
    changed: &[&'static str],
    side_moves: Vec<Move>,
    group: &Patch<'_>,
) -> Result<()> {
    let id = before.id;
    let row = row_of(store, id)?;
    let r#ref = row.r#ref.clone();
    let mut moves: Vec<Move> = changed
        .iter()
        .filter_map(|&field| {
            Some(Move {
                field,
                old: audited_value(before, field)?,
                new: audited_value(row, field)?,
            })
        })
        .collect();
    moves.extend(side_moves);
    let Some(first) = moves.first() else {
        return Ok(());
    };

    let Some(channel) = group.row else {
        return Err(tagged_err(
            ErrorKind::Validation,
            None,
            format!(
                "task {id}: this store is audited and the positional form has no reason channel \
                 for `{}` — use `tasks update --ndjson` with a `reason` on the row",
                first.field
            ),
        ));
    };
    let reason = channel.reason.trim();
    if reason.is_empty() {
        return Err(row_err(
            channel.line,
            format!(
                "task {id}: this store is audited, so changing `{}` needs a `reason`",
                first.field
            ),
        ));
    }

    let at = Some(crate::time::now_toml_datetime()?);
    let actor = match channel.actor.trim() {
        "" => DEFAULT_ACTOR,
        actor => actor,
    };
    store.changes.extend(moves.into_iter().map(|moved| Change {
        at,
        r#ref: r#ref.clone(),
        field: moved.field.to_string(),
        old: moved.old,
        new: moved.new,
        actor: actor.to_string(),
        reason: reason.to_string(),
    }));
    Ok(())
}

/// A row field as an audit row records it. `None` for a field the audit does
/// not cover, which is every field not listed here.
fn audited_value(row: &TaskRow, field: &str) -> Option<String> {
    Some(match field {
        "action" => row.action.clone(),
        "milestone" => row.milestone.clone(),
        "coupling" => json!(row.coupling).to_string(),
        "detail" => row.detail.clone(),
        "effort" => row.effort.as_str().to_string(),
        "files" => json!(row.files).to_string(),
        "needs" => json!(row.needs).to_string(),
        "ref" => row.r#ref.clone(),
        "title" => row.title.clone(),
        _ => return None,
    })
}

/// `check_graph` off leaves an edge change unvalidated, for a caller that
/// validates the whole graph once every row has moved.
fn patch(
    store: &mut Store,
    id: u32,
    fields: &UpdateFields,
    check_graph: bool,
) -> Result<Vec<&'static str>> {
    let UpdateFields {
        status,
        agent,
        commit,
        milestone,
        task_ref,
        set,
    } = fields;

    let index = store
        .items
        .iter()
        .position(|row| row.id == id)
        .ok_or_else(|| unknown_task(id))?;

    let mut assignments: Vec<(&'static str, &str)> = Vec::new();
    let mut flagged: BTreeSet<&'static str> = BTreeSet::new();
    for (field, value) in [
        ("status", status),
        ("agent", agent),
        ("commit", commit),
        ("milestone", milestone),
    ] {
        if let Some(value) = value {
            flagged.insert(field);
            assignments.push((field, value.as_str()));
        }
    }

    for pair in set {
        let (key, value) = split_pair("set", pair)?;
        let field = settable(key)?;
        if flagged.contains(field) {
            return Err(tagged_err(
                ErrorKind::Validation,
                None,
                format!("`{field}` was given both as --{field} and as --set {field}=…"),
            ));
        }
        assignments.push((field, value));
    }

    // Last assignment wins, matching the scalar path, where a repeated
    // `--set` simply overwrites what the earlier one wrote.
    let mut lists: BTreeMap<&'static str, &str> = BTreeMap::new();
    for (field, value) in &assignments {
        if LISTS.contains(field) {
            lists.insert(field, value);
        }
    }
    assignments.retain(|(field, _)| !LISTS.contains(field));

    for (field, value) in &assignments {
        if *field == "milestone" {
            reject_undeclared_milestone(store, value, &format!("task {id}"))?;
        }
    }

    let mut changed: BTreeSet<&'static str> = BTreeSet::new();

    if let Some(new_ref) = task_ref {
        if new_ref.trim().is_empty() {
            return Err(tagged_err(
                ErrorKind::Validation,
                None,
                "--ref needs a non-empty slug".to_string(),
            ));
        }
        if new_ref.starts_with(MILESTONE_REF_PREFIX) {
            return Err(tagged_err(
                ErrorKind::Validation,
                None,
                format!(
                    "ref `{new_ref}` starts `{MILESTONE_REF_PREFIX}`, which keys a milestone's \
                     audit trail"
                ),
            ));
        }
        if store
            .items
            .iter()
            .any(|row| row.id != id && row.r#ref == *new_ref)
        {
            return Err(tagged_err(
                ErrorKind::Validation,
                None,
                format!("ref `{new_ref}` already belongs to another task"),
            ));
        }
        if store.items[index].r#ref != *new_ref {
            if store.trail_refs().any(|held| held == new_ref) {
                return Err(tagged_err(
                    ErrorKind::Validation,
                    None,
                    format!(
                        "ref `{new_ref}` holds a removed task's audit trail, so it stays retired"
                    ),
                ));
            }
            let previous = store.items[index].r#ref.clone();
            // No row or audit trail holds `new_ref`, so anything keyed on it is
            // a removed row's leftover.
            store.drop_ref_entries(new_ref);
            // The file notes, backlog and finding links, spec and audit trail
            // are keyed on `ref`, so they follow the row rather than being
            // stranded under the old key.
            for note in store
                .file_notes
                .iter_mut()
                .filter(|note| note.r#ref == previous)
            {
                note.r#ref.clone_from(new_ref);
            }
            for link in store
                .backlog_links
                .iter_mut()
                .filter(|link| link.r#ref == previous)
            {
                link.r#ref.clone_from(new_ref);
            }
            for link in store
                .finding_links
                .iter_mut()
                .filter(|link| link.r#ref == previous)
            {
                link.r#ref.clone_from(new_ref);
            }
            for spec in store.specs.iter_mut().filter(|spec| spec.r#ref == previous) {
                spec.r#ref.clone_from(new_ref);
            }
            for change in store
                .changes
                .iter_mut()
                .filter(|change| change.r#ref == previous)
            {
                change.r#ref.clone_from(new_ref);
            }
            store.items[index].r#ref.clone_from(new_ref);
            changed.insert("ref");
        }
    }

    let coupling = lists
        .get("coupling")
        .map(|value| parse_ids("coupling", value))
        .transpose()?;
    let needs = lists
        .get("needs")
        .map(|value| parse_ids("needs", value))
        .transpose()?;
    let files = lists.get("files").map(|value| parse_paths(value));

    let row = &store.items[index];
    let coupling = coupling.filter(|parsed| *parsed != row.coupling);
    let needs = needs.filter(|parsed| *parsed != row.needs);
    let files = files.filter(|parsed| *parsed != row.files);
    if check_graph && (coupling.is_some() || needs.is_some()) {
        reject_broken_graph(store, index, coupling.as_deref(), needs.as_deref())?;
    }

    if let Some(parsed) = coupling {
        store.items[index].coupling = parsed;
        changed.insert("coupling");
    }
    if let Some(parsed) = needs {
        store.items[index].needs = parsed;
        changed.insert("needs");
    }
    if let Some(parsed) = files {
        store.items[index].files = parsed;
        changed.insert("files");
    }

    let previous_derived = assignments
        .iter()
        .any(|(field, _)| *field == "title")
        .then(|| slug::derive_ref(&store.items[index].title));

    let row = &mut store.items[index];
    for (field, value) in assignments {
        if assign(row, field, value)? {
            changed.insert(field);
        }
    }

    if let (Some(previous), None) = (previous_derived, task_ref) {
        let derived = slug::derive_ref(&store.items[index].title);
        if derived != previous {
            return Err(retitle_err(id, &derived));
        }
    }

    Ok(changed.into_iter().collect())
}

fn settable(key: &str) -> Result<&'static str> {
    if let Some(field) = SETTABLE.iter().copied().find(|field| *field == key) {
        return Ok(field);
    }
    let hint = match key {
        "ref" => {
            "`ref` is immutable here — pass `--ref <SLUG>` to rewrite it deliberately".to_string()
        }
        "id" => "`id` is minted by the store and cannot be reassigned".to_string(),
        key if key.starts_with("spec.") => dotted_spec_key(key),
        "spec" => "`spec` is a row key of `tasks update --ndjson`, not a `set` field — give it \
                   beside `id` as a table, as `\"spec\":{\"outcome\":…}`"
            .to_string(),
        "file_notes" | "closes" | "refs" | "reason" => format!(
            "`{key}` is a row key of `tasks update --ndjson`, not a `set` field — give it \
             beside `id`"
        ),
        key => format!(
            "unknown field `{key}` — settable fields are {}",
            SETTABLE.join(", ")
        ),
    };
    Err(tagged_err(ErrorKind::Validation, None, hint))
}

/// The refusal for a dotted `spec.<field>` key, which no channel reads: it names
/// the key and the nested table an `--ndjson` row takes in its place.
fn dotted_spec_key(key: &str) -> String {
    let field = key.strip_prefix("spec.").unwrap_or(key);
    let nested = field.split('.').rev().fold("…".to_string(), |inner, part| {
        format!("{{\"{part}\":{inner}}}")
    });
    format!(
        "`{key}` is a dotted key, and a spec field is not reached by one — give it nested in \
         a `tasks update --ndjson` row, as `\"spec\":{nested}` beside `id`"
    )
}

/// Comma-separated repo-relative paths, matching `tasks add --files`. An
/// empty value clears the list.
fn parse_paths(value: &str) -> Vec<String> {
    value
        .split(',')
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .map(str::to_string)
        .collect()
}

/// An empty value clears the edge set; anything else is the comma-separated id
/// list `tasks add --coupling` takes. `field` names the list in a refusal.
fn parse_ids(field: &str, value: &str) -> Result<Vec<u32>> {
    let value = value.trim();
    if value.is_empty() {
        return Ok(Vec::new());
    }
    value
        .split(',')
        .map(|part| {
            part.trim().parse::<u32>().map_err(|_| {
                tagged_err(
                    ErrorKind::Validation,
                    None,
                    format!("`{field}` takes comma-separated task ids, got `{part}`"),
                )
            })
        })
        .collect()
}

/// Validates the store as it would be, so an edge naming an absent task or
/// closing a cycle is refused before the row moves — the guard `tasks add`
/// runs over its own edges.
fn reject_broken_graph(
    store: &Store,
    index: usize,
    coupling: Option<&[u32]>,
    needs: Option<&[u32]>,
) -> Result<()> {
    let nodes: Vec<Node> = store
        .items
        .iter()
        .enumerate()
        .map(|(position, row)| {
            let mut node = Node::from(row);
            if position == index {
                if let Some(coupling) = coupling {
                    node.coupling = coupling.to_vec();
                }
                if let Some(needs) = needs {
                    node.needs = needs.to_vec();
                }
            }
            node
        })
        .collect();
    build_or_refuse(&nodes, "to update", Tense::Candidate).map(drop)
}

fn retitle_err(id: u32, derived: &str) -> anyhow::Error {
    let hint = if derived.is_empty() {
        format!(
            "task {id}: this title carries no slug characters, so it derives no ref — pass `--ref <SLUG>` alongside it"
        )
    } else {
        format!(
            "task {id}: this title derives ref `{derived}` — pass `--ref {derived}` alongside it, or `ref` beside `id` in an `--ndjson` row, to move the row's key deliberately"
        )
    };
    tagged_err(ErrorKind::Validation, None, hint)
}

fn assign(row: &mut TaskRow, field: &'static str, value: &str) -> Result<bool> {
    let id = row.id;
    match field {
        "status" => {
            let parsed = Status::parse(value)
                .ok_or_else(|| vocabulary_err(id, "status", value, Status::VOCABULARY))?;
            Ok(replace(&mut row.status, parsed))
        }
        "effort" => {
            let parsed = Effort::parse(value)
                .ok_or_else(|| vocabulary_err(id, "effort", value, Effort::VOCABULARY))?;
            Ok(replace(&mut row.effort, parsed))
        }
        "title" => {
            if value.trim().is_empty() {
                return Err(tagged_err(
                    ErrorKind::Validation,
                    None,
                    format!("task {id}: `title` may not be blank"),
                ));
            }
            Ok(replace_str(&mut row.title, value))
        }
        "action" => Ok(replace_str(&mut row.action, value)),
        "agent" => Ok(replace_str(&mut row.agent, value)),
        "milestone" => Ok(replace_str(&mut row.milestone, value)),
        "commit" => Ok(replace_str(&mut row.commit, value)),
        "detail" => Ok(replace_str(&mut row.detail, value)),
        other => Err(tagged_err(
            ErrorKind::Validation,
            None,
            format!("field `{other}` has no assignment rule"),
        )),
    }
}

fn vocabulary_err(id: u32, field: &str, value: &str, vocabulary: &[&str]) -> anyhow::Error {
    tagged_err(
        ErrorKind::Validation,
        None,
        format!(
            "task {id}: unknown {field} `{value}` — expected one of {}",
            vocabulary.join(", ")
        ),
    )
}

fn replace<T: PartialEq>(slot: &mut T, value: T) -> bool {
    if *slot == value {
        return false;
    }
    *slot = value;
    true
}

fn replace_str(slot: &mut String, value: &str) -> bool {
    if slot == value {
        return false;
    }
    value.clone_into(slot);
    true
}

/// Row fields a review edit reaches. `title` is absent: a retitle moving the
/// derived ref would strand every other finding keyed on the old one.
pub(crate) const REVIEW_ROW_FIELDS: [&str; 7] = [
    "action",
    "coupling",
    "detail",
    "effort",
    "files",
    "milestone",
    "needs",
];

/// `surface` is absent: the plan digest holds a key per row for each of these,
/// so adding one marks every row of an already reviewed plan as changed.
pub(crate) const REVIEW_SPEC_FIELDS: [&str; 8] = [
    "accept",
    "constraints",
    "design",
    "executor",
    "means",
    "outcome",
    "precedent",
    "premises",
];

/// The `REVIEW_SPEC_FIELDS` that hold lists, and so take an entry edit.
pub(crate) const REVIEW_SPEC_LISTS: [&str; 6] = [
    "accept",
    "constraints",
    "design",
    "means",
    "precedent",
    "premises",
];

/// One compare-and-set edit to a task row field or a `spec.<field>`.
///
/// With no `entry` the edit replaces the whole value and needs `expect`.
/// Otherwise it edits one list entry, matched by value: `new` null removes the
/// entry equal to `expect`, and an append takes `new` alone.
pub(crate) struct ReviewEdit<'a> {
    pub(crate) task_ref: &'a str,
    pub(crate) field: &'a str,
    pub(crate) entry: Option<Slot>,
    pub(crate) expect: Option<&'a JsonValue>,
    pub(crate) new: &'a JsonValue,
    pub(crate) actor: &'a str,
    pub(crate) reason: &'a str,
}

/// The list entry a review edit addresses.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Slot {
    /// Where the finding saw the entry. Matching ignores it and goes by
    /// equality with `expect`; a stale report shows the entry now here.
    At(usize),
    Append,
}

/// `Stale` carries what the store holds where `expect` was looked for.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum ReviewEditOutcome {
    Applied,
    Already,
    Stale { found: JsonValue },
}

/// Carries an outcome that writes nothing out of a store's `mutate`, which
/// persists whatever an `Ok` closure leaves, `last_updated` restamped.
#[derive(Debug)]
struct Unwritten(ReviewEditOutcome);

impl std::fmt::Display for Unwritten {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "review edit not written: {:?}", self.0)
    }
}

impl std::error::Error for Unwritten {}

/// `Ok` for `Applied` alone, so the enclosing `mutate` persists only a write.
pub(crate) fn written_only(outcome: ReviewEditOutcome) -> Result<()> {
    match outcome {
        ReviewEditOutcome::Applied => Ok(()),
        unwritten => Err(anyhow::Error::new(Unwritten(unwritten))),
    }
}

/// The outcome a `mutate` over [`written_only`] ended with.
pub(crate) fn unwritten_outcome(result: Result<()>) -> Result<ReviewEditOutcome> {
    match result {
        Ok(()) => Ok(ReviewEditOutcome::Applied),
        Err(err) => match err.downcast::<Unwritten>() {
            Ok(Unwritten(outcome)) => Ok(outcome),
            Err(err) => Err(err),
        },
    }
}

/// Applies `edit` to the flow's task store, re-reading the value and checking
/// `expect` inside the store's lock. The change runs through the `--ndjson`
/// patch path, so validation, probe keeping and the audit trail all apply.
/// Only `Applied` writes the store; a refusal is an error and writes nothing.
pub(crate) fn apply_review_edit(
    slug: &str,
    integrity: &WriteIntegrityArgs,
    edit: &ReviewEdit<'_>,
) -> Result<ReviewEditOutcome> {
    let path = store::resolve_store_path(Some(slug), None)?;
    let integrity = WriteIntegrityArgs {
        no_create: true,
        ..integrity.clone()
    };
    unwritten_outcome(store::mutate(&path, &integrity, |store| {
        written_only(review_edit(store, edit)?)
    }))
}

/// What `apply_review_edit` would return against the store as it stands,
/// running the same patch on a copy and writing nothing.
pub(crate) fn validate_review_edit(
    slug: &str,
    integrity: &WriteIntegrityArgs,
    edit: &ReviewEdit<'_>,
) -> Result<ReviewEditOutcome> {
    let path = store::resolve_store_path(Some(slug), None)?;
    let mut store = store::load(&path, &strict_read(integrity))?;
    review_edit(&mut store, edit)
}

#[derive(Clone, Copy)]
enum ReviewTarget {
    Row(&'static str),
    Spec(&'static str),
}

impl ReviewTarget {
    fn parse(field: &str) -> Option<Self> {
        let find =
            |fields: &[&'static str], name: &str| fields.iter().copied().find(|f| *f == name);
        match field.strip_prefix("spec.") {
            Some(name) => find(&REVIEW_SPEC_FIELDS, name).map(Self::Spec),
            None => find(&REVIEW_ROW_FIELDS, field).map(Self::Row),
        }
    }

    fn is_list(self) -> bool {
        match self {
            Self::Row(field) => LISTS.contains(&field),
            Self::Spec(field) => REVIEW_SPEC_LISTS.contains(&field),
        }
    }
}

fn review_edit(store: &mut Store, edit: &ReviewEdit<'_>) -> Result<ReviewEditOutcome> {
    let refuse = |message: String| {
        tagged_err(
            ErrorKind::Validation,
            None,
            format!("task `{}` `{}`: {message}", edit.task_ref, edit.field),
        )
    };
    let target = ReviewTarget::parse(edit.field).ok_or_else(|| {
        refuse(format!(
            "a review edit targets a row field ({}) or `spec.<field>` ({})",
            REVIEW_ROW_FIELDS.join(", "),
            REVIEW_SPEC_FIELDS.join(", ")
        ))
    })?;
    let entry = edit.entry.is_some();
    if entry && !target.is_list() {
        return Err(refuse(
            "the field is not a list, so it takes no entry index or append".to_string(),
        ));
    }
    let append = matches!(edit.entry, Some(Slot::Append));
    match (append, edit.expect.is_some(), edit.new.is_null()) {
        (true, true, _) => {
            return Err(refuse(
                "an append takes `new` alone, with no `expect`".to_string(),
            ));
        }
        (true, false, true) => return Err(refuse("an append needs a `new` entry".to_string())),
        (false, false, _) => return Err(refuse("the edit needs `expect`".to_string())),
        (false, true, true) if !entry => {
            return Err(refuse(
                "a null `new` removes a list entry, so it needs an entry index".to_string(),
            ));
        }
        _ => {}
    }

    let id = store
        .items
        .iter()
        .find(|row| row.r#ref == edit.task_ref)
        .map(|row| row.id)
        .ok_or_else(|| refuse("no task holds this ref".to_string()))?;
    let normalise = |value: &JsonValue| {
        stored_form(target, entry, value)
            .map_err(|err| err.context(format!("task `{}` `{}`", edit.task_ref, edit.field)))
    };
    // An `expect` the spec parser refuses, such as a check-less accept entry's
    // stored `kind = ""`, is compared as written; a supplied probe stays refused.
    let expect = edit
        .expect
        .map(|value| match normalise(value) {
            Err(_) if !carries_probe(entry, value) => Ok(value.clone()),
            normalised => normalised,
        })
        .transpose()?;
    let new = match edit.new {
        JsonValue::Null => None,
        value => Some(normalise(value)?),
    };
    let current = review_value(store, id, target)?;

    let whole = if entry {
        let hint = match edit.entry {
            Some(Slot::At(index)) => Some(index),
            _ => None,
        };
        match entry_edit(&current, expect, new, hint) {
            Ok(list) => list,
            Err(outcome) => return Ok(outcome),
        }
    } else {
        let new = new.expect("a whole-value edit with a null `new` is refused above");
        if current == new {
            return Ok(ReviewEditOutcome::Already);
        }
        if expect.as_ref() != Some(&current) {
            return Ok(ReviewEditOutcome::Stale { found: current });
        }
        new
    };

    let object = match target {
        ReviewTarget::Row(field) => json!({ "id": id, "set": { field: whole } }),
        ReviewTarget::Spec(field) => json!({ "id": id, "spec": { field: whole } }),
    };
    let JsonValue::Object(mut object) = object else {
        unreachable!("json! of an object literal is an object");
    };
    object.insert("reason".to_string(), json!(edit.reason));
    object.insert("actor".to_string(), json!(edit.actor));
    let row = batch_row(1, &object)?;
    let patch = Patch {
        ids: &row.ids,
        fields: &row.fields,
        row: Some(&row.channel),
    };
    apply(store, &[patch])?;
    Ok(ReviewEditOutcome::Applied)
}

/// The list `current` becomes, or the outcome when nothing is to be written.
/// An entry matches only by equality with `expect`, so a list holding two
/// equal entries is stale rather than guessed at, reporting the whole list;
/// a list with no match reports the entry at `hint`.
fn entry_edit(
    current: &JsonValue,
    expect: Option<JsonValue>,
    new: Option<JsonValue>,
    hint: Option<usize>,
) -> std::result::Result<JsonValue, ReviewEditOutcome> {
    let mut entries = current.as_array().cloned().unwrap_or_default();
    let stale = |entries: &[JsonValue]| ReviewEditOutcome::Stale {
        found: hint
            .and_then(|index| entries.get(index))
            .cloned()
            .unwrap_or_else(|| JsonValue::Array(entries.to_vec())),
    };
    let ambiguous = |entries: &[JsonValue]| ReviewEditOutcome::Stale {
        found: JsonValue::Array(entries.to_vec()),
    };
    let matches: Vec<usize> = match &expect {
        Some(expect) => entries
            .iter()
            .enumerate()
            .filter(|(_, entry)| *entry == expect)
            .map(|(position, _)| position)
            .collect(),
        None => Vec::new(),
    };
    match (expect, new) {
        (None, Some(new)) => {
            if entries.contains(&new) {
                return Err(ReviewEditOutcome::Already);
            }
            entries.push(new);
        }
        (Some(_), None) => match matches.as_slice() {
            [] => return Err(ReviewEditOutcome::Already),
            [position] => {
                entries.remove(*position);
            }
            _ => return Err(ambiguous(&entries)),
        },
        (Some(_), Some(new)) => match matches.as_slice() {
            [position] => entries[*position] = new,
            [] if entries.contains(&new) => return Err(ReviewEditOutcome::Already),
            [] => return Err(stale(&entries)),
            _ => return Err(ambiguous(&entries)),
        },
        (None, None) => return Err(stale(&entries)),
    }
    Ok(JsonValue::Array(entries))
}

/// `value` as `review_value` would report it once stored, so a spec value
/// leaving defaults unstated still compares equal. A spec value runs the
/// `--ndjson` spec parser, refusing what it refuses, a supplied `probe` among
/// them. `entry` reads `value` as one list entry rather than the whole list.
fn stored_form(target: ReviewTarget, entry: bool, value: &JsonValue) -> Result<JsonValue> {
    let ReviewTarget::Spec(field) = target else {
        return Ok(value.clone());
    };
    let supplied = if entry { json!([value]) } else { value.clone() };
    let mut spec = empty_spec(String::new());
    SpecPatch::parse(1, &json!({ field: supplied }), SpecMode::Authored)?.apply_to(&mut spec);
    let stored = spec_value(&spec, field);
    Ok(match (entry, stored) {
        (true, JsonValue::Array(mut entries)) if entries.len() == 1 => entries.remove(0),
        (_, stored) => stored,
    })
}

/// [`stored_form`] for `field` named as a review edit names it, a row field or
/// `spec.<field>`, so a proof matches `expect` the way `review_edit` does.
pub(crate) fn review_stored_form(field: &str, entry: bool, value: &JsonValue) -> Result<JsonValue> {
    let target = ReviewTarget::parse(field).ok_or_else(|| {
        tagged_err(
            ErrorKind::Validation,
            None,
            format!("`{field}` is not a review field"),
        )
    })?;
    stored_form(target, entry, value)
}

/// The current value of `field` (a row field or `spec.<field>`) on the row
/// holding `task_ref`, as a review edit compares it.
pub(crate) fn review_current(store: &Store, task_ref: &str, field: &str) -> Result<JsonValue> {
    let target = ReviewTarget::parse(field).ok_or_else(|| {
        tagged_err(
            ErrorKind::Validation,
            None,
            format!("`{field}` is not a review field"),
        )
    })?;
    let id = store.find_ref(task_ref).map(|row| row.id).ok_or_else(|| {
        tagged_err(
            ErrorKind::Validation,
            None,
            format!("no task with ref `{task_ref}`"),
        )
    })?;
    review_value(store, id, target)
}

fn carries_probe(entry: bool, value: &JsonValue) -> bool {
    let probed = |entry: &JsonValue| entry.get("probe").is_some();
    match value {
        JsonValue::Array(entries) if !entry => entries.iter().any(probed),
        one => probed(one),
    }
}

/// A field's whole value as JSON, with every `accept` and `premises` entry's
/// probe removed:
/// a review edit never supplies one, and the patch path keeps a stored probe
/// on an entry it leaves unchanged.
fn review_value(store: &Store, id: u32, target: ReviewTarget) -> Result<JsonValue> {
    let row = row_of(store, id)?;
    Ok(match target {
        ReviewTarget::Row(field) => match field {
            "coupling" => json!(row.coupling),
            "needs" => json!(row.needs),
            "files" => json!(row.files),
            "effort" => json!(row.effort.as_str()),
            "action" => json!(row.action),
            "milestone" => json!(row.milestone),
            "detail" => json!(row.detail),
            other => unreachable!("`{other}` is not a review row field"),
        },
        ReviewTarget::Spec(field) => {
            let spec = store
                .specs
                .iter()
                .find(|spec| spec.r#ref == row.r#ref)
                .cloned()
                .unwrap_or_else(|| empty_spec(row.r#ref.clone()));
            spec_value(&spec, field)
        }
    })
}

fn spec_value(spec: &TaskSpec, field: &str) -> JsonValue {
    match field {
        "outcome" => json!(spec.outcome),
        "executor" => json!(spec.executor),
        "constraints" => json!(spec.constraints),
        "design" => json!(spec.design),
        "precedent" => json!(spec.precedent),
        "premises" => {
            let unprobed: Vec<Premise> = spec
                .premises
                .iter()
                .map(|entry| Premise {
                    probe: None,
                    ..entry.clone()
                })
                .collect();
            premises_json(&unprobed)
        }
        "means" => means_json(&spec.means),
        "accept" => {
            let unprobed: Vec<Accept> = spec
                .accept
                .iter()
                .map(|entry| Accept {
                    probe: None,
                    ..entry.clone()
                })
                .collect();
            accept_json(&unprobed)
        }
        other => unreachable!("`{other}` is not a review spec field"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_row_key_given_as_a_set_field_is_named_as_one() {
        for key in ["file_notes", "closes", "refs", "reason"] {
            let err = format!("{:#}", settable(key).unwrap_err());
            assert!(err.contains("row key"), "{key}: {err}");
        }
        let err = format!("{:#}", settable("nonsense").unwrap_err());
        assert!(err.contains("unknown field"), "{err}");
    }

    #[test]
    fn a_set_field_given_as_a_row_key_is_pointed_inside_set() {
        let refusal = |row: &str| match rows_from_ndjson(row) {
            Ok(_) => panic!("{row} is refused"),
            Err(err) => format!("{err:#}"),
        };
        for key in ["files", "needs", "title", "milestone"] {
            let err = refusal(&format!("{{\"id\":3,\"{key}\":\"x\"}}\n"));
            assert!(
                err.contains(&format!("`{key}` is a `set` field")),
                "{key}: {err}"
            );
            assert!(
                err.contains(&format!("\"set\":{{\"{key}\":")),
                "{key}: {err}"
            );
        }
        let err = refusal("{\"id\":3,\"nonsense\":1}\n");
        assert!(err.contains("unknown key `nonsense`"), "{err}");
    }

    #[test]
    fn a_row_with_two_stray_keys_is_refused_naming_both() {
        let refusal = |row: &str| match rows_from_ndjson(row) {
            Ok(_) => panic!("{row} is refused"),
            Err(err) => format!("{err:#}"),
        };
        let err = refusal("{\"id\":3,\"stray\":1,\"extra\":2}\n");
        let words = "line 1: unknown keys `stray`, `extra` — expected one of ids, id, ";
        assert!(err.starts_with(words), "{err}");

        let err = refusal("{\"id\":3,\"stray\":1,\"title\":\"x\"}\n");
        assert!(err.starts_with("line 1: `title` is a `set` field"), "{err}");
        assert!(err.contains("; unknown keys `stray`, `title` — "), "{err}");

        let err = refusal("{\"id\":3,\"spec.outcome\":\"x\",\"title\":\"x\"}\n");
        assert!(err.contains("`spec.outcome` is a dotted key"), "{err}");
        assert!(err.contains("`title` is a `set` field"), "{err}");
        assert!(!err.contains("unknown key"), "{err}");
    }
    use crate::cli::ReadIntegrityArgs;
    use crate::tasks::add::{self, NewTask};
    use crate::test_support::with_root;
    use std::path::PathBuf;

    fn write_args() -> WriteIntegrityArgs {
        WriteIntegrityArgs {
            allow_outside: false,
            no_write_integrity: false,
            verify_integrity: false,
            strict_integrity: false,
            no_create: false,
        }
    }

    fn fields() -> UpdateFields {
        UpdateFields {
            status: None,
            agent: None,
            commit: None,
            milestone: None,
            task_ref: None,
            set: Vec::new(),
        }
    }

    fn setting(set: &[&str]) -> UpdateFields {
        UpdateFields {
            set: set.iter().map(|pair| (*pair).to_string()).collect(),
            ..fields()
        }
    }

    fn seeded(root: &Path) -> PathBuf {
        seeded_with(root, &[])
    }

    fn seeded_with(root: &Path, files: &[&str]) -> PathBuf {
        let path = root
            .join(".claude")
            .join("flows")
            .join("whimsical-hugging-puppy")
            .join("tasks.toml");
        add_row_with(&path, "Seed the store", files, &[]);
        path
    }

    fn add_row(path: &Path, title: &str) -> u32 {
        add_row_with(path, title, &[], &[])
    }

    fn add_row_with(path: &Path, title: &str, files: &[&str], needs: &[u32]) -> u32 {
        add::add(
            path,
            &write_args(),
            NewTask {
                title: title.to_string(),
                effort: "S".to_string(),
                files: files.iter().map(|file| (*file).to_string()).collect(),
                needs: needs.to_vec(),
                coupling: Vec::new(),
                milestone: String::new(),
                action: String::new(),
                detail: String::new(),
            },
        )
        .expect("the row lands")
        .id
    }

    fn reload(path: &Path) -> Store {
        store::load(
            path,
            &ReadIntegrityArgs {
                verify_integrity: true,
                strict_read: false,
            },
        )
        .expect("the store loads")
    }

    #[test]
    fn a_status_change_reports_only_status() {
        with_root(|root| {
            let path = seeded(root);
            let changed = update(
                &path,
                &write_args(),
                1,
                UpdateFields {
                    status: Some("done".to_string()),
                    ..fields()
                },
            )
            .expect("the row is patched");

            assert_eq!(changed, vec!["status"]);
            assert_eq!(reload(&path).items[0].status, Status::Done);
        });
    }

    fn report(outcomes: &[Outcome]) -> Vec<(u32, String, Vec<&'static str>)> {
        outcomes
            .iter()
            .map(|outcome| (outcome.id, outcome.r#ref.clone(), outcome.changed.clone()))
            .collect()
    }

    fn store_bytes(path: &Path) -> (Vec<u8>, Vec<u8>) {
        let sidecar = crate::integrity::sidecar_path(path);
        (
            std::fs::read(path).expect("the store reads"),
            std::fs::read(sidecar).expect("the sidecar reads"),
        )
    }

    #[test]
    fn dry_run_reports_what_a_real_run_changes_and_writes_nothing() {
        with_root(|root| {
            let path = seeded(root);
            add_row(&path, "Second row");
            let patch = || UpdateFields {
                status: Some("done".to_string()),
                agent: Some("someone".to_string()),
                set: vec!["detail=Rewritten.".to_string()],
                ..fields()
            };
            let before = store_bytes(&path);
            let previewed =
                update_many(&path, &write_args(), &[1, 2], patch(), true).expect("the preview");
            assert_eq!(store_bytes(&path), before, "a dry run must write nothing");

            let landed =
                update_many(&path, &write_args(), &[1, 2], patch(), false).expect("the write");
            assert_eq!(report(&previewed), report(&landed));
            assert!(!report(&landed)[0].2.is_empty());
            assert_eq!(reload(&path).items[0].status, Status::Done);
        });
    }

    #[test]
    fn dry_run_of_ndjson_rows_matches_the_write_and_leaves_the_bytes() {
        with_root(|root| {
            let path = seeded(root);
            let rows = || {
                rows_from_ndjson(r#"{"id": 1, "status": "in-progress", "ref": "renamed-seed"}"#)
                    .expect("the row parses")
            };
            let before = store_bytes(&path);
            let previewed = update_rows(&path, &write_args(), &rows(), true).expect("the preview");
            assert_eq!(store_bytes(&path), before, "a dry run must write nothing");

            let landed = update_rows(&path, &write_args(), &rows(), false).expect("the write");
            assert_eq!(report(&previewed), report(&landed));
            assert_eq!(report(&landed)[0].1, "renamed-seed");
        });
    }

    #[test]
    fn dry_run_refuses_what_a_real_run_refuses() {
        with_root(|root| {
            let path = seeded(root);
            let before = store_bytes(&path);
            let bad = || UpdateFields {
                status: Some("finished".to_string()),
                ..fields()
            };
            let Err(previewed) = update_many(&path, &write_args(), &[1], bad(), true) else {
                panic!("the preview refuses");
            };
            let Err(landed) = update_many(&path, &write_args(), &[1], bad(), false) else {
                panic!("the write refuses");
            };
            assert_eq!(format!("{previewed:#}"), format!("{landed:#}"));
            assert_eq!(store_bytes(&path), before);
        });
    }

    #[test]
    fn re_issuing_the_same_value_reports_nothing() {
        with_root(|root| {
            let path = seeded(root);
            let args = || UpdateFields {
                status: Some("done".to_string()),
                ..fields()
            };
            update(&path, &write_args(), 1, args()).expect("first patch");
            let changed = update(&path, &write_args(), 1, args()).expect("second patch");
            assert!(changed.is_empty(), "{changed:?}");
        });
    }

    #[test]
    fn set_ref_is_refused_and_points_at_the_flag() {
        with_root(|root| {
            let path = seeded(root);
            let message = update(
                &path,
                &write_args(),
                1,
                UpdateFields {
                    set: vec!["ref=renamed".to_string()],
                    ..fields()
                },
            )
            .expect_err("`ref` is not settable")
            .to_string();
            assert!(message.contains("--ref"), "{message}");
            assert_eq!(
                reload(&path).items[0].r#ref,
                "seed-the-store",
                "a refused update must leave the ref alone"
            );
        });
    }

    #[test]
    fn the_ref_flag_rewrites_it_and_reports_ref() {
        with_root(|root| {
            let path = seeded(root);
            let changed = update(
                &path,
                &write_args(),
                1,
                UpdateFields {
                    task_ref: Some("renamed".to_string()),
                    ..fields()
                },
            )
            .expect("--ref rewrites");
            assert_eq!(changed, vec!["ref"]);
            assert_eq!(reload(&path).items[0].r#ref, "renamed");
        });
    }

    #[test]
    fn a_flag_and_a_set_naming_one_field_is_refused() {
        with_root(|root| {
            let path = seeded(root);
            let message = update(
                &path,
                &write_args(),
                1,
                UpdateFields {
                    agent: Some("implement-deep".to_string()),
                    set: vec!["agent=implement-lite".to_string()],
                    ..fields()
                },
            )
            .expect_err("the two spellings disagree")
            .to_string();
            assert!(message.contains("agent"), "{message}");
            assert_eq!(reload(&path).items[0].agent, "");
        });
    }

    #[test]
    fn set_covers_the_prose_fields_and_sorts_the_report() {
        with_root(|root| {
            let path = seeded(root);
            let changed = update(
                &path,
                &write_args(),
                1,
                UpdateFields {
                    commit: Some("0d1bf49".to_string()),
                    set: vec![
                        "detail=Rewrite in place.".to_string(),
                        "effort=L".to_string(),
                    ],
                    ..fields()
                },
            )
            .expect("the row is patched");
            assert_eq!(changed, vec!["commit", "detail", "effort"]);

            let row = reload(&path).items.remove(0);
            assert_eq!(row.effort, Effort::L);
            assert_eq!(row.detail, "Rewrite in place.");
            assert_eq!(row.commit, "0d1bf49");
        });
    }

    #[test]
    fn an_out_of_vocabulary_status_names_the_row_and_the_vocabulary() {
        with_root(|root| {
            let path = seeded(root);
            let message = update(
                &path,
                &write_args(),
                1,
                UpdateFields {
                    status: Some("Done".to_string()),
                    ..fields()
                },
            )
            .expect_err("status is case-sensitive")
            .to_string();
            assert!(message.contains("task 1"), "{message}");
            assert!(message.contains("in-progress"), "{message}");
            assert_eq!(reload(&path).items[0].status, Status::Pending);
        });
    }

    #[test]
    fn set_coupling_rewrites_the_edge_set_and_clears_it() {
        with_root(|root| {
            let path = seeded(root);
            let second = add_row(&path, "Arm the acceptance");

            let changed = update(
                &path,
                &write_args(),
                second,
                UpdateFields {
                    set: vec!["coupling=1".to_string()],
                    ..fields()
                },
            )
            .expect("the edge lands");
            assert_eq!(changed, vec!["coupling"]);
            assert_eq!(reload(&path).items[1].coupling, vec![1]);

            let changed = update(
                &path,
                &write_args(),
                second,
                UpdateFields {
                    set: vec!["coupling=".to_string()],
                    ..fields()
                },
            )
            .expect("the edge clears");
            assert_eq!(changed, vec!["coupling"]);
            assert!(reload(&path).items[1].coupling.is_empty());
        });
    }

    #[test]
    fn a_coupling_edge_naming_an_absent_task_is_refused() {
        with_root(|root| {
            let path = seeded(root);
            let message = update(
                &path,
                &write_args(),
                1,
                UpdateFields {
                    set: vec!["coupling=99".to_string()],
                    ..fields()
                },
            )
            .expect_err("99 does not exist")
            .to_string();
            assert!(message.contains("99"), "{message}");
            assert!(reload(&path).items[0].coupling.is_empty());
        });
    }

    #[test]
    fn a_coupling_edge_that_would_close_a_cycle_is_refused() {
        with_root(|root| {
            let path = seeded(root);
            let second = add_row(&path, "Arm the acceptance");
            update(
                &path,
                &write_args(),
                second,
                UpdateFields {
                    set: vec!["coupling=1".to_string()],
                    ..fields()
                },
            )
            .expect("the first edge lands");

            let message = update(
                &path,
                &write_args(),
                1,
                UpdateFields {
                    set: vec![format!("coupling={second}")],
                    ..fields()
                },
            )
            .expect_err("the pair would cycle")
            .to_string();
            assert!(message.contains("cycle"), "{message}");
            assert!(reload(&path).items[0].coupling.is_empty());
        });
    }

    #[test]
    fn a_retitle_that_moves_the_derived_ref_is_refused() {
        with_root(|root| {
            let path = seeded(root);
            let message = update(
                &path,
                &write_args(),
                1,
                UpdateFields {
                    set: vec!["title=Reseed the store".to_string()],
                    ..fields()
                },
            )
            .expect_err("the derived ref would move")
            .to_string();
            assert!(message.contains("reseed-the-store"), "{message}");
            assert!(message.contains("--ref"), "{message}");

            let row = reload(&path).items.remove(0);
            assert_eq!(row.title, "Seed the store");
            assert_eq!(row.r#ref, "seed-the-store");
        });
    }

    #[test]
    fn a_retitle_holding_the_derived_ref_still_lands() {
        with_root(|root| {
            let path = seeded(root);
            let changed = update(
                &path,
                &write_args(),
                1,
                UpdateFields {
                    set: vec!["title=Seed the (store)".to_string()],
                    ..fields()
                },
            )
            .expect("the derivation is unchanged");
            assert_eq!(changed, vec!["title"]);
            assert_eq!(reload(&path).items[0].title, "Seed the (store)");
        });
    }

    #[test]
    fn a_retitle_carrying_the_ref_flag_rewrites_both() {
        with_root(|root| {
            let path = seeded(root);
            let changed = update(
                &path,
                &write_args(),
                1,
                UpdateFields {
                    task_ref: Some("reseed-the-store".to_string()),
                    set: vec!["title=Reseed the store".to_string()],
                    ..fields()
                },
            )
            .expect("the explicit ref wins");
            assert_eq!(changed, vec!["ref", "title"]);

            let row = reload(&path).items.remove(0);
            assert_eq!(row.title, "Reseed the store");
            assert_eq!(row.r#ref, "reseed-the-store");
        });
    }

    #[test]
    fn a_milestone_group_the_store_does_not_declare_is_refused() {
        with_root(|root| {
            let path = seeded(root);
            let message = update(
                &path,
                &write_args(),
                1,
                UpdateFields {
                    milestone: Some("Z".to_string()),
                    ..fields()
                },
            )
            .expect_err("`Z` is declared nowhere")
            .to_string();
            assert!(message.contains('Z'), "{message}");
            assert_eq!(reload(&path).items[0].milestone, "");
        });
    }

    #[test]
    fn an_absent_id_is_refused() {
        with_root(|root| {
            let path = seeded(root);
            let message = update(
                &path,
                &write_args(),
                99,
                UpdateFields {
                    status: Some("done".to_string()),
                    ..fields()
                },
            )
            .expect_err("99 does not exist")
            .to_string();
            assert!(message.contains("99"), "{message}");
        });
    }

    #[test]
    fn files_and_needs_are_set_by_hand_with_no_stamp() {
        with_root(|root| {
            let path = seeded(root);
            add_row_with(&path, "Wire the renderer", &["src/b.rs"], &[]);

            let changed = update(
                &path,
                &write_args(),
                2,
                setting(&["files=src/b.rs,src/c.rs", "needs=1"]),
            )
            .expect("the patch lands");
            assert_eq!(changed, vec!["files", "needs"]);

            let store = reload(&path);
            assert_eq!(store.items[1].files, vec!["src/b.rs", "src/c.rs"]);
            assert_eq!(store.items[1].needs, vec![1]);
        });
    }

    /// `needs` is an edge like `coupling`, so a hand patch is held to the
    /// same whole-store validation rather than the row alone.
    #[test]
    fn a_needs_patch_is_validated_against_the_graph() {
        with_root(|root| {
            let path = seeded(root);
            add_row(&path, "Wire the renderer");
            let message = update(&path, &write_args(), 2, setting(&["needs=99"]))
                .expect_err("99 is not a task")
                .to_string();
            assert!(message.contains("99"), "{message}");

            update(&path, &write_args(), 2, setting(&["needs=1"])).expect("1 exists");
            let message = update(&path, &write_args(), 1, setting(&["needs=2"]))
                .expect_err("1 → 2 → 1 is a cycle")
                .to_string();
            assert!(message.contains("cycle"), "{message}");
            assert!(reload(&path).items[0].needs.is_empty());
        });
    }

    #[test]
    fn a_ref_rename_carries_file_notes_and_backlog_links() {
        use crate::tasks::schema::{BacklogLink, FileNote};

        with_root(|root| {
            let path = seeded_with(root, &["src/a.rs"]);
            add_row(&path, "Wire the renderer");
            store::mutate(&path, &write_args(), |store| {
                for r#ref in ["seed-the-store", "wire-the-renderer"] {
                    store.file_notes.push(FileNote {
                        r#ref: r#ref.to_string(),
                        file: "src/a.rs".to_string(),
                        note: "(new)".to_string(),
                    });
                    store.backlog_links.push(BacklogLink {
                        r#ref: r#ref.to_string(),
                        closes: vec!["B3".to_string()],
                        refs: vec!["B1".to_string()],
                    });
                }
                Ok(())
            })
            .expect("the seed lands");

            update(
                &path,
                &write_args(),
                1,
                UpdateFields {
                    task_ref: Some("reseed-the-store".to_string()),
                    ..fields()
                },
            )
            .expect("the rename lands");

            let store = reload(&path);
            let note_refs: Vec<&str> = store.file_notes.iter().map(|n| n.r#ref.as_str()).collect();
            let link_refs: Vec<&str> = store
                .backlog_links
                .iter()
                .map(|l| l.r#ref.as_str())
                .collect();
            assert_eq!(note_refs, ["reseed-the-store", "wire-the-renderer"]);
            assert_eq!(link_refs, ["reseed-the-store", "wire-the-renderer"]);
        });
    }

    /// A rename onto the `ref` a removed row freed must not adopt that row's
    /// notes and links beside its own.
    #[test]
    fn a_rename_onto_a_removed_rows_ref_drops_that_rows_leftovers() {
        use crate::tasks::remove::remove;
        use crate::tasks::schema::{BacklogLink, FileNote};

        with_root(|root| {
            let path = seeded_with(root, &["src/a.rs"]);
            add_row_with(&path, "Wire the renderer", &["src/b.rs"], &[]);
            store::mutate(&path, &write_args(), |store| {
                for (r#ref, file, id) in [
                    ("seed-the-store", "src/a.rs", "B1"),
                    ("wire-the-renderer", "src/b.rs", "B2"),
                ] {
                    store.file_notes.push(FileNote {
                        r#ref: r#ref.to_string(),
                        file: file.to_string(),
                        note: "(new)".to_string(),
                    });
                    store.backlog_links.push(BacklogLink {
                        r#ref: r#ref.to_string(),
                        closes: vec![id.to_string()],
                        refs: Vec::new(),
                    });
                }
                Ok(())
            })
            .expect("the seed lands");
            remove(&path, &write_args(), 2, false, None).expect("the pending row is removed");

            update(
                &path,
                &write_args(),
                1,
                UpdateFields {
                    task_ref: Some("wire-the-renderer".to_string()),
                    ..fields()
                },
            )
            .expect("no row holds the freed ref");

            let store = reload(&path);
            assert_eq!(
                store
                    .file_notes
                    .iter()
                    .map(|n| (n.r#ref.as_str(), n.file.as_str()))
                    .collect::<Vec<_>>(),
                [("wire-the-renderer", "src/a.rs")]
            );
            assert_eq!(
                store
                    .backlog_links
                    .iter()
                    .map(|l| (l.r#ref.as_str(), l.closes.clone()))
                    .collect::<Vec<_>>(),
                [("wire-the-renderer", vec!["B1".to_string()])]
            );
        });
    }

    const SLUG: &str = "whimsical-hugging-puppy";

    fn edit<'a>(
        field: &'a str,
        expect: Option<&'a JsonValue>,
        new: &'a JsonValue,
    ) -> ReviewEdit<'a> {
        ReviewEdit {
            task_ref: "seed-the-store",
            field,
            entry: None,
            expect,
            new,
            actor: "review",
            reason: "review r1 F3",
        }
    }

    fn accept(check: &str) -> Accept {
        Accept {
            behaviour: format!("{check} holds"),
            check: check.to_string(),
            kind: "forward".to_string(),
            positive: String::new(),
            writes_build: true,
            run_by: String::new(),
            covered_by: String::new(),
            states: Vec::new(),
            effect: String::new(),
            expected_s: None,
            probe: None,
        }
    }

    /// Seeds two accept entries, the first probed, on an audited store.
    fn seeded_spec(root: &Path) -> PathBuf {
        let path = seeded(root);
        store::mutate(&path, &write_args(), |store| {
            let mut spec = empty_spec("seed-the-store".to_string());
            spec.accept = vec![
                Accept {
                    probe: Some(crate::tasks::schema::Probe {
                        at: "2026-11-09".to_string(),
                        neg_rc: Some(1),
                        pos_rc: None,
                        verdict: "healthy".to_string(),
                        tree: None,
                    }),
                    ..accept("grep -q a f")
                },
                accept("grep -q b f"),
            ];
            store.specs.push(spec);
            store.audit = true;
            Ok(())
        })
        .expect("the spec lands");
        path
    }

    fn entry_json(check: &str) -> JsonValue {
        accept_json(&[accept(check)])[0].clone()
    }

    #[test]
    fn a_review_edit_compares_then_sets_and_reports_already_and_stale() {
        with_root(|root| {
            let path = seeded(root);
            let empty = json!("");
            let new = json!("Rewrite in place.");
            let outcome =
                apply_review_edit(SLUG, &write_args(), &edit("detail", Some(&empty), &new))
                    .expect("the edit lands");
            assert_eq!(outcome, ReviewEditOutcome::Applied);
            assert_eq!(reload(&path).items[0].detail, "Rewrite in place.");

            let outcome =
                apply_review_edit(SLUG, &write_args(), &edit("detail", Some(&empty), &new))
                    .expect("a repeat is not an error");
            assert_eq!(outcome, ReviewEditOutcome::Already);

            let other = json!("Something else.");
            let outcome =
                apply_review_edit(SLUG, &write_args(), &edit("detail", Some(&empty), &other))
                    .expect("a mismatch is not an error");
            assert_eq!(outcome, ReviewEditOutcome::Stale { found: new.clone() });
            assert_eq!(reload(&path).items[0].detail, "Rewrite in place.");
        });
    }

    #[test]
    fn a_review_edit_refuses_title_and_a_missing_expect() {
        with_root(|root| {
            seeded(root);
            let new = json!("Reseed the store");
            let message = apply_review_edit(SLUG, &write_args(), &edit("title", None, &new))
                .expect_err("title is not a review field")
                .to_string();
            assert!(message.contains("spec.<field>"), "{message}");
            let message = apply_review_edit(SLUG, &write_args(), &edit("detail", None, &new))
                .expect_err("a whole-value edit needs expect")
                .to_string();
            assert!(message.contains("expect"), "{message}");
        });
    }

    /// The entry is matched by value with probes stripped, the untouched entry
    /// keeps its probe, and the audited store records the move under the
    /// edit's actor and reason.
    #[test]
    fn an_accept_entry_edit_matches_by_value_and_keeps_the_other_probe() {
        with_root(|root| {
            let path = seeded_spec(root);
            let expect = entry_json("grep -q b f");
            let new = entry_json("grep -q c f");
            let outcome = apply_review_edit(
                SLUG,
                &write_args(),
                &ReviewEdit {
                    entry: Some(Slot::At(0)),
                    ..edit("spec.accept", Some(&expect), &new)
                },
            )
            .expect("the entry is replaced");
            assert_eq!(outcome, ReviewEditOutcome::Applied);

            let store = reload(&path);
            let accept = &store.specs[0].accept;
            assert_eq!(accept[1].check, "grep -q c f");
            assert!(
                accept[0].probe.is_some(),
                "the untouched entry keeps its probe"
            );
            assert!(accept[1].probe.is_none());
            let change = store.changes.last().expect("the audited store records it");
            assert_eq!(change.field, "spec.accept");
            assert_eq!(change.actor, "review");
            assert_eq!(change.reason, "review r1 F3");
        });
    }

    #[test]
    fn an_expect_carrying_a_probe_is_refused() {
        with_root(|root| {
            seeded_spec(root);
            let mut expect = entry_json("grep -q a f");
            expect["probe"] = json!({"verdict": "healthy"});
            let new = entry_json("grep -q c f");
            let message = apply_review_edit(
                SLUG,
                &write_args(),
                &ReviewEdit {
                    entry: Some(Slot::At(0)),
                    ..edit("spec.accept", Some(&expect), &new)
                },
            )
            .expect_err("a probe is tool-written");
            let message = format!("{message:#}");
            assert!(message.contains("probe"), "{message}");
        });
    }

    /// A check-less entry is stored and shown with `kind = ""`; a verbatim copy
    /// of it matches as `expect`, and the rest of the list, another check-less
    /// entry among it, is written back unrefused.
    #[test]
    fn a_check_less_accept_entry_matches_its_verbatim_copy() {
        with_root(|root| {
            let path = seeded(root);
            let checkless = Accept {
                check: String::new(),
                kind: String::new(),
                ..accept("")
            };
            store::mutate(&path, &write_args(), |store| {
                let mut spec = empty_spec("seed-the-store".to_string());
                spec.accept = vec![
                    checkless.clone(),
                    Accept {
                        behaviour: "later".to_string(),
                        ..checkless.clone()
                    },
                ];
                store.specs.push(spec);
                Ok(())
            })
            .expect("the spec lands");
            let expect = json!({
                "behaviour": " holds",
                "check": "",
                "kind": "",
                "positive": "",
                "writes_build": true,
            });
            let new = entry_json("grep -q a f");
            let outcome = apply_review_edit(
                SLUG,
                &write_args(),
                &ReviewEdit {
                    entry: Some(Slot::At(0)),
                    ..edit("spec.accept", Some(&expect), &new)
                },
            )
            .expect("the verbatim expect matches");
            assert_eq!(outcome, ReviewEditOutcome::Applied);
            let accept = &reload(&path).specs[0].accept;
            assert_eq!(accept[0].check, "grep -q a f");
            assert_eq!(accept[0].kind, "forward");
            assert_eq!(
                accept[1].kind, "",
                "the other check-less entry keeps its form"
            );

            let bad = json!({"behaviour": "x", "check": "grep -q z f", "kind": ""});
            let message = apply_review_edit(
                SLUG,
                &write_args(),
                &ReviewEdit {
                    entry: Some(Slot::At(0)),
                    ..edit("spec.accept", Some(&new), &bad)
                },
            )
            .expect_err("`new` is still parsed");
            assert!(format!("{message:#}").contains("kind"), "{message:#}");
        });
    }

    #[test]
    fn appends_and_removals_are_already_when_the_list_holds_the_result() {
        with_root(|root| {
            let path = seeded_spec(root);
            let present = entry_json("grep -q a f");
            let append = ReviewEdit {
                entry: Some(Slot::Append),
                ..edit("spec.accept", None, &present)
            };
            assert_eq!(
                apply_review_edit(SLUG, &write_args(), &append).expect("append"),
                ReviewEditOutcome::Already
            );

            let null = JsonValue::Null;
            let absent = entry_json("grep -q z f");
            let removal = ReviewEdit {
                entry: Some(Slot::At(4)),
                ..edit("spec.accept", Some(&absent), &null)
            };
            assert_eq!(
                apply_review_edit(SLUG, &write_args(), &removal).expect("removal"),
                ReviewEditOutcome::Already
            );

            let removal = ReviewEdit {
                entry: Some(Slot::At(1)),
                ..edit("spec.accept", Some(&present), &null)
            };
            assert_eq!(
                apply_review_edit(SLUG, &write_args(), &removal).expect("removal"),
                ReviewEditOutcome::Applied
            );
            let checks: Vec<String> = reload(&path).specs[0]
                .accept
                .iter()
                .map(|entry| entry.check.clone())
                .collect();
            assert_eq!(checks, ["grep -q b f"]);
        });
    }

    #[test]
    fn two_entries_equal_to_expect_report_the_whole_list() {
        let twice = json!("a");
        let list = json!(["a", "b", "a"]);
        let whole = ReviewEditOutcome::Stale {
            found: list.clone(),
        };
        let removal = entry_edit(&list, Some(twice.clone()), None, Some(0));
        assert_eq!(removal, Err(whole.clone()));
        let replace = entry_edit(&list, Some(twice), Some(json!("c")), Some(0));
        assert_eq!(replace, Err(whole));
    }

    #[test]
    fn only_an_applied_outcome_leaves_mutate_as_a_write() {
        assert!(written_only(ReviewEditOutcome::Applied).is_ok());
        for outcome in [
            ReviewEditOutcome::Already,
            ReviewEditOutcome::Stale { found: json!(1) },
        ] {
            let carried = written_only(outcome.clone());
            assert!(carried.is_err());
            assert_eq!(unwritten_outcome(carried).expect("carried"), outcome);
        }
        assert!(unwritten_outcome(Err(anyhow::anyhow!("refused"))).is_err());
    }

    #[test]
    fn validating_a_review_edit_writes_nothing() {
        with_root(|root| {
            let path = seeded(root);
            let empty = json!("");
            let new = json!("Rewrite in place.");
            let outcome =
                validate_review_edit(SLUG, &write_args(), &edit("detail", Some(&empty), &new))
                    .expect("the edit validates");
            assert_eq!(outcome, ReviewEditOutcome::Applied);
            assert_eq!(reload(&path).items[0].detail, "");

            let bad = json!("XL");
            let message = validate_review_edit(
                SLUG,
                &write_args(),
                &edit("effort", Some(&json!("S")), &bad),
            )
            .expect_err("XL is not an effort");
            let message = format!("{message:#}");
            assert!(message.contains("effort"), "{message}");
        });
    }
}
