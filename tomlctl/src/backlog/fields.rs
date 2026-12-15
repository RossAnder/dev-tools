//! The field table of a new-format backlog row: one [`Field`] per stored key,
//! so a verb that reads, writes, searches, scans or compacts rows asks this
//! table rather than listing fields of its own. [`Content`] is what one
//! `add` or `edit` call gives those fields.
//!
//! The invariants between fields, such as which status owns which date, are
//! `schema`'s; this table describes each field alone.

use std::collections::BTreeMap;

use anyhow::Result;
use serde_json::Value as JsonValue;

use super::schema::{
    FIELD_AREA, FIELD_BASE_SHA, FIELD_COMPACTED_ON, FIELD_CONTEXT, FIELD_CREATED, FIELD_DEDUP_ID,
    FIELD_DISMISS_REASON, FIELD_DISMISSED, FIELD_DUPLICATE_OF, FIELD_EVIDENCE, FIELD_FINGERPRINTS,
    FIELD_FLOW, FIELD_FOCUS, FIELD_ID, FIELD_KIND, FIELD_LAST_SEEN, FIELD_NEED, FIELD_ORIGIN,
    FIELD_PARK_REASON, FIELD_PARKED, FIELD_PROBLEM, FIELD_PROMOTED, FIELD_PROMOTED_TO,
    FIELD_PROPOSAL, FIELD_RELATED, FIELD_REOPEN_RATIONALE, FIELD_RESOLUTION, FIELD_RESOLVED,
    FIELD_RESOLVED_COMMITS, FIELD_RESOLVED_FLOW, FIELD_RESOLVED_TASKS, FIELD_SEEN_COUNT,
    FIELD_SETTLED_BY, FIELD_STATUS, FIELD_SUMMARY, FIELD_SUPERSEDES, FIELD_TAGS, FIELD_TAKEN,
    FIELD_TERMINAL_DATE, FIELD_TERMINAL_REASON, FIELD_TIER, FIELD_VALUE, FIELD_WAITS_ON, NEEDS,
    ROW_KINDS, ROW_STATUSES, TIERS,
};
use crate::convert::json_type_name;
use crate::errors::{ErrorKind, tagged_err};
use crate::fields::{self as field_flags, FieldArgs};

/// What a field's value is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Shape {
    Text,
    /// An array of strings.
    List,
    /// One word of the vocabulary held here.
    OneOf(&'static [&'static str]),
    /// A TOML date or datetime.
    Date,
    /// An integer of 1 or more.
    Count,
}

/// Which verb changes the field on a stored row. `add` may set any field but
/// a minted one or `focus` at capture, whoever owns it afterwards.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Writer {
    Edit,
    Triage,
    Focus,
    Relate,
    /// Derived by tomlctl from the content, the clock or the fold; never the
    /// caller's to choose.
    Minted,
}

/// What `compact` does with the field.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Compaction {
    Dropped,
    /// On every compacted row.
    Kept,
    /// Copied when the live row holds it non-empty.
    KeptIfSet,
    /// Written by the fold itself; no live row carries it.
    Only,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Field {
    pub(crate) name: &'static str,
    pub(crate) shape: Shape,
    pub(crate) writer: Writer,
    /// Searched by `--grep` when the caller names no field.
    pub(crate) searched: bool,
    /// Checked for credentials when written.
    pub(crate) scanned: bool,
    pub(crate) compaction: Compaction,
}

impl Field {
    const fn new(name: &'static str, shape: Shape, writer: Writer) -> Self {
        Self {
            name,
            shape,
            writer,
            searched: false,
            scanned: false,
            compaction: Compaction::Dropped,
        }
    }

    const fn searched(self) -> Self {
        Self {
            searched: true,
            ..self
        }
    }

    const fn scanned(self) -> Self {
        Self {
            scanned: true,
            ..self
        }
    }

    /// Free text, both searched and scanned.
    const fn prose(name: &'static str, writer: Writer) -> Self {
        Self::new(name, Shape::Text, writer).searched().scanned()
    }

    const fn compacted(self, compaction: Compaction) -> Self {
        Self { compaction, ..self }
    }

    /// Whether a row of the live array may carry the field.
    pub(crate) fn is_live(&self) -> bool {
        self.compaction != Compaction::Only
    }
}

/// Every field a stored row may carry, live or compacted.
pub(crate) const FIELDS: &[Field] = &{
    use Compaction::{Kept, KeptIfSet, Only};
    use Shape::{Count, Date, List, OneOf, Text};
    use Writer::{Edit, Focus, Minted, Relate, Triage};
    [
        Field::new(FIELD_ID, Text, Minted).compacted(Kept),
        Field::new(FIELD_FINGERPRINTS, List, Minted).compacted(Kept),
        Field::new(FIELD_KIND, OneOf(ROW_KINDS), Edit).compacted(Kept),
        Field::new(FIELD_NEED, OneOf(NEEDS), Edit),
        Field::prose(FIELD_WAITS_ON, Edit),
        Field::prose(FIELD_SUMMARY, Edit).compacted(Kept),
        Field::new(FIELD_AREA, Text, Edit)
            .searched()
            .compacted(Kept),
        Field::new(FIELD_TAGS, List, Edit).searched().scanned(),
        Field::new(FIELD_STATUS, OneOf(ROW_STATUSES), Triage).compacted(Kept),
        Field::prose(FIELD_PROBLEM, Edit).compacted(KeptIfSet),
        Field::prose(FIELD_PROPOSAL, Edit),
        Field::prose(FIELD_VALUE, Edit),
        Field::prose(FIELD_SETTLED_BY, Edit),
        Field::new(FIELD_EVIDENCE, List, Edit).scanned(),
        Field::new(FIELD_ORIGIN, Text, Edit),
        Field::new(FIELD_FLOW, Text, Edit),
        Field::new(FIELD_BASE_SHA, Text, Edit),
        Field::new(FIELD_TIER, OneOf(TIERS), Edit),
        Field::new(FIELD_FOCUS, Count, Focus),
        Field::new(FIELD_CREATED, Date, Minted),
        Field::new(FIELD_LAST_SEEN, Date, Minted),
        Field::new(FIELD_SEEN_COUNT, Count, Minted),
        Field::new(FIELD_RELATED, List, Relate),
        Field::new(FIELD_DUPLICATE_OF, Text, Relate),
        Field::new(FIELD_SUPERSEDES, Text, Relate),
        Field::new(FIELD_TAKEN, Date, Triage),
        Field::new(FIELD_PROMOTED, Date, Triage),
        Field::new(FIELD_PROMOTED_TO, Text, Triage).compacted(KeptIfSet),
        Field::new(FIELD_PARKED, Date, Triage),
        Field::prose(FIELD_PARK_REASON, Triage),
        Field::new(FIELD_DISMISSED, Date, Triage),
        Field::prose(FIELD_DISMISS_REASON, Triage),
        Field::new(FIELD_RESOLVED, Date, Triage),
        Field::prose(FIELD_RESOLUTION, Triage),
        Field::prose(FIELD_REOPEN_RATIONALE, Triage),
        Field::new(FIELD_RESOLVED_FLOW, Text, Triage).compacted(KeptIfSet),
        Field::new(FIELD_RESOLVED_TASKS, List, Triage),
        Field::new(FIELD_RESOLVED_COMMITS, List, Triage),
        Field::new(FIELD_TERMINAL_DATE, Date, Minted).compacted(Only),
        Field::prose(FIELD_TERMINAL_REASON, Minted).compacted(Only),
        Field::new(FIELD_COMPACTED_ON, Date, Minted).compacted(Only),
    ]
};

pub(crate) fn field(name: &str) -> Option<&'static Field> {
    FIELDS.iter().find(|field| field.name == name)
}

/// The fields `edit` may change, in table order.
pub(crate) fn content_fields() -> impl Iterator<Item = &'static Field> {
    FIELDS.iter().filter(|field| field.writer == Writer::Edit)
}

/// Why a caller may not set `name`, naming the verb that owns it, or `None`
/// for a content field. A name
/// the store does not know is answered with the content fields and `also`,
/// the caller's other keys.
pub(crate) fn refusal_for(name: &str, also: &[&str]) -> Option<String> {
    if name == FIELD_CONTEXT {
        return Some(format!(
            "`{FIELD_CONTEXT}` is no longer a field; use `{FIELD_PROBLEM}`"
        ));
    }
    let writer = match name {
        FIELD_DEDUP_ID => Some(Writer::Minted),
        _ => field(name).map(|f| f.writer),
    };
    Some(match writer {
        Some(Writer::Edit) => return None,
        Some(Writer::Triage) => {
            format!("`{name}` is managed by `backlog triage` and cannot be set here")
        }
        Some(Writer::Focus) => {
            format!("`{name}` is owned by `backlog focus` and cannot be set here")
        }
        Some(Writer::Relate) => {
            format!(
                "`{name}` is written by `backlog relate`, whose `--remove` takes an edge off, \
                 and cannot be set here"
            )
        }
        Some(Writer::Minted) => format!("`{name}` is minted by tomlctl and cannot be set"),
        None => {
            let known: Vec<&str> = content_fields()
                .map(|f| f.name)
                .chain(also.iter().copied())
                .collect();
            format!(
                "`{name}` is not a backlog content field; expected one of {}",
                known.join(", ")
            )
        }
    })
}

/// What one call gives a content field.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Given {
    Cleared,
    Text(String),
    List(Vec<String>),
}

impl Given {
    /// A `--set` or `--set-file` value: comma-separated on a list field.
    fn from_flag(field: &Field, text: &str) -> Self {
        match field.shape {
            Shape::List => Self::List(text.split(',').map(str::to_string).collect()),
            _ => Self::Text(text.to_string()),
        }
    }

    fn from_json(field: &Field, value: &JsonValue) -> std::result::Result<Self, String> {
        let name = field.name;
        match (field.shape, value) {
            (_, JsonValue::Null) => Ok(Self::Cleared),
            (Shape::List, JsonValue::Array(entries)) => entries
                .iter()
                .map(|entry| match entry {
                    JsonValue::String(text) => Ok(text.clone()),
                    other => Err(format!(
                        "`{name}` holds a non-string entry ({})",
                        json_type_name(other)
                    )),
                })
                .collect::<std::result::Result<_, _>>()
                .map(Self::List),
            (Shape::List, other) => Err(format!(
                "`{name}` must be an array of strings, got {}",
                json_type_name(other)
            )),
            (_, JsonValue::String(text)) => Ok(Self::Text(text.clone())),
            (_, other) => Err(format!(
                "`{name}` must be a string, got {}",
                json_type_name(other)
            )),
        }
    }

    /// Blank text and an empty list say nothing, so they clear. List entries
    /// lose their outer spaces, so `alpha, beta` stores `beta`.
    fn settled(self) -> Self {
        match self {
            Self::Text(text) if text.trim().is_empty() => Self::Cleared,
            Self::List(entries) => {
                let entries: Vec<String> = entries
                    .iter()
                    .map(|entry| entry.trim())
                    .filter(|entry| !entry.is_empty())
                    .map(str::to_string)
                    .collect();
                match entries.is_empty() {
                    true => Self::Cleared,
                    false => Self::List(entries),
                }
            }
            other => other,
        }
    }

    /// Every string this writes.
    pub(crate) fn values(&self) -> &[String] {
        match self {
            Self::Cleared => &[],
            Self::Text(text) => std::slice::from_ref(text),
            Self::List(entries) => entries,
        }
    }
}

/// The content fields one call gives, each at most once.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Content {
    given: BTreeMap<&'static str, Given>,
}

impl Content {
    /// The flag form of `add` and `edit`: `own` holds the values of the flags
    /// named after a field.
    pub(crate) fn from_flags(
        own: impl IntoIterator<Item = (&'static str, Option<Given>)>,
        set: Vec<String>,
        set_file: Vec<String>,
        clear: &[String],
    ) -> Result<Self> {
        let refused = |msg| tagged_err(ErrorKind::Validation, None, msg);
        let mut content = Self::default();
        for (name, given) in own {
            if let Some(given) = given {
                content.give(name, |_| Ok(given)).map_err(refused)?;
            }
        }
        let pairs = field_flags::build(&FieldArgs {
            set,
            set_file,
            ..FieldArgs::default()
        })?;
        for (name, value) in &pairs {
            content
                .give(name, |field| match value {
                    JsonValue::String(text) => Ok(Given::from_flag(field, text)),
                    other => Given::from_json(field, other),
                })
                .map_err(refused)?;
        }
        for name in clear {
            content
                .give(name, |_| Ok(Given::Cleared))
                .map_err(refused)?;
        }
        Ok(content)
    }

    pub(crate) fn give_json(
        &mut self,
        name: &str,
        value: &JsonValue,
    ) -> std::result::Result<(), String> {
        self.give(name, |field| Given::from_json(field, value))
    }

    fn give(
        &mut self,
        name: &str,
        read: impl FnOnce(&Field) -> std::result::Result<Given, String>,
    ) -> std::result::Result<(), String> {
        if let Some(refusal) = refusal_for(name, &[]) {
            return Err(refusal);
        }
        let field = field(name).expect("a name that is not refused is in the table");
        if self.given.contains_key(field.name) {
            return Err(format!("field `{name}` is given more than once"));
        }
        self.given.insert(field.name, read(field)?.settled());
        Ok(())
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.given.is_empty()
    }

    pub(crate) fn get(&self, name: &str) -> Option<&Given> {
        self.given.get(name)
    }

    pub(crate) fn iter(&self) -> impl Iterator<Item = (&'static str, &Given)> {
        self.given.iter().map(|(name, given)| (*name, given))
    }

    /// Remove `name` and return what was given for it.
    pub(crate) fn take(&mut self, name: &str) -> Option<Given> {
        self.given.remove(name)
    }

    /// Set `name` whatever was given for it before.
    pub(crate) fn put(&mut self, name: &'static str, given: Given) {
        self.given.insert(name, given.settled());
    }

    /// Remove `name` and return its text, `None` when absent or cleared.
    pub(crate) fn take_text(&mut self, name: &str) -> Option<String> {
        match self.take(name) {
            Some(Given::Text(text)) => Some(text),
            _ => None,
        }
    }

    /// Remove `name` and return its entries, empty when absent or cleared.
    pub(crate) fn take_list(&mut self, name: &str) -> Vec<String> {
        match self.take(name) {
            Some(Given::List(entries)) => entries,
            _ => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeSet;

    use super::super::schema::{MANAGED_FIELDS, RELATION_FIELDS};
    use super::*;

    fn names(keep: impl Fn(&Field) -> bool) -> Vec<&'static str> {
        FIELDS.iter().filter(|f| keep(f)).map(|f| f.name).collect()
    }

    #[test]
    fn every_field_is_described_once_with_its_shape_and_writer() {
        use Shape::{Count, Date, List, OneOf, Text};
        use Writer::{Edit, Focus, Minted, Relate, Triage};
        let described: Vec<_> = FIELDS.iter().map(|f| (f.name, f.shape, f.writer)).collect();
        assert_eq!(
            described,
            [
                ("id", Text, Minted),
                ("fingerprints", List, Minted),
                ("kind", OneOf(ROW_KINDS), Edit),
                ("need", OneOf(NEEDS), Edit),
                ("waits_on", Text, Edit),
                ("summary", Text, Edit),
                ("area", Text, Edit),
                ("tags", List, Edit),
                ("status", OneOf(ROW_STATUSES), Triage),
                ("problem", Text, Edit),
                ("proposal", Text, Edit),
                ("value", Text, Edit),
                ("settled_by", Text, Edit),
                ("evidence", List, Edit),
                ("origin", Text, Edit),
                ("flow", Text, Edit),
                ("base_sha", Text, Edit),
                ("tier", OneOf(TIERS), Edit),
                ("focus", Count, Focus),
                ("created", Date, Minted),
                ("last_seen", Date, Minted),
                ("seen_count", Count, Minted),
                ("related", List, Relate),
                ("duplicate_of", Text, Relate),
                ("supersedes", Text, Relate),
                ("taken", Date, Triage),
                ("promoted", Date, Triage),
                ("promoted_to", Text, Triage),
                ("parked", Date, Triage),
                ("park_reason", Text, Triage),
                ("dismissed", Date, Triage),
                ("dismiss_reason", Text, Triage),
                ("resolved", Date, Triage),
                ("resolution", Text, Triage),
                ("reopen_rationale", Text, Triage),
                ("resolved_flow", Text, Triage),
                ("resolved_tasks", List, Triage),
                ("resolved_commits", List, Triage),
                ("terminal_date", Date, Minted),
                ("terminal_reason", Text, Minted),
                ("compacted_on", Date, Minted),
            ]
        );
        let unique: BTreeSet<_> = FIELDS.iter().map(|f| f.name).collect();
        assert_eq!(unique.len(), FIELDS.len());
    }

    #[test]
    fn a_field_is_found_by_name_and_the_old_keys_are_not_fields() {
        assert_eq!(field("need").map(|f| f.shape), Some(Shape::OneOf(NEEDS)));
        assert_eq!(field("dedup_id"), None);
        assert_eq!(field("context"), None);
    }

    #[test]
    fn a_field_another_verb_owns_is_refused_naming_it() {
        for (name, owner) in [
            ("status", "`backlog triage`"),
            ("resolution", "`backlog triage`"),
            ("taken", "`backlog triage`"),
            ("focus", "`backlog focus`"),
            ("related", "`backlog relate`"),
            ("supersedes", "`backlog relate`"),
            ("id", "minted"),
            ("fingerprints", "minted"),
            ("dedup_id", "minted"),
            ("seen_count", "minted"),
        ] {
            let msg = refusal_for(name, &[]).unwrap();
            assert!(msg.contains(owner), "{msg}");
        }
        let msg = refusal_for("colour", &["add_tags"]).unwrap();
        assert!(
            msg.contains("kind, need") && msg.ends_with("add_tags"),
            "{msg}"
        );
        for field in content_fields() {
            assert_eq!(refusal_for(field.name, &[]), None);
        }
    }

    fn flags(set: &[&str], clear: &[&str]) -> Result<Content> {
        let owned = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let own = [
            (FIELD_PROBLEM, Some(Given::Text("own".into()))),
            (FIELD_ORIGIN, None),
        ];
        Content::from_flags(own, owned(set), Vec::new(), &owned(clear))
    }

    #[test]
    fn flags_set_text_split_lists_and_clear() {
        let mut content = flags(&["value=a, b=c", "tags=x,,y", "evidence="], &["need"]).unwrap();
        assert_eq!(content.take_text("problem").as_deref(), Some("own"));
        assert_eq!(content.take_text("value").as_deref(), Some("a, b=c"));
        assert_eq!(content.take_list("tags"), ["x", "y"]);
        assert_eq!(content.take("evidence"), Some(Given::Cleared));
        assert_eq!(content.take("need"), Some(Given::Cleared));
        assert!(content.is_empty());

        let mut spaced = flags(&["tags=alpha, beta , ", "evidence=a.rs:1, b.rs:2"], &[]).unwrap();
        assert_eq!(spaced.take_list("tags"), ["alpha", "beta"]);
        assert_eq!(spaced.take_list("evidence"), ["a.rs:1", "b.rs:2"]);
    }

    #[test]
    fn a_field_given_twice_is_refused_whichever_flags_gave_it() {
        for (set, clear, named) in [
            (&["problem=x"][..], &[][..], "`problem`"),
            (&[], &["problem"], "`problem`"),
            (&["value=x", "value=y"], &[], "`value`"),
            (&["value=x"], &["value"], "`value`"),
            (&[], &["value", "value"], "`value`"),
        ] {
            let msg = flags(set, clear).unwrap_err().to_string();
            assert!(
                msg.contains(named) && msg.contains("more than once"),
                "{msg}"
            );
        }
        for set in ["status=open", "colour=red", "problem.x=1"] {
            assert!(flags(&[set], &[]).is_err(), "{set}");
        }
        let msg = flags(&["context=x"], &[]).unwrap_err().to_string();
        assert!(
            msg.contains("`problem`") && msg.contains("no longer"),
            "{msg}"
        );
    }

    #[test]
    fn the_schema_field_groups_have_the_writer_their_verb_names() {
        for name in MANAGED_FIELDS {
            assert_eq!(field(name).unwrap().writer, Writer::Triage, "{name}");
        }
        for name in RELATION_FIELDS {
            assert_eq!(field(name).unwrap().writer, Writer::Relate, "{name}");
        }
    }

    #[test]
    fn searched_and_scanned_fields_are_pinned() {
        assert_eq!(
            names(|f| f.searched),
            [
                "waits_on",
                "summary",
                "area",
                "tags",
                "problem",
                "proposal",
                "value",
                "settled_by",
                "park_reason",
                "dismiss_reason",
                "resolution",
                "reopen_rationale",
                "terminal_reason",
            ]
        );
        assert_eq!(
            names(|f| f.scanned != f.searched),
            ["area", "evidence"],
            "an area is searched only, an evidence ref scanned only"
        );
    }

    #[test]
    fn compaction_is_pinned() {
        assert_eq!(
            names(|f| f.compaction == Compaction::Kept),
            ["id", "fingerprints", "kind", "summary", "area", "status"]
        );
        assert_eq!(
            names(|f| f.compaction == Compaction::KeptIfSet),
            ["problem", "promoted_to", "resolved_flow"]
        );
        assert_eq!(
            names(|f| !f.is_live()),
            ["terminal_date", "terminal_reason", "compacted_on"]
        );
    }
}
