//! A milestone's surfaces: the screens, panels or pages it builds or reshapes,
//! each one `[[milestones.surfaces]]` table.
//!
//! The reader is strict, so a damaged surface is an error rather than one that
//! reads as absent and is erased at the next write. The writer leaves out every
//! key that holds nothing, and [`Surface::to_json`] prints the same shape, so a
//! printed surface reads back as the one stored.

use anyhow::{Result, anyhow};
use serde_json::{Map as JsonMap, Value as JsonValue};
use toml::Value as TomlValue;
use toml::map::Map;

use super::schema::{lf, lf_arr_value};
use crate::convert::toml_to_json;

/// The `by` of a must-have the user confirmed.
pub(crate) const BY_USER: &str = "user";
/// The `how` of a part made for the surface.
pub(crate) const HOW_NEW: &str = "new";
/// A must-have the user confirmed blocks a build; a drafter's is a proposal.
pub(crate) const MUST_HAVE_BY: [&str; 2] = [BY_USER, "drafter"];
pub(crate) const PART_HOW: [&str; 3] = ["reused", "extended", HOW_NEW];

const SURFACE_KEYS: [&str; 10] = [
    "id",
    "job",
    "replaces",
    "paths",
    "direction",
    "patch",
    "passages",
    "states",
    "must_haves",
    "parts",
];
const STATE_KEYS: [&str; 5] = ["name", "shows", "size", "theme", "must_fit"];
const MUST_HAVE_KEYS: [&str; 2] = ["text", "by"];
const PART_KEYS: [&str; 4] = ["use", "part", "how", "why"];

type Table = Map<String, TomlValue>;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Surface {
    pub(crate) id: String,
    /// What a person comes to it to do.
    pub(crate) job: String,
    /// The surface exists today, so its states are captured before the first
    /// edit.
    pub(crate) replaces: bool,
    /// The source files or globs it is built from.
    pub(crate) paths: Vec<String>,
    /// The picture of the picked direction and the patch that drew it: where a
    /// builder starts, which no build is compared with.
    pub(crate) direction: String,
    pub(crate) patch: String,
    /// Opening words of the design document's passages it is held to.
    pub(crate) passages: Vec<String>,
    pub(crate) states: Vec<SurfaceState>,
    pub(crate) must_haves: Vec<MustHave>,
    pub(crate) parts: Vec<Part>,
}

/// One `name` in one `theme`, a pair unique within the milestone.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct SurfaceState {
    pub(crate) name: String,
    pub(crate) shows: String,
    /// `<width>x<height>`, `""` for the size the capture command declares.
    pub(crate) size: String,
    /// `""` for the project's first theme.
    pub(crate) theme: String,
    /// It has to fit its window without scrolling.
    pub(crate) must_fit: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct MustHave {
    pub(crate) text: String,
    /// One of [`MUST_HAVE_BY`].
    pub(crate) by: String,
}

/// The shared part chosen for one use on the surface.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Part {
    pub(crate) r#use: String,
    pub(crate) part: String,
    /// One of [`PART_HOW`].
    pub(crate) how: String,
    pub(crate) why: String,
}

impl Surface {
    /// `context` names the table in an error.
    pub(crate) fn from_toml(value: &TomlValue, context: &str) -> Result<Self> {
        let table = Reader::of(value, context.to_string())?;
        let id = table.text("id")?;
        if id.is_empty() {
            return Err(anyhow!("{context} has no `id`"));
        }
        Ok(Self {
            id,
            job: table.text("job")?,
            replaces: table.flag("replaces")?,
            paths: table.texts("paths")?,
            direction: table.text("direction")?,
            patch: table.text("patch")?,
            passages: table.texts("passages")?,
            states: table.tables("states", |state| {
                Ok(SurfaceState {
                    name: state.text("name")?,
                    shows: state.text("shows")?,
                    size: state.text("size")?,
                    theme: state.text("theme")?,
                    must_fit: state.flag("must_fit")?,
                })
            })?,
            must_haves: table.tables("must_haves", |entry| {
                Ok(MustHave {
                    text: entry.text("text")?,
                    by: entry.text("by")?,
                })
            })?,
            parts: table.tables("parts", |entry| {
                Ok(Part {
                    r#use: entry.text("use")?,
                    part: entry.text("part")?,
                    how: entry.text("how")?,
                    why: entry.text("why")?,
                })
            })?,
        })
    }

    pub(crate) fn to_toml(&self) -> TomlValue {
        let Self {
            id,
            job,
            replaces,
            paths,
            direction,
            patch,
            passages,
            states,
            must_haves,
            parts,
        } = self;
        let mut table = Table::new();
        put_text(&mut table, "id", id);
        put_text(&mut table, "job", job);
        put_flag(&mut table, "replaces", *replaces);
        put_texts(&mut table, "paths", paths);
        put_text(&mut table, "direction", direction);
        put_text(&mut table, "patch", patch);
        put_texts(&mut table, "passages", passages);
        put_tables(&mut table, "states", states, |state| {
            let SurfaceState {
                name,
                shows,
                size,
                theme,
                must_fit,
            } = state;
            let mut entry = Table::new();
            put_text(&mut entry, "name", name);
            put_text(&mut entry, "shows", shows);
            put_text(&mut entry, "size", size);
            put_text(&mut entry, "theme", theme);
            put_flag(&mut entry, "must_fit", *must_fit);
            entry
        });
        put_tables(&mut table, "must_haves", must_haves, |must_have| {
            let MustHave { text, by } = must_have;
            let mut entry = Table::new();
            put_text(&mut entry, "text", text);
            put_text(&mut entry, "by", by);
            entry
        });
        put_tables(&mut table, "parts", parts, |choice| {
            let Part {
                r#use,
                part,
                how,
                why,
            } = choice;
            let mut entry = Table::new();
            put_text(&mut entry, "use", r#use);
            put_text(&mut entry, "part", part);
            put_text(&mut entry, "how", how);
            put_text(&mut entry, "why", why);
            entry
        });
        TomlValue::Table(table)
    }

    pub(crate) fn to_json(&self) -> JsonValue {
        toml_to_json(&self.to_toml())
    }
}

/// A milestone's `surfaces`, empty when the key is absent.
pub(super) fn surfaces_from_toml(table: &Table, index: usize) -> Result<Vec<Surface>> {
    let Some(raw) = table.get("surfaces") else {
        return Ok(Vec::new());
    };
    raw.as_array()
        .ok_or_else(|| anyhow!("milestones[{index}].surfaces is not an array"))?
        .iter()
        .enumerate()
        .map(|(at, entry)| {
            Surface::from_toml(entry, &format!("milestones[{index}].surfaces[{at}]"))
        })
        .collect()
}

pub(super) fn surfaces_to_toml(surfaces: &[Surface]) -> TomlValue {
    TomlValue::Array(surfaces.iter().map(Surface::to_toml).collect())
}

pub(crate) fn surfaces_json(surfaces: &[Surface]) -> JsonValue {
    JsonValue::Array(surfaces.iter().map(Surface::to_json).collect())
}

/// Why a caller's surface `row` holds a key no surface has, `None` when every
/// key is known. The store's reader drops such a key, so a writer asks first.
pub(crate) fn unknown_key(row: &JsonMap<String, JsonValue>) -> Option<String> {
    let nested = [
        ("states", &STATE_KEYS[..]),
        ("must_haves", &MUST_HAVE_KEYS[..]),
        ("parts", &PART_KEYS[..]),
    ];
    let unknown = |map: &JsonMap<String, JsonValue>, known: &[&str], place: &str| {
        map.keys()
            .find(|key| !known.contains(&key.as_str()))
            .map(|key| {
                format!(
                    "unknown field `{key}` in {place} — accepted fields are {}",
                    known.join(", ")
                )
            })
    };
    unknown(row, &SURFACE_KEYS, "a surface").or_else(|| {
        nested.iter().find_map(|(list, known)| {
            row.get(*list)?
                .as_array()?
                .iter()
                .filter_map(JsonValue::as_object)
                .find_map(|entry| unknown(entry, known, &format!("a `{list}` entry")))
        })
    })
}

/// A table with its path for an error. An absent key reads as empty and one of
/// the wrong type is refused.
struct Reader<'a> {
    table: &'a Table,
    context: String,
}

impl<'a> Reader<'a> {
    fn of(value: &'a TomlValue, context: String) -> Result<Self> {
        match value.as_table() {
            Some(table) => Ok(Self { table, context }),
            None => Err(anyhow!("{context} is not a table")),
        }
    }

    fn text(&self, key: &str) -> Result<String> {
        match self.table.get(key) {
            None => Ok(String::new()),
            Some(raw) => raw
                .as_str()
                .map(lf)
                .ok_or_else(|| anyhow!("{}.{key} is not a string", self.context)),
        }
    }

    fn flag(&self, key: &str) -> Result<bool> {
        match self.table.get(key) {
            None => Ok(false),
            Some(raw) => raw
                .as_bool()
                .ok_or_else(|| anyhow!("{}.{key} is not a boolean", self.context)),
        }
    }

    fn array(&self, key: &str) -> Result<&'a [TomlValue]> {
        match self.table.get(key) {
            None => Ok(&[]),
            Some(raw) => raw
                .as_array()
                .map(Vec::as_slice)
                .ok_or_else(|| anyhow!("{}.{key} is not an array", self.context)),
        }
    }

    fn texts(&self, key: &str) -> Result<Vec<String>> {
        self.array(key)?
            .iter()
            .enumerate()
            .map(|(at, entry)| {
                entry
                    .as_str()
                    .map(lf)
                    .ok_or_else(|| anyhow!("{}.{key}[{at}] is not a string", self.context))
            })
            .collect()
    }

    fn tables<T>(&self, key: &str, read: impl Fn(&Reader<'a>) -> Result<T>) -> Result<Vec<T>> {
        self.array(key)?
            .iter()
            .enumerate()
            .map(|(at, entry)| read(&Reader::of(entry, format!("{}.{key}[{at}]", self.context))?))
            .collect()
    }
}

fn put_text(table: &mut Table, key: &str, text: &str) {
    if !text.is_empty() {
        table.insert(key.to_string(), TomlValue::String(lf(text)));
    }
}

fn put_flag(table: &mut Table, key: &str, flag: bool) {
    if flag {
        table.insert(key.to_string(), TomlValue::Boolean(true));
    }
}

fn put_texts(table: &mut Table, key: &str, texts: &[String]) {
    if !texts.is_empty() {
        table.insert(key.to_string(), lf_arr_value(texts));
    }
}

fn put_tables<T>(table: &mut Table, key: &str, entries: &[T], write: impl Fn(&T) -> Table) {
    if !entries.is_empty() {
        let entries = entries
            .iter()
            .map(|entry| TomlValue::Table(write(entry)))
            .collect();
        table.insert(key.to_string(), TomlValue::Array(entries));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(text: &str) -> Result<Surface> {
        let doc: TomlValue = toml::from_str(text).expect("the fixture parses");
        Surface::from_toml(&doc, "milestones[0].surfaces[0]")
    }

    #[test]
    fn a_full_surface_reads_back_as_written() {
        let surface = read(
            r#"
id = "library"
job = "find one book among many and open it"
replaces = true
paths = ["web/src/library/**"]
direction = "docs/library-shelf.png"
patch = "changes.patch"
passages = ["Tables"]
states = [{ name = "library-02", shows = "four hundred books", size = "1280x800", theme = "light", must_fit = true }]
must_haves = [{ text = "the title stays readable", by = "user" }]
parts = [{ use = "choose a filter", part = "SegmentedControl", how = "reused", why = "named for this use" }]
"#,
        )
        .expect("reads");
        let written = surface.to_toml();
        let keys: Vec<&String> = written.as_table().expect("a table").keys().collect();
        assert_eq!(keys, SURFACE_KEYS, "every key is written once set");
        assert_eq!(Surface::from_toml(&written, "s").expect("reads"), surface);
        let printed = surface.to_json();
        assert_eq!(unknown_key(printed.as_object().expect("an object")), None);
    }

    #[test]
    fn a_damaged_surface_is_refused_naming_the_place() {
        for (text, place) in [
            ("job = \"j\"", "has no `id`"),
            ("id = \"a\"\nreplaces = \"yes\"", "surfaces[0].replaces"),
            ("id = \"a\"\npaths = [1]", "surfaces[0].paths[0]"),
            ("id = \"a\"\nstates = [\"x\"]", "surfaces[0].states[0]"),
            (
                "id = \"a\"\nmust_haves = [{ text = 3 }]",
                "surfaces[0].must_haves[0].text",
            ),
        ] {
            let err = read(text).expect_err(text).to_string();
            assert!(err.contains(place), "{text}: {err}");
        }
    }
}
