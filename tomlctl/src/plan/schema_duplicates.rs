//! What became of every duplicate a check or a survey named, as `[[duplicates]]`
//! rows of `plan.toml`, one for each check or survey:
//!
//! ```toml
//! [[duplicates]]
//! milestone = "B" / source = "check" / folder = "" / note = "…" / at = …
//! [[duplicates.found]] what, copies, home, class, shipped, older, own, outcome, tasks, item, why
//! ```
//!
//! A row with no `found` is a check that found none. A store holding a row is
//! stamped at least `DUPLICATES_SCHEMA_VERSION`, and one whose duplicate
//! carries `own` at least `OWN_COPY_SCHEMA_VERSION`, so a binary predating
//! either refuses the store rather than dropping it.

use anyhow::Result;
use serde_json::{Map, Value as JsonValue};
use toml::Value as TomlValue;
use toml::value::Datetime;

use super::schema::{
    Table, bool_or_false, id_array_value, nested, required_datetime, required_str, str_or, vocab,
    vocabulary,
};
use crate::tasks::schema::{id_array, lf, lf_arr_value, lf_array};

vocabulary!(
    /// What looked for the copies: a milestone's duplicate check, or a survey
    /// of one folder.
    DuplicateSource {
        Check => "check",
        Survey => "survey",
    }
);

vocabulary!(
    /// Why a duplicate matters.
    DuplicateClass {
        // The copies already behave differently.
        Differs => "differs",
        // A rule or a query is written twice in shipped code.
        RuleTwice => "rule-twice",
        // Shipped code repeats a helper it could have called.
        PassedOver => "passed-over",
        Other => "other",
    }
);

vocabulary!(
    /// What became of a duplicate.
    DuplicateOutcome {
        Fixed => "fixed",
        Deferred => "deferred",
        Dropped => "dropped",
        Left => "left",
    }
);

/// One check or survey, keyed on `(milestone, source, folder)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DuplicateCheck {
    pub(crate) milestone: String,
    pub(crate) source: DuplicateSource,
    /// The folder a survey read, `""` for a check.
    pub(crate) folder: String,
    /// The repo-relative note the duplicates were read from.
    pub(crate) note: String,
    pub(crate) at: Datetime,
    /// In the note's order.
    pub(crate) found: Vec<Duplicate>,
}

impl DuplicateCheck {
    pub(crate) fn counts(&self) -> Counts {
        let count = |outcome| self.found.iter().filter(|d| d.outcome == outcome).count();
        Counts {
            found: self.found.len(),
            fixed: count(DuplicateOutcome::Fixed),
            deferred: count(DuplicateOutcome::Deferred),
            dropped: count(DuplicateOutcome::Dropped),
            left: count(DuplicateOutcome::Left),
        }
    }

    /// The shipped duplicates the checked change wrote a copy of, `None` when
    /// the check found no duplicate or any duplicate, shipped or not, does not
    /// say.
    pub(crate) fn own_shipped(&self) -> Option<usize> {
        if self.found.is_empty() {
            return None;
        }
        self.found.iter().try_fold(0, |count, duplicate| {
            duplicate
                .own
                .map(|own| count + usize::from(own && duplicate.shipped))
        })
    }
}

/// A check's duplicates, all of them and by outcome.
pub(crate) struct Counts {
    pub(crate) found: usize,
    pub(crate) fixed: usize,
    pub(crate) deferred: usize,
    pub(crate) dropped: usize,
    pub(crate) left: usize,
}

impl Counts {
    pub(crate) fn to_json(&self) -> Map<String, JsonValue> {
        [
            ("found", self.found),
            ("fixed", self.fixed),
            ("deferred", self.deferred),
            ("dropped", self.dropped),
            ("left", self.left),
        ]
        .into_iter()
        .map(|(key, count)| (key.to_string(), JsonValue::from(count)))
        .collect()
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Duplicate {
    pub(crate) what: String,
    /// `path:line` of each copy.
    pub(crate) copies: Vec<String>,
    /// The one place it should live, `""` when none fits.
    pub(crate) home: String,
    pub(crate) class: DuplicateClass,
    /// False when every copy is in tests, docs or prose.
    pub(crate) shipped: bool,
    /// Whether a copy was there before the change that was checked.
    pub(crate) older: bool,
    /// Whether the change that was checked wrote at least one of the copies,
    /// `None` when not recorded; omitted from the TOML then.
    pub(crate) own: Option<bool>,
    pub(crate) outcome: DuplicateOutcome,
    /// The tasks that fix it.
    pub(crate) tasks: Vec<u32>,
    /// The backlog item it was deferred to.
    pub(crate) item: String,
    /// Why it was dropped or left.
    pub(crate) why: String,
}

pub(super) fn duplicate_check_from_toml(table: &Table, context: &str) -> Result<DuplicateCheck> {
    let milestone = required_str(table, "milestone", context)?;
    let context = format!("{context} for milestone {milestone}");
    Ok(DuplicateCheck {
        milestone,
        source: vocab(table, "source", &context)?,
        folder: str_or(table, "folder"),
        note: str_or(table, "note"),
        at: required_datetime(table, "at", &context)?,
        found: nested(table, "found", &context, |entry, context| {
            let class = vocab(entry, "class", context)?;
            Ok(Duplicate {
                what: lf(&required_str(entry, "what", context)?),
                copies: lf_array(entry, "copies"),
                home: lf(&str_or(entry, "home")),
                class,
                shipped: bool_or_false(entry, "shipped", context)?,
                older: bool_or_false(entry, "older", context)?,
                own: entry
                    .contains_key("own")
                    .then(|| bool_or_false(entry, "own", context))
                    .transpose()?,
                outcome: vocab(entry, "outcome", context)?,
                tasks: id_array(entry, "tasks", context)?,
                item: str_or(entry, "item"),
                why: lf(&str_or(entry, "why")),
            })
        })?,
    })
}

pub(super) fn duplicate_check_to_toml(check: &DuplicateCheck) -> TomlValue {
    let DuplicateCheck {
        milestone,
        source,
        folder,
        note,
        at,
        found,
    } = check;
    let mut table = Table::new();
    for (key, text) in [
        ("milestone", milestone.as_str()),
        ("source", source.as_str()),
        ("folder", folder),
        ("note", note),
    ] {
        table.insert(key.to_string(), TomlValue::String(lf(text)));
    }
    table.insert("at".to_string(), TomlValue::Datetime(*at));
    table.insert(
        "found".to_string(),
        TomlValue::Array(found.iter().map(duplicate_to_toml).collect()),
    );
    TomlValue::Table(table)
}

fn duplicate_to_toml(duplicate: &Duplicate) -> TomlValue {
    let Duplicate {
        what,
        copies,
        home,
        class,
        shipped,
        older,
        own,
        outcome,
        tasks,
        item,
        why,
    } = duplicate;
    let text = |text: &str| TomlValue::String(lf(text));
    let mut table = Table::new();
    for (key, value) in [
        ("what", text(what)),
        ("copies", lf_arr_value(copies)),
        ("home", text(home)),
        ("class", text(class.as_str())),
        ("shipped", TomlValue::Boolean(*shipped)),
        ("older", TomlValue::Boolean(*older)),
        ("outcome", text(outcome.as_str())),
        ("tasks", id_array_value(tasks)),
        ("item", text(item)),
        ("why", text(why)),
    ] {
        table.insert(key.to_string(), value);
        if let ("older", Some(own)) = (key, own) {
            table.insert("own".to_string(), TomlValue::Boolean(*own));
        }
    }
    TomlValue::Table(table)
}

#[cfg(test)]
mod tests {
    use super::super::schema::{DUPLICATES_SCHEMA_VERSION, PlanStore, from_toml, to_toml};
    use super::*;

    fn check(source: DuplicateSource, folder: &str, found: Vec<Duplicate>) -> DuplicateCheck {
        DuplicateCheck {
            milestone: "B".to_string(),
            source,
            folder: folder.to_string(),
            note: "docs/flows/f/notes/run/duplicates-B.md".to_string(),
            at: "2026-12-27T16:00:00Z".parse().expect("a datetime"),
            found,
        }
    }

    fn store() -> PlanStore {
        let duplicate = Duplicate {
            what: "parsing an ISO date".to_string(),
            copies: vec!["src/a.rs:40".to_string(), "src/b.rs:112".to_string()],
            home: "src/dates.rs".to_string(),
            class: DuplicateClass::RuleTwice,
            shipped: true,
            older: true,
            own: None,
            outcome: DuplicateOutcome::Fixed,
            tasks: vec![12, 13],
            item: "B-1a2b3c4d".to_string(),
            why: "goes with milestone B".to_string(),
        };
        PlanStore {
            schema_version: DUPLICATES_SCHEMA_VERSION,
            duplicates: vec![
                check(DuplicateSource::Check, "", Vec::new()),
                check(DuplicateSource::Survey, "src/forms", vec![duplicate]),
            ],
            ..PlanStore::default()
        }
    }

    #[test]
    fn duplicates_round_trip_through_rendered_text_and_stamp_their_tier() {
        let store = store();
        let text = toml::to_string_pretty(&to_toml(&store)).expect("renders");
        let doc: TomlValue = toml::from_str(&text).expect("the rendered text parses");
        assert_eq!(
            doc["schema_version"].as_integer(),
            Some(DUPLICATES_SCHEMA_VERSION)
        );
        assert_eq!(from_toml(&doc).expect("parses"), store);
    }

    #[test]
    fn a_class_outside_the_vocabulary_is_refused() {
        let mut doc = to_toml(&store());
        doc["duplicates"][1]["found"][0]["class"] = TomlValue::String("minor".to_string());
        let message = from_toml(&doc).expect_err("refused").to_string();
        assert!(
            message.contains("differs, rule-twice, passed-over, other"),
            "{message}"
        );
        assert!(message.contains("found[0]"), "{message}");
    }
}
