//! `review schema` — JSON Schemas built from the field catalogue.
//!
//! `finding` is the row an agent submits to `review add`: the input fields
//! of the catalogue, closed, with each kind's required set and an `if`/`then`
//! per conditional field. A plan-family field is listed but never required,
//! since a row does not carry its family. `cell-return` and `verdict-return`
//! are the objects agents echo back to the orchestrator.

use std::collections::BTreeSet;

use anyhow::Result;
use clap::Args;
use serde_json::{Map, Value as JsonValue, json};

use super::fields::{
    self, BlockedOn, FIELDS, FieldSpec, Kind, Need, Origin, PathForm, Record, Route, Severity, Ty,
};
use super::invalid;
use crate::cli::ReadIntegrityArgs;
use crate::output::print_json;

#[derive(Args)]
pub(crate) struct ReviewSchemaArgs {
    #[arg(value_name = "TARGET", help = "finding|cell-return|verdict-return")]
    pub(crate) target: String,
    #[arg(long = "kind", value_name = "KIND", help = "defect|cleanup|advisory")]
    pub(crate) kind: Option<String>,
    #[command(flatten)]
    pub(crate) integrity: ReadIntegrityArgs,
}

impl super::Verb for ReviewSchemaArgs {
    fn run(self) -> Result<()> {
        run(self)
    }
}

const DIALECT: &str = "https://json-schema.org/draft/2020-12/schema";
pub(crate) const TARGETS: &[&str] = &["finding", "cell-return", "verdict-return"];

pub(crate) fn run(args: ReviewSchemaArgs) -> Result<()> {
    let kind = match args.kind.as_deref() {
        None => None,
        Some(text) => Some(Kind::parse(text).ok_or_else(|| {
            invalid(format!(
                "--kind {text:?} is not one of {}",
                Kind::VALUES.join(", ")
            ))
        })?),
    };
    let schema = match (args.target.as_str(), kind) {
        ("finding", kind) => finding(kind),
        ("cell-return" | "verdict-return", Some(_)) => {
            return Err(invalid("--kind applies only to `review schema finding`"));
        }
        ("cell-return", None) => cell_return(),
        ("verdict-return", None) => verdict_return(),
        (other, _) => {
            return Err(invalid(format!(
                "schema target {other:?} is not one of {}",
                TARGETS.join(", ")
            )));
        }
    };
    print_json(&schema)
}

fn input_fields(kind: Option<Kind>) -> impl Iterator<Item = &'static FieldSpec> {
    FIELDS.iter().filter(move |s| {
        s.record == Record::Finding
            && s.origin == Origin::Input
            && kind.is_none_or(|k| s.kinds.contains(k))
    })
}

/// The fields every row of `kind` needs, whatever its family or other values.
fn required(kind: Kind) -> Vec<&'static str> {
    input_fields(Some(kind))
        .filter(|s| s.family.is_none())
        .filter(|s| match s.need {
            Need::Required => true,
            Need::RequiredFor(kinds) => kinds.contains(kind),
            _ => false,
        })
        .map(|s| s.name)
        .collect()
}

fn typed(ty: &str) -> Map<String, JsonValue> {
    let mut out = Map::new();
    out.insert("type".into(), json!(ty));
    out
}

fn property(spec: &FieldSpec) -> JsonValue {
    let mut text = typed("string");
    if !spec.values.is_empty() {
        text.insert("enum".into(), json!(spec.values));
    }
    if let Some(cap) = spec.cap {
        text.insert("maxLength".into(), json!(cap));
    }
    let mut out = match spec.ty {
        Ty::Str => text,
        Ty::Date => {
            text.insert("format".into(), json!("date"));
            text
        }
        Ty::StrList => {
            let mut list = typed("array");
            list.insert("items".into(), JsonValue::Object(text));
            if let Some(max) = spec.max_items {
                list.insert("maxItems".into(), json!(max));
            }
            if let Some(min) = spec.min_items {
                list.insert("minItems".into(), json!(min));
            }
            list
        }
        Ty::Int => {
            let mut int = typed("integer");
            if let Some((lo, hi)) = spec.range {
                int.insert("minimum".into(), json!(lo));
                if hi != i64::MAX {
                    int.insert("maximum".into(), json!(hi));
                }
            }
            int
        }
        Ty::Any => Map::new(),
        Ty::Bool => typed("boolean"),
        Ty::Table => typed("object"),
        Ty::TableList => {
            let mut list = typed("array");
            list.insert("items".into(), json!({"type": "object"}));
            list
        }
    };
    let mut notes = Vec::new();
    let position = match spec.path {
        PathForm::Path => Some("no line position"),
        PathForm::Site => Some("may end in a line position"),
        PathForm::No | PathForm::Citation => None,
    };
    if let Some(position) = position {
        notes.push(format!("repo-relative, `/`-separated, no `..`, {position}"));
    }
    if let Some(family) = spec.family {
        let need = match spec.need {
            Need::RequiredFor(_) => "; required for defect and cleanup there",
            _ => "",
        };
        notes.push(format!("{} family only{need}", family.as_str()));
    }
    if spec.need == Need::OldText {
        notes.push(
            "required for direction change or remove, and for add unless target_file names a new file, except in the plan family"
                .to_string(),
        );
    }
    if let Need::WhenBlockedOn(blocks) = spec.need {
        notes.push(format!(
            "required when blocked_on is {}",
            block_names(blocks).join(" or ")
        ));
    }
    if !notes.is_empty() {
        out.insert("description".into(), json!(notes.join("; ")));
    }
    JsonValue::Object(out)
}

/// `if`/`then` rules for the fields whose need depends on another field.
fn conditionals(kind: Kind) -> Vec<JsonValue> {
    input_fields(Some(kind))
        .filter_map(|s| match s.need {
            Need::WhenChallenge => Some(json!({
                "if": {"properties": {"angle": {"const": "challenge"}}, "required": ["angle"]},
                "then": {"required": [s.name]},
            })),
            Need::WhenBlockedOn(blocks) => Some(json!({
                "if": {
                    "properties": {"blocked_on": {"enum": block_names(blocks)}},
                    "required": ["blocked_on"],
                },
                "then": {"required": [s.name]},
            })),
            _ => None,
        })
        .collect()
}

fn block_names(blocks: &[BlockedOn]) -> Vec<&'static str> {
    blocks.iter().map(|b| b.as_str()).collect()
}

fn properties(kind: Option<Kind>) -> Map<String, JsonValue> {
    let mut out = Map::new();
    for spec in input_fields(kind) {
        out.entry(spec.name.to_string())
            .or_insert_with(|| property(spec));
    }
    if let Some(kind) = kind {
        out.insert(
            "kind".into(),
            json!({"type": "string", "const": kind.as_str()}),
        );
    }
    out
}

fn finding(kind: Option<Kind>) -> JsonValue {
    let mut schema = Map::new();
    schema.insert("$schema".into(), json!(DIALECT));
    schema.insert("type".into(), json!("object"));
    schema.insert("additionalProperties".into(), json!(false));
    match kind {
        Some(kind) => {
            schema.insert(
                "title".into(),
                json!(format!("review finding ({})", kind.as_str())),
            );
            schema.insert(
                "properties".into(),
                JsonValue::Object(properties(Some(kind))),
            );
            schema.insert("required".into(), json!(required(kind)));
            let rules = conditionals(kind);
            if !rules.is_empty() {
                schema.insert("allOf".into(), json!(rules));
            }
        }
        None => {
            schema.insert("title".into(), json!("review finding"));
            schema.insert("properties".into(), JsonValue::Object(properties(None)));
            let common: Vec<&str> = required(Kind::Defect)
                .into_iter()
                .filter(|name| Kind::ALL.iter().all(|&k| required(k).contains(name)))
                .collect();
            schema.insert("required".into(), json!(common));
            let branches: Vec<JsonValue> = Kind::ALL.iter().map(|&k| kind_branch(k)).collect();
            schema.insert("allOf".into(), json!(branches));
        }
    }
    JsonValue::Object(schema)
}

/// The `if kind = k` branch of the kind-free schema: k's required fields and
/// conditionals, and a refusal of every field that does not apply to k.
fn kind_branch(kind: Kind) -> JsonValue {
    let own: BTreeSet<&str> = input_fields(Some(kind)).map(|s| s.name).collect();
    let foreign: BTreeSet<&str> = input_fields(None)
        .map(|s| s.name)
        .filter(|name| !own.contains(name))
        .collect();
    let mut then = Map::new();
    then.insert("required".into(), json!(required(kind)));
    let rules = conditionals(kind);
    if !rules.is_empty() {
        then.insert("allOf".into(), json!(rules));
    }
    if !foreign.is_empty() {
        let any: Vec<JsonValue> = foreign.iter().map(|f| json!({"required": [f]})).collect();
        then.insert("not".into(), json!({"anyOf": any}));
    }
    json!({
        "if": {"properties": {"kind": {"const": kind.as_str()}}, "required": ["kind"]},
        "then": then,
    })
}

fn cell_return() -> JsonValue {
    json!({
        "title": "review cell-return",
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "cell": {"type": "string", "pattern": "^C[1-9][0-9]*$"},
            "findings": {
                "type": "array",
                "items": {
                    "type": "object",
                    "additionalProperties": false,
                    "properties": {
                        "id": {"type": "string", "pattern": "^F[1-9][0-9]*$"},
                        "kind": {"type": "string", "enum": Kind::VALUES},
                        "severity": {"type": ["string", "null"], "enum": severity_or_null()},
                        "route": {"type": "string", "enum": Route::VALUES},
                        "same_as": {"type": "boolean"},
                        "summary": {"type": "string"},
                    },
                    "required": ["id", "kind", "route"],
                },
            },
            "status": {"type": "string", "enum": sealed_statuses()},
            "escalate": {"type": "array", "items": {"type": "string"}},
        },
        "required": ["cell", "findings", "status"],
    })
}

fn severity_or_null() -> Vec<JsonValue> {
    Severity::VALUES
        .iter()
        .map(|s| json!(s))
        .chain(std::iter::once(JsonValue::Null))
        .collect()
}

/// The statuses `review cover` seals a cell with.
fn sealed_statuses() -> Vec<&'static str> {
    fields::CellStatus::ALL
        .iter()
        .filter(|s| **s != fields::CellStatus::Assigned)
        .map(|s| s.as_str())
        .collect()
}

/// The verdict-return object. It carries no top-level combinator, which the
/// agent API refuses in an input schema; `review verdict` enforces that
/// `unblocks` and `fix_sketch` each need the other.
fn verdict_return() -> JsonValue {
    let verdict_field = |name: &str| {
        let spec = fields::spec(Record::Verdict, name, None)
            .unwrap_or_else(|| panic!("the catalogue lists a verdict's {name}"));
        property(spec)
    };
    json!({
        "title": "review verdict-return",
        "type": "object",
        "additionalProperties": false,
        "properties": {
            "finding": {"type": "string", "pattern": "^F[1-9][0-9]*$"},
            "verdict": {"type": "string", "enum": fields::VERDICTS},
            "reroute": {"type": "string", "enum": [Route::Verifier.as_str()]},
            "unblocks": verdict_field("unblocks"),
            "fix_sketch": verdict_field("fix_sketch"),
        },
        "required": ["finding", "verdict"],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::review::fields::{Family, RowContext, validate_row};

    /// What `review add`'s validator demands of `row`: the fields it refuses
    /// as missing.
    fn validator_requires(row: JsonValue, family: Family) -> BTreeSet<String> {
        let row = row.as_object().expect("an object").clone();
        let ctx = RowContext {
            family,
            target_exists: &|_| true,
        };
        validate_row(Record::Finding, &row, &ctx)
            .err()
            .unwrap_or_default()
            .into_iter()
            .filter(|r| r.reason.starts_with("is required"))
            .map(|r| r.field)
            .collect()
    }

    fn names(value: &JsonValue) -> BTreeSet<String> {
        value
            .as_array()
            .expect("a list of names")
            .iter()
            .map(|v| v.as_str().expect("a name").to_string())
            .collect()
    }

    fn then_requires(rules: &JsonValue, field: &str, value: &str) -> BTreeSet<String> {
        rules
            .as_array()
            .into_iter()
            .flatten()
            .filter(|rule| {
                let cond = &rule["if"]["properties"][field];
                cond["const"] == json!(value)
                    || cond["enum"]
                        .as_array()
                        .is_some_and(|values| values.contains(&json!(value)))
            })
            .flat_map(|rule| names(&rule["then"]["required"]))
            .collect()
    }

    #[test]
    fn schema_agrees_with_field_catalogue() {
        let whole = finding(None);
        for &kind in Kind::ALL {
            let k = kind.as_str();
            let schema = finding(Some(kind));
            let required = names(&schema["required"]);
            let mut expected = validator_requires(json!({"kind": k}), Family::Code);
            expected.insert("kind".to_string());
            assert_eq!(required, expected, "{k}: required set");

            let branch = whole["allOf"]
                .as_array()
                .unwrap()
                .iter()
                .find(|b| b["if"]["properties"]["kind"]["const"] == json!(k))
                .expect("a branch per kind");
            assert_eq!(names(&branch["then"]["required"]), expected, "{k}: branch");

            let plan_only = validator_requires(json!({"kind": k}), Family::Plan);
            for extra in plan_only.difference(&expected) {
                let note = schema["properties"][extra]["description"]
                    .as_str()
                    .unwrap_or_default();
                assert!(
                    note.contains("plan family only; required"),
                    "{k}: plan-family `{extra}` must say it is required there: {note:?}"
                );
            }

            let props: BTreeSet<String> = schema["properties"]
                .as_object()
                .unwrap()
                .keys()
                .cloned()
                .collect();
            let catalogued: BTreeSet<String> = FIELDS
                .iter()
                .filter(|s| {
                    s.record == Record::Finding
                        && s.origin == Origin::Input
                        && s.kinds.contains(kind)
                })
                .map(|s| s.name.to_string())
                .collect();
            assert_eq!(props, catalogued, "{k}: properties");
        }

        let cleanup = finding(Some(Kind::Cleanup));
        for direction in ["change", "remove"] {
            let demanded = validator_requires(
                json!({"kind": "cleanup", "direction": direction}),
                Family::Code,
            );
            assert!(demanded.contains("old"), "the validator demands old");
            assert!(
                cleanup.get("allOf").is_none_or(|rules| then_requires(
                    rules,
                    "direction",
                    direction
                )
                .is_empty()),
                "{direction}: the schema cannot see the family, so it leaves old to the validator"
            );
        }
        let advisory = finding(Some(Kind::Advisory));
        assert!(
            validator_requires(
                json!({"kind": "advisory", "angle": "challenge"}),
                Family::Code
            )
            .contains("challenges")
        );
        assert_eq!(
            then_requires(&advisory["allOf"], "angle", "challenge"),
            BTreeSet::from(["challenges".to_string()])
        );
    }

    #[test]
    fn schema_and_validator_agree_on_blocked_detail() {
        for kind in [Kind::Defect, Kind::Cleanup] {
            let k = kind.as_str();
            let schema = finding(Some(kind));
            let plain = validator_requires(json!({"kind": k}), Family::Code);
            for &block in BlockedOn::ALL {
                let b = block.as_str();
                let demanded: BTreeSet<String> =
                    validator_requires(json!({"kind": k, "blocked_on": b}), Family::Code)
                        .difference(&plain)
                        .cloned()
                        .collect();
                assert!(!demanded.is_empty(), "{k} {b}: a block demands detail");
                assert_eq!(
                    then_requires(&schema["allOf"], "blocked_on", b),
                    demanded,
                    "{k} {b}"
                );
            }
            assert_eq!(
                schema["properties"]["blocked_options"]["minItems"],
                json!(2),
                "{k}"
            );
            assert!(schema["properties"].get("fix_shape").is_none(), "{k}");
        }
        assert!(
            validator_requires(json!({"kind": "advisory"}), Family::Code)
                .iter()
                .all(|f| !f.starts_with("blocked_"))
        );
    }

    #[test]
    fn computed_fields_are_not_offered() {
        let schema = finding(None);
        let props = schema["properties"].as_object().unwrap();
        for computed in ["id", "status", "route", "anchor", "first_seen", "related"] {
            assert!(!props.contains_key(computed), "{computed} is computed");
        }
    }

    #[test]
    fn return_schemas_name_their_required_keys() {
        assert_eq!(
            names(&cell_return()["required"]),
            BTreeSet::from(["cell", "findings", "status"].map(String::from))
        );
        let entry = &cell_return()["properties"]["findings"]["items"];
        assert_eq!(entry["properties"]["summary"]["type"], "string");
        assert_eq!(
            names(&entry["required"]),
            BTreeSet::from(["id", "kind", "route"].map(String::from))
        );
        assert_eq!(
            names(&verdict_return()["required"]),
            BTreeSet::from(["finding", "verdict"].map(String::from))
        );
    }

    #[test]
    fn verdict_return_has_no_top_level_combinator() {
        let schema = verdict_return();
        let object = schema.as_object().expect("an object");
        for key in ["allOf", "anyOf", "oneOf"] {
            assert!(!object.contains_key(key), "{key} at the top level");
        }
    }

    #[test]
    fn verdict_return_and_validator_agree_on_unblocking() {
        let refused = |extra: JsonValue| -> BTreeSet<String> {
            let mut row = json!({
                "finding": "F1",
                "by": "verifier",
                "verdict": "confirmed",
                "citation": "src/a.rs:1",
                "rationale": "answered",
            });
            row.as_object_mut()
                .unwrap()
                .extend(extra.as_object().unwrap().clone());
            let ctx = RowContext {
                family: Family::Code,
                target_exists: &|_| true,
            };
            validate_row(Record::Verdict, row.as_object().unwrap(), &ctx)
                .err()
                .unwrap_or_default()
                .into_iter()
                .map(|r| r.field)
                .collect()
        };
        let schema = verdict_return();
        assert_eq!(
            refused(json!({"unblocks": true})),
            BTreeSet::from(["fix_sketch".to_string()]),
            "unblocks needs a fix_sketch"
        );
        assert_eq!(
            refused(json!({"fix_sketch": "s", "unblocks": false})),
            BTreeSet::from(["fix_sketch".to_string()])
        );
        assert!(refused(json!({"fix_sketch": "s", "unblocks": true})).is_empty());
        assert!(refused(json!({})).is_empty());
        let sketch_cap = fields::cap(Record::Verdict, "fix_sketch");
        assert_eq!(
            schema["properties"]["fix_sketch"]["maxLength"],
            json!(sketch_cap)
        );
    }
}
