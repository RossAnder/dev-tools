//! The `plan run look` leaf: appends one `[[look]]` with the user's answer on
//! each finished surface of a milestone.
//!
//! What the builders wrote stays theirs: a surface given without `departures`
//! or `new_patterns` takes them from the recorded attempts of the rows that
//! build it. `blockers` is always asked for, since a surface landed with one
//! standing owes a backlog item.

use anyhow::{Context, Result};
use serde_json::{Map, Value as JsonValue, json};

use super::emit::load_milestone_store;
use super::schema::{Attempt, PlanStore, Vocabulary};
use super::schema_look::{Look, LookAnswer, LookedSurface, SurfaceAnswer, newest_answer};
use super::store;
use crate::cli::PlanRunLookArgs;
use crate::convert::distinct;
use crate::errors::refusal as refuse;
use crate::io::read_json_value_from_arg;
use crate::items::unknown_keys;
use crate::output::{Rows, print_rows_compact};
use crate::tasks::schema::{MilestoneSpec, Store};

type Row = Map<String, JsonValue>;

const PAYLOAD_KEYS: [&str; 4] = ["answer", "why", "backlog", "surfaces"];
const SURFACE_KEYS: [&str; 6] = [
    "id",
    "answer",
    "word",
    "blockers",
    "departures",
    "new_patterns",
];

struct Payload {
    answer: LookAnswer,
    why: String,
    backlog: String,
    surfaces: Vec<Given>,
}

/// `None` where the payload leaves a list to the builders' notes.
struct Given {
    id: String,
    answer: SurfaceAnswer,
    word: String,
    blockers: Vec<String>,
    departures: Option<Vec<String>>,
    new_patterns: Option<Vec<String>>,
}

pub(super) fn run(args: PlanRunLookArgs) -> Result<()> {
    let PlanRunLookArgs {
        target,
        milestone,
        json,
        integrity,
    } = args;
    let slug = target.slug.as_str();
    let payload = parse_payload(&read_json_value_from_arg(&json).context("parsing --json")?)?;
    let tasks = load_milestone_store(slug, &milestone, integrity.verify_integrity)?;
    let spec = tasks
        .milestone(&milestone)
        .with_context(|| format!("milestone {milestone} left the store"))?;
    check_surfaces(spec, &payload.surfaces)?;
    let at = crate::time::now_toml_datetime()?;

    let surfaces = store::mutate(&store::resolve(slug)?, &integrity, |plan| {
        check_none_unanswered(plan, spec, &payload.surfaces)?;
        let surfaces: Vec<LookedSurface> = payload
            .surfaces
            .into_iter()
            .map(|given| looked(plan, &tasks, &milestone, given))
            .collect();
        plan.looks.push(Look {
            milestone: milestone.clone(),
            at,
            answer: payload.answer,
            why: payload.why,
            backlog: payload.backlog,
            surfaces: surfaces.clone(),
        });
        Ok(surfaces)
    })?;

    let rows: Vec<JsonValue> = surfaces
        .iter()
        .map(|surface| {
            json!({
                "id": surface.id,
                "answer": surface.answer.as_str(),
                "blockers": surface.blockers,
                "departures": surface.departures,
                "new_patterns": surface.new_patterns,
            })
        })
        .collect();
    print_rows_compact(
        &json!({
            "ok": true,
            "milestone": milestone,
            "answer": payload.answer.as_str(),
            "surfaces": rows,
        }),
        Rows::Field("surfaces"),
    )
}

fn check_surfaces(spec: &MilestoneSpec, given: &[Given]) -> Result<()> {
    let milestone = &spec.id;
    if !spec.ui_states.is_empty() {
        return Err(refuse(format!(
            "milestone {milestone} holds ui_states, not surfaces: record its visual pass with \
             `plan run visual`"
        )));
    }
    for one in given {
        let Some(surface) = spec.surfaces.iter().find(|surface| surface.id == one.id) else {
            let held: Vec<&str> = spec.surfaces.iter().map(|s| s.id.as_str()).collect();
            return Err(refuse(format!(
                "milestone {milestone} holds no surface `{}`: it holds {}",
                one.id,
                if held.is_empty() {
                    "none".to_string()
                } else {
                    held.join(", ")
                }
            )));
        };
        if one.answer == SurfaceAnswer::KeepOld && !surface.replaces {
            return Err(refuse(format!(
                "surface `{}` replaces nothing, so there is no old screen to keep: answer `land` \
                 or `change`",
                one.id
            )));
        }
    }
    Ok(())
}

/// A surface the look leaves out must have landed or gone back in an earlier
/// one, or the milestone could be committed with a surface nobody answered for.
fn check_none_unanswered(plan: &PlanStore, spec: &MilestoneSpec, given: &[Given]) -> Result<()> {
    let settled = |id: &str| {
        newest_answer(&plan.looks, &spec.id, id)
            .is_some_and(|(_, surface)| surface.answer != SurfaceAnswer::Change)
    };
    let open: Vec<&str> = spec
        .surfaces
        .iter()
        .map(|surface| surface.id.as_str())
        .filter(|id| !given.iter().any(|one| one.id == *id) && !settled(id))
        .collect();
    if open.is_empty() {
        return Ok(());
    }
    Err(refuse(format!(
        "the look gives no answer for {}: name every surface of milestone {} that has not landed \
         or gone back already",
        open.join(", "),
        spec.id
    )))
}

fn looked(plan: &PlanStore, tasks: &Store, milestone: &str, given: Given) -> LookedSurface {
    let Given {
        id,
        answer,
        word,
        blockers,
        departures,
        new_patterns,
    } = given;
    let attempts = attempts_building(plan, tasks, milestone, &id);
    LookedSurface {
        departures: departures.unwrap_or_else(|| {
            told(
                attempts
                    .iter()
                    .flat_map(|a| a.deviations.iter().map(|d| d.what.as_str())),
            )
        }),
        new_patterns: new_patterns.unwrap_or_else(|| {
            told(
                attempts
                    .iter()
                    .flat_map(|a| a.new_patterns.iter().map(String::as_str)),
            )
        }),
        id,
        answer,
        word,
        blockers,
    }
}

/// The last attempt of each row of the milestone whose spec names the surface,
/// those minted for a change the user asked for included.
pub(super) fn attempts_building<'a>(
    plan: &'a PlanStore,
    tasks: &Store,
    milestone: &str,
    surface: &str,
) -> Vec<&'a Attempt> {
    tasks
        .items
        .iter()
        .filter(|row| row.milestone == milestone && tasks.surface_of(row) == Some(surface))
        .filter_map(|row| {
            plan.attempts
                .iter()
                .rfind(|attempt| attempt.task == row.id && attempt.milestone == milestone)
        })
        .collect()
}

/// `texts` trimmed, less the blank ones and the repeats.
fn told<'a>(texts: impl Iterator<Item = &'a str>) -> Vec<String> {
    distinct(
        texts
            .map(str::trim)
            .filter(|text| !text.is_empty())
            .map(str::to_string),
    )
}

fn parse_payload(value: &JsonValue) -> Result<Payload> {
    let at = "the payload";
    let object = object_of(value, at, &PAYLOAD_KEYS)?;
    let answer: LookAnswer = word_of(object, "answer", at)?;
    let why = text(object, "why", at)?;
    let backlog = text_or_empty(object, "backlog", at)?;

    let entries = object
        .get("surfaces")
        .and_then(JsonValue::as_array)
        .filter(|entries| !entries.is_empty())
        .ok_or_else(|| refuse("`surfaces` must name at least one surface".to_string()))?;
    let mut surfaces: Vec<Given> = Vec::with_capacity(entries.len());
    for (index, entry) in entries.iter().enumerate() {
        let given = parse_surface(entry, &format!("surfaces[{index}]"))?;
        if surfaces.iter().any(|known| known.id == given.id) {
            return Err(refuse(format!(
                "surfaces[{index}]: `{}` is named twice; answer for each surface once",
                given.id
            )));
        }
        if given.answer == SurfaceAnswer::Land && !given.blockers.is_empty() && backlog.is_empty() {
            return Err(refuse(format!(
                "surface `{}` lands with a blocker standing ({}): `backlog` must name the item \
                 that follows it up",
                given.id,
                given.blockers.join("; ")
            )));
        }
        surfaces.push(given);
    }

    let whole = if surfaces.iter().all(|s| s.answer == SurfaceAnswer::Land) {
        LookAnswer::Land
    } else {
        LookAnswer::Change
    };
    if answer != whole {
        return Err(refuse(format!(
            "{at}: `answer` is `{}` but its surfaces make it `{}`: a look is `land` when every \
             surface it names lands, otherwise `change`",
            answer.as_str(),
            whole.as_str()
        )));
    }
    Ok(Payload {
        answer,
        why,
        backlog,
        surfaces,
    })
}

fn parse_surface(entry: &JsonValue, at: &str) -> Result<Given> {
    let object = object_of(entry, at, &SURFACE_KEYS)?;
    let id = text(object, "id", at)?;
    Ok(Given {
        answer: word_of(object, "answer", at)?,
        word: text_or_empty(object, "word", at)?,
        blockers: texts(object, "blockers", at)?.ok_or_else(|| {
            refuse(format!(
                "{at}: `blockers` is missing: list what still blocks `{id}`, or `[]` for nothing"
            ))
        })?,
        departures: texts(object, "departures", at)?,
        new_patterns: texts(object, "new_patterns", at)?,
        id,
    })
}

fn object_of<'a>(value: &'a JsonValue, at: &str, known: &[&str]) -> Result<&'a Row> {
    let object = value.as_object().ok_or_else(|| {
        refuse(format!(
            "{at} must be a JSON object with {}",
            known.join(", ")
        ))
    })?;
    check_keys(object, known, at)?;
    Ok(object)
}

/// Refuses a payload's `object` holding any key that is not in `known`.
pub(super) fn check_keys(object: &Row, known: &[&str], at: &str) -> Result<()> {
    unknown_keys(object, known).map_or(Ok(()), |unknown| Err(refuse(format!("{at}: {unknown}"))))
}

/// The objects under a payload's `key`; an absent key reads as none.
pub(super) fn entries<'a>(object: &'a Row, key: &str) -> Result<Vec<&'a Row>> {
    let Some(value) = object.get(key) else {
        return Ok(Vec::new());
    };
    let array = value
        .as_array()
        .ok_or_else(|| refuse(format!("`{key}` must be an array of objects")))?;
    array
        .iter()
        .enumerate()
        .map(|(index, entry)| {
            entry
                .as_object()
                .ok_or_else(|| refuse(format!("{key}[{index}] must be an object")))
        })
        .collect()
}

fn word_of<T: Vocabulary>(object: &Row, key: &str, at: &str) -> Result<T> {
    let raw = text_or_empty(object, key, at)?;
    T::parse(&raw).ok_or_else(|| {
        refuse(format!(
            "{at}: `{key}` is `{raw}` — expected one of {}",
            T::VOCABULARY.join(", ")
        ))
    })
}

/// Trimmed; an absent or blank value is refused.
pub(super) fn text(object: &Row, key: &str, at: &str) -> Result<String> {
    match object.get(key).and_then(JsonValue::as_str).map(str::trim) {
        Some(value) if !value.is_empty() => Ok(value.to_string()),
        _ => Err(refuse(format!("{at}: `{key}` must be a non-empty string"))),
    }
}

/// Trimmed; an absent or null key reads as `""`.
pub(super) fn text_or_empty(object: &Row, key: &str, at: &str) -> Result<String> {
    match object.get(key) {
        None | Some(JsonValue::Null) => Ok(String::new()),
        Some(value) => value
            .as_str()
            .map(|text| text.trim().to_string())
            .ok_or_else(|| refuse(format!("{at}: `{key}` must be a string"))),
    }
}

pub(super) fn index_of(object: &Row, key: &str, at: &str) -> Result<u32> {
    object
        .get(key)
        .and_then(JsonValue::as_u64)
        .and_then(|n| u32::try_from(n).ok())
        .ok_or_else(|| refuse(format!("{at}: `{key}` must be a non-negative integer")))
}

fn texts(object: &Row, key: &str, at: &str) -> Result<Option<Vec<String>>> {
    let Some(value) = object.get(key) else {
        return Ok(None);
    };
    value
        .as_array()
        .and_then(|items| {
            items
                .iter()
                .map(|item| {
                    let text = item.as_str()?.trim();
                    (!text.is_empty()).then(|| text.to_string())
                })
                .collect::<Option<Vec<_>>>()
        })
        .map(Some)
        .ok_or_else(|| {
            refuse(format!(
                "{at}: `{key}` must be an array of non-empty strings"
            ))
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_refusal_names_every_unknown_key_of_a_payload_object() {
        let refusal = |payload: JsonValue| parse_payload(&payload).err().unwrap().to_string();
        assert_eq!(
            refusal(json!({ "stray": 1, "answer": "land", "extra": 2 })),
            "the payload: unknown keys `stray`, `extra` — expected one of answer, why, backlog, \
             surfaces"
        );
        assert_eq!(
            refusal(json!({ "stray": 1 })),
            "the payload: unknown key `stray` — expected one of answer, why, backlog, surfaces"
        );
    }

    #[test]
    fn a_null_optional_field_reads_as_left_out() {
        let payload = json!({ "none": null, "count": 1 });
        let object = payload.as_object().unwrap();
        assert_eq!(text_or_empty(object, "none", "the payload").unwrap(), "");
        assert_eq!(
            text_or_empty(object, "count", "the payload")
                .unwrap_err()
                .to_string(),
            "the payload: `count` must be a string"
        );
        assert!(text(object, "none", "the payload").is_err());
    }
}
