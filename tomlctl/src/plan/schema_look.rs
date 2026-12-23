//! What the user said of a milestone's finished surfaces, as `[[look]]` rows of
//! `plan.toml`, one for each time they looked:
//!
//! ```toml
//! [[look]]
//! milestone = "B" / at = … / answer = "land" / why = "…" / backlog = ""
//! [[look.surfaces]] id, answer, word, blockers, departures, new_patterns
//! ```
//!
//! A store holding a look is stamped `LOOK_SCHEMA_VERSION`, so a binary
//! predating the array refuses the store rather than dropping it.

use anyhow::Result;
use toml::Value as TomlValue;
use toml::value::Datetime;

use super::schema::{Table, nested, required_datetime, required_str, str_or, vocab, vocabulary};
use crate::tasks::schema::{lf, lf_arr_value, lf_array};

vocabulary!(
    /// A look as a whole: `land` when each of its surfaces lands.
    LookAnswer {
        Land => "land",
        Change => "change",
    }
);

vocabulary!(
    /// The user's answer on one surface. `keep-old` goes back to the screen it
    /// was to replace.
    SurfaceAnswer {
        Land => "land",
        Change => "change",
        KeepOld => "keep-old",
    }
);

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Look {
    pub(crate) milestone: String,
    pub(crate) at: Datetime,
    pub(crate) answer: LookAnswer,
    /// The user's own words.
    pub(crate) why: String,
    /// The item that follows up a blocker landed standing, `""` with none.
    pub(crate) backlog: String,
    pub(crate) surfaces: Vec<LookedSurface>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct LookedSurface {
    pub(crate) id: String,
    pub(crate) answer: SurfaceAnswer,
    /// The critic's word on the surface, `""` when no critic read it.
    pub(crate) word: String,
    /// What still blocked when the user looked.
    pub(crate) blockers: Vec<String>,
    /// Where the build left its direction.
    pub(crate) departures: Vec<String>,
    pub(crate) new_patterns: Vec<String>,
}

pub(super) fn look_from_toml(table: &Table, context: &str) -> Result<Look> {
    let milestone = required_str(table, "milestone", context)?;
    let context = format!("{context} for milestone {milestone}");
    Ok(Look {
        milestone,
        at: required_datetime(table, "at", &context)?,
        answer: vocab(table, "answer", &context)?,
        why: lf(&str_or(table, "why")),
        backlog: str_or(table, "backlog"),
        surfaces: nested(table, "surfaces", &context, |entry, context| {
            Ok(LookedSurface {
                id: required_str(entry, "id", context)?,
                answer: vocab(entry, "answer", context)?,
                word: lf(&str_or(entry, "word")),
                blockers: lf_array(entry, "blockers"),
                departures: lf_array(entry, "departures"),
                new_patterns: lf_array(entry, "new_patterns"),
            })
        })?,
    })
}

/// The user's newest answer on `surface` of `milestone`, with the look that
/// gave it. A look may leave a surface out, so it need not be the newest look.
pub(super) fn newest_answer<'a>(
    looks: &'a [Look],
    milestone: &str,
    surface: &str,
) -> Option<(&'a Look, &'a LookedSurface)> {
    looks
        .iter()
        .rev()
        .filter(|look| look.milestone == milestone)
        .find_map(|look| {
            let looked = look.surfaces.iter().find(|looked| looked.id == surface)?;
            Some((look, looked))
        })
}

pub(super) fn look_to_toml(look: &Look) -> TomlValue {
    let Look {
        milestone,
        at,
        answer,
        why,
        backlog,
        surfaces,
    } = look;
    let mut table = Table::new();
    put(&mut table, "milestone", milestone);
    table.insert("at".to_string(), TomlValue::Datetime(*at));
    put(&mut table, "answer", answer.as_str());
    put(&mut table, "why", why);
    put(&mut table, "backlog", backlog);
    table.insert(
        "surfaces".to_string(),
        TomlValue::Array(surfaces.iter().map(surface_to_toml).collect()),
    );
    TomlValue::Table(table)
}

fn surface_to_toml(surface: &LookedSurface) -> TomlValue {
    let LookedSurface {
        id,
        answer,
        word,
        blockers,
        departures,
        new_patterns,
    } = surface;
    let mut table = Table::new();
    put(&mut table, "id", id);
    put(&mut table, "answer", answer.as_str());
    put(&mut table, "word", word);
    for (key, texts) in [
        ("blockers", blockers),
        ("departures", departures),
        ("new_patterns", new_patterns),
    ] {
        table.insert(key.to_string(), lf_arr_value(texts));
    }
    TomlValue::Table(table)
}

fn put(table: &mut Table, key: &str, text: &str) {
    table.insert(key.to_string(), TomlValue::String(lf(text)));
}

#[cfg(test)]
mod tests {
    use super::super::schema::{LOOK_SCHEMA_VERSION, PlanStore, from_toml, to_toml};
    use super::*;

    fn store() -> PlanStore {
        PlanStore {
            schema_version: LOOK_SCHEMA_VERSION,
            looks: vec![Look {
                milestone: "B".to_string(),
                at: "2026-12-23T16:00:00Z".parse().expect("a datetime"),
                answer: LookAnswer::Change,
                why: "Keep the old list, and land the shelf.".to_string(),
                backlog: "B-1a2b3c4d".to_string(),
                surfaces: vec![
                    LookedSurface {
                        id: "library".to_string(),
                        answer: SurfaceAnswer::Land,
                        word: "the shelf carries it".to_string(),
                        blockers: vec!["the title is cut at 800 px".to_string()],
                        departures: vec!["filters moved into the heading".to_string()],
                        new_patterns: vec!["Shelf".to_string()],
                    },
                    LookedSurface {
                        id: "loans".to_string(),
                        answer: SurfaceAnswer::KeepOld,
                        word: String::new(),
                        blockers: Vec::new(),
                        departures: Vec::new(),
                        new_patterns: Vec::new(),
                    },
                ],
            }],
            ..PlanStore::default()
        }
    }

    #[test]
    fn a_look_round_trips_through_rendered_text_and_stamps_its_tier() {
        let store = store();
        let text = toml::to_string_pretty(&to_toml(&store)).expect("renders");
        let doc: TomlValue = toml::from_str(&text).expect("the rendered text parses");
        assert_eq!(
            doc["schema_version"].as_integer(),
            Some(LOOK_SCHEMA_VERSION)
        );
        assert_eq!(from_toml(&doc).expect("parses"), store);
    }

    #[test]
    fn an_answer_outside_the_vocabulary_is_refused() {
        let mut doc = to_toml(&store());
        doc["look"][0]["surfaces"][1]["answer"] = TomlValue::String("undo".to_string());
        let message = from_toml(&doc).expect_err("refused").to_string();
        assert!(message.contains("land, change, keep-old"), "{message}");
        assert!(message.contains("surfaces[1]"), "{message}");
    }
}
