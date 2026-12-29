//! `plan surface set`, `list` and `remove`: the surfaces of a milestone, each
//! written whole.
//!
//! `set` reads the row `list` prints. Every rule a stored surface keeps is
//! checked here, since the store's reader checks types alone; what a sound plan
//! still owes a surface, such as a row that builds it, is `plan check`'s.

use std::collections::BTreeMap;

use anyhow::Result;
use serde_json::{Value as JsonValue, json};

use super::milestone::{
    UI_NAME_RULE, change, check_repo_path, milestone_index, refuse_dropped, trimmed,
    ui_name_well_formed,
};
use super::store;
use super::surface_round::{NUMBERED, share_a_note};
use crate::cli::{PlanSurfaceListArgs, PlanSurfaceRemoveArgs, PlanSurfaceSetArgs};
use crate::convert::json_to_toml;
use crate::errors::refusal as refuse;
use crate::io::read_ndjson_source;
use crate::items::{parse_ndjson_batch, row_context, row_err, row_string};
use crate::output::{Rows, print_json_compact, print_report, print_rows_compact};
use crate::tasks::schema::{DEFAULT_ACTOR, MilestoneSpec, Store, unknown_surface};
use crate::tasks::surfaces::{MUST_HAVE_BY, PART_HOW, Surface, surfaces_json, unknown_key};
use crate::tasks::{load_store, mutate_store, resolve_store_path};

const MILESTONE_KEY: &str = "milestone";

struct Row {
    line: usize,
    milestone: String,
    surface: Surface,
}

pub(super) fn set(args: PlanSurfaceSetArgs) -> Result<()> {
    let rows = parse_rows(&read_ndjson_source(&args.ndjson)?)?;
    let reason = trimmed(args.reason.as_deref());
    store::require_plan_store(&store::resolve(&args.target.slug)?)?;
    let path = resolve_store_path(Some(&args.target.slug), None)?;
    let written = mutate_store(&path, &args.integrity, |store: &mut Store| {
        require_reason(store, reason)?;
        let mut before: BTreeMap<usize, Vec<Surface>> = BTreeMap::new();
        let mut written = Vec::with_capacity(rows.len());
        for row in &rows {
            let in_row = |err| row_context(row.line, err);
            let index = milestone_index(store, &row.milestone).map_err(in_row)?;
            let spec = &mut store.milestones[index];
            refuse_dropped(spec).map_err(in_row)?;
            refuse_beside_ui_states(spec).map_err(in_row)?;
            before.entry(index).or_insert_with(|| spec.surfaces.clone());
            let slot = spec
                .surfaces
                .iter()
                .position(|stored| stored.id == row.surface.id);
            match slot {
                Some(slot) => spec.surfaces[slot] = row.surface.clone(),
                None => spec.surfaces.push(row.surface.clone()),
            }
            written.push(json!({
                MILESTONE_KEY: row.milestone,
                "id": row.surface.id,
                "created": slot.is_none(),
            }));
        }
        for row in &rows {
            refuse_shared_note(store, row).map_err(|err| row_context(row.line, err))?;
        }
        for (index, old) in before {
            check_states(&store.milestones[index])?;
            record(store, index, &old, reason)?;
        }
        Ok(written)
    })?;
    print_rows_compact(
        &json!({ "ok": true, "surfaces": written }),
        Rows::Field("surfaces"),
    )
}

pub(super) fn list(args: PlanSurfaceListArgs) -> Result<()> {
    store::require_plan_store(&store::resolve(&args.target.slug)?)?;
    let path = resolve_store_path(Some(&args.target.slug), None)?;
    let store = load_store(&path, &args.integrity)?;
    let milestones = match args.milestone.as_deref().map(str::trim) {
        Some(id) => std::slice::from_ref(&store.milestones[milestone_index(&store, id)?]),
        None => &store.milestones[..],
    };
    let rows = milestones
        .iter()
        .flat_map(|spec| spec.surfaces.iter().map(|surface| list_row(spec, surface)))
        .collect();
    print_report(JsonValue::Array(rows), Rows::Top)
}

fn list_row(spec: &MilestoneSpec, surface: &Surface) -> JsonValue {
    let mut row = json!({ MILESTONE_KEY: spec.id });
    if let (Some(row), JsonValue::Object(keys)) = (row.as_object_mut(), surface.to_json()) {
        row.extend(keys);
    }
    row
}

pub(super) fn remove(args: PlanSurfaceRemoveArgs) -> Result<()> {
    let ids = args.ids.into_ids();
    let id = args.milestone.trim();
    let reason = trimmed(args.reason.as_deref());
    store::require_plan_store(&store::resolve(&args.target.slug)?)?;
    let path = resolve_store_path(Some(&args.target.slug), None)?;
    mutate_store(&path, &args.integrity, |store: &mut Store| {
        require_reason(store, reason)?;
        let index = milestone_index(store, id)?;
        let spec = &mut store.milestones[index];
        refuse_dropped(spec)?;
        if let Some(unknown) = ids.iter().find(|given| spec.surface(given).is_none()) {
            return Err(unknown_surface(id, unknown));
        }
        let old = spec.surfaces.clone();
        spec.surfaces.retain(|surface| !ids.contains(&surface.id));
        record(store, index, &old, reason)
    })?;
    print_json_compact(&json!({ "ok": true, MILESTONE_KEY: id, "removed": ids }))
}

fn require_reason(store: &Store, reason: &str) -> Result<()> {
    if store.audit && reason.is_empty() {
        return Err(refuse(
            "this store is audited: pass --reason <text> to change a surface".to_string(),
        ));
    }
    Ok(())
}

fn refuse_beside_ui_states(spec: &MilestoneSpec) -> Result<()> {
    if spec.ui_states.is_empty() && spec.ui_controls.is_empty() && spec.ui_describe.is_empty() {
        return Ok(());
    }
    Err(refuse(format!(
        "milestone `{}` holds capture states, so it takes no surface: empty them first with \
         `plan milestone update --clear-ui`",
        spec.id
    )))
}

/// The names of a critic's notes join the milestone and the surface with `-`, so
/// `A` with `x-list` and `A-x` with `list` would write over each other's.
fn refuse_shared_note(store: &Store, row: &Row) -> Result<()> {
    let written = (row.milestone.as_str(), row.surface.id.as_str());
    let clash = store
        .milestones
        .iter()
        .flat_map(|spec| {
            spec.surfaces
                .iter()
                .map(|surface| (spec.id.as_str(), surface.id.as_str()))
        })
        .find(|held| *held != written && share_a_note(written, *held));
    let Some((milestone, surface)) = clash else {
        return Ok(());
    };
    Err(refuse(format!(
        "surface `{}` of milestone `{}` would share the names of its critic's notes with surface \
         `{surface}` of milestone `{milestone}`: give it another id",
        written.1, written.0
    )))
}

/// Appends the milestone's one `[[changes]]` row on an audited store, unless
/// its surfaces are as they were.
fn record(store: &mut Store, index: usize, old: &[Surface], reason: &str) -> Result<()> {
    let spec = &store.milestones[index];
    if !store.audit || spec.surfaces == old {
        return Ok(());
    }
    let row = change(
        &spec.id,
        "surfaces",
        surfaces_json(old).to_string(),
        surfaces_json(&spec.surfaces).to_string(),
        DEFAULT_ACTOR,
        reason,
    )?;
    store.changes.push(row);
    Ok(())
}

/// Refuses a state listed twice in one theme, and a state name two surfaces
/// share: captures are named by the state alone, so neither could be told
/// apart.
fn check_states(spec: &MilestoneSpec) -> Result<()> {
    let mut seen: BTreeMap<&str, (&str, Vec<&str>)> = BTreeMap::new();
    for surface in &spec.surfaces {
        for state in &surface.states {
            let (owner, themes) = seen
                .entry(state.name.as_str())
                .or_insert_with(|| (surface.id.as_str(), Vec::new()));
            if *owner != surface.id {
                return Err(refuse(format!(
                    "state `{}` is on both surface `{owner}` and surface `{}` of milestone `{}`: \
                     a state name belongs to one surface",
                    state.name, surface.id, spec.id
                )));
            }
            if themes.contains(&state.theme.as_str()) {
                return Err(refuse(format!(
                    "surface `{}` lists state `{}` twice {}",
                    surface.id,
                    state.name,
                    in_theme(&state.theme)
                )));
            }
            themes.push(state.theme.as_str());
        }
    }
    Ok(())
}

/// A state's theme, as a message says it.
pub(super) fn in_theme(theme: &str) -> String {
    match theme {
        "" => "with no theme".to_string(),
        theme => format!("in theme `{theme}`"),
    }
}

fn parse_rows(ndjson: &str) -> Result<Vec<Row>> {
    let mut rows: Vec<Row> = Vec::new();
    for (line, mut keys) in parse_ndjson_batch(ndjson)? {
        keys.retain(|_, value| !value.is_null());
        let milestone = row_string(line, MILESTONE_KEY, keys.get(MILESTONE_KEY))?
            .map(|id| id.trim().to_string())
            .filter(|id| !id.is_empty())
            .ok_or_else(|| row_err(line, "a surface needs its `milestone`"))?;
        keys.remove(MILESTONE_KEY);
        if let Some(problem) = unknown_key(&keys) {
            return Err(row_err(line, problem));
        }
        let surface = json_to_toml(&JsonValue::Object(keys))
            .and_then(|table| Surface::from_toml(&table, "surface"))
            .map_err(|err| row_err(line, format!("{err:#}")))?;
        check_shape(&surface).map_err(|err| row_context(line, err))?;
        if rows
            .iter()
            .any(|row| row.milestone == milestone && row.surface.id == surface.id)
        {
            return Err(row_err(
                line,
                format!(
                    "surface `{}` of milestone `{milestone}` is given twice",
                    surface.id
                ),
            ));
        }
        rows.push(Row {
            line,
            milestone,
            surface,
        });
    }
    Ok(rows)
}

/// The rules one surface keeps on its own.
fn check_shape(surface: &Surface) -> Result<()> {
    let id = surface.id.as_str();
    if !ui_name_well_formed(id) {
        return Err(refuse(format!(
            "`{id}` is not a surface id: {UI_NAME_RULE}"
        )));
    }
    // A critic's note is named by the surface, then the round, so round 1 of
    // `x-change` and round `change-1` of `x` would be one file.
    let ending = id
        .rsplit_once('-')
        .and_then(|(_, last)| NUMBERED.into_iter().find(|word| *word == last));
    if let Some(word) = ending {
        return Err(refuse(format!(
            "`{id}` is not a surface id: one ending in `-{word}` would share the names of its \
             critic's notes with the `{word}-<n>` rounds of another surface"
        )));
    }
    let needs = |what: &str, value: &str| match value.trim().is_empty() {
        true => Err(refuse(format!("surface `{id}` needs {what}"))),
        false => Ok(()),
    };
    let one_of = |what: &str, value: &str, words: &[&str]| match words.contains(&value) {
        true => Ok(()),
        false => Err(refuse(format!(
            "surface `{id}`: {what} is `{value}` — expected one of {}",
            words.join(", ")
        ))),
    };
    needs("a `job`", &surface.job)?;
    for path in &surface.paths {
        check_repo_path("paths", path)?;
    }
    for (key, path) in [("direction", &surface.direction), ("patch", &surface.patch)] {
        if !path.is_empty() {
            check_repo_path(key, path)?;
        }
    }
    for passage in &surface.passages {
        needs("every passage to have a name", passage)?;
    }
    for state in &surface.states {
        let name = state.name.as_str();
        if !ui_name_well_formed(name) {
            return Err(refuse(format!(
                "surface `{id}`: `{name}` is not a state name: {UI_NAME_RULE}"
            )));
        }
        needs(&format!("what state `{name}` `shows`"), &state.shows)?;
        if !state.size.is_empty() && !size_well_formed(&state.size) {
            return Err(refuse(format!(
                "surface `{id}`: the size of state `{name}` is `{}` — expected \
                 `<width>x<height>`, such as `1280x800`",
                state.size
            )));
        }
        if !theme_well_formed(&state.theme) {
            return Err(refuse(format!(
                "surface `{id}`: the theme of state `{name}` is `{}` — expected letters, digits, \
                 `-` and `_`",
                state.theme
            )));
        }
    }
    for must_have in &surface.must_haves {
        needs("a `text` on every must-have", &must_have.text)?;
        one_of("`by` of a must-have", &must_have.by, &MUST_HAVE_BY)?;
    }
    for part in &surface.parts {
        needs("a `use` on every part", &part.r#use)?;
        needs("a `part` for every use", &part.part)?;
        one_of("`how` of a part", &part.how, &PART_HOW)?;
    }
    Ok(())
}

fn size_well_formed(size: &str) -> bool {
    let side = |text: &str| {
        text.chars().all(|c| c.is_ascii_digit()) && text.parse::<u32>().is_ok_and(|n| n > 0)
    };
    size.split_once('x')
        .is_some_and(|(width, height)| side(width) && side(height))
}

/// A theme becomes part of a capture's file name, after a `+`.
fn theme_well_formed(theme: &str) -> bool {
    theme
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}
