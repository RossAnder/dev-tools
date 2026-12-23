//! What the project's design home holds one surface to: the grade that counts
//! for it, the passages its builder and its critic both read in full, and the
//! names of the rest.

use std::path::Path;

use anyhow::Result;
use serde_json::{Value as JsonValue, json};

use crate::design::parts::{self, NoTable, PartTable};
use crate::design::passages::{Documents, Found};
use crate::design::{self, Area, DesignHome, Grade};
use crate::errors::{ErrorKind, tagged_err};
use crate::tasks::surfaces::{BY_USER, MustHave, Surface};

/// Passages every surface is held to where the document has them, whatever the
/// declaration names.
const ALWAYS_READ: [&str; 2] = ["Character", "Liked and disliked"];

pub(super) struct HeldTo {
    pub(super) grade: Grade,
    /// The area whose grade it is, `None` for the project's own.
    pub(super) area: Option<String>,
    pub(super) reason: String,
    pub(super) passages: Vec<HeldPassage>,
    /// Every other passage by name, in the shape of [`Documents::outline`].
    pub(super) rest: JsonValue,
    /// The text of each passage headed "Choosing a part"; more than one is a
    /// fault of the document.
    pub(super) part_tables: Vec<String>,
}

pub(super) struct HeldPassage {
    /// Its document and line.
    pub(super) place: String,
    pub(super) name: String,
    /// Never cut, however long.
    pub(super) text: String,
    /// It blocks at every grade.
    pub(super) firm: bool,
}

/// `None` when the project declares no design home. A name in the declaration
/// or the surface that opens no passage, or several, is refused.
pub(super) fn held_to(root: &Path, surface: &Surface) -> Result<Option<HeldTo>> {
    let Some(home) = design::load(root)? else {
        return Ok(None);
    };
    let documents = Documents::read(root, &home)?;
    let Opening { own, firm, area } = opening(root, &home, &documents, surface)?;

    let mut named = declared(&documents, "core", &home.core)?;
    for title in ALWAYS_READ {
        named.extend(documents.headed(title));
    }
    if let Some(area) = area {
        named.extend(area_passages(&documents, area)?);
    }
    named.extend(own);
    named.extend(&firm);

    let mut given: Vec<Found<'_>> = Vec::new();
    for found in named {
        if !given.iter().any(|known| known.place() == found.place()) {
            given.push(found);
        }
    }
    let passages = given
        .iter()
        .map(|found| HeldPassage {
            place: found.place(),
            name: found.name().to_string(),
            text: found.text().to_string(),
            firm: firm.iter().any(|f| f.holds(found)),
        })
        .collect();
    let (grade, reason) = home.graded(area);
    Ok(Some(HeldTo {
        grade,
        area: area.map(|a| a.name.clone()),
        reason: reason.to_string(),
        passages,
        rest: documents.outline_without(&given),
        part_tables: documents
            .headed(parts::TITLE)
            .iter()
            .map(|found| found.text().to_string())
            .collect(),
    }))
}

/// One place a quoted rule stands in.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Standing {
    /// Within a passage that blocks at every grade.
    pub(super) firm: bool,
    /// The area it belongs to, when that is less settled than the surface.
    pub(super) lower_area: Option<String>,
}

pub(super) struct Rules {
    pub(super) grade: Grade,
    /// For each quote, every place it stands in, `None` when no document of the
    /// design home holds it.
    pub(super) standings: Vec<Option<Vec<Standing>>>,
}

/// Where each of `quotes` stands, by the grade [`held_to`] gives the surface.
/// `None` when the project declares no design home.
pub(super) fn rules_quoted(
    root: &Path,
    surface: &Surface,
    quotes: &[&str],
) -> Result<Option<Rules>> {
    let Some(home) = design::load(root)? else {
        return Ok(None);
    };
    let documents = Documents::read(root, &home)?;
    let Opening { firm, area, .. } = opening(root, &home, &documents, surface)?;
    let (grade, _) = home.graded(area);
    let mut lower = Vec::new();
    for area in &home.areas {
        if area.grade < grade {
            lower.push((&area.name, area_passages(&documents, area)?));
        }
    }
    let standings = quotes
        .iter()
        .map(|quote| {
            let found = documents.quoting(quote)?;
            if found.is_empty() {
                // Before the first heading, where no passage and no area is.
                return Some(vec![Standing {
                    firm: false,
                    lower_area: None,
                }]);
            }
            let standing = |found: &Found<'_>| Standing {
                firm: firm.iter().any(|f| f.holds(found)),
                lower_area: lower
                    .iter()
                    .find(|(_, passages)| passages.iter().any(|p| p.holds(found)))
                    .map(|(name, _)| name.to_string()),
            };
            Some(found.iter().map(standing).collect())
        })
        .collect();
    Ok(Some(Rules { grade, standings }))
}

/// What decides how firmly a surface is held to its design home.
struct Opening<'a> {
    /// The passages the surface names itself.
    own: Vec<Found<'a>>,
    /// Those that block at every grade.
    firm: Vec<Found<'a>>,
    /// The area whose grade counts, `None` for the project's own.
    area: Option<&'a Area>,
}

fn opening<'a>(
    root: &Path,
    home: &'a DesignHome,
    documents: &'a Documents,
    surface: &Surface,
) -> Result<Opening<'a>> {
    let source = format!("surface `{}`: passage", surface.id);
    let own = find_all(documents, &surface.passages, &source)?;
    let firm = declared(documents, "firm", &home.firm)?;
    let area = area_of(root, home, documents, surface, &own)?;
    Ok(Opening { own, firm, area })
}

/// The passages the declaration names under its top-level `key`.
fn declared<'a>(documents: &'a Documents, key: &str, names: &[String]) -> Result<Vec<Found<'a>>> {
    find_all(documents, names, &format!("{}: `{key}`", design::CONFIG))
}

fn area_passages<'a>(documents: &'a Documents, area: &Area) -> Result<Vec<Found<'a>>> {
    let source = format!("{}: `passages` of area {:?}", design::CONFIG, area.name);
    find_all(documents, &area.passages, &source)
}

/// The area whose grade counts for the surface, by its paths and then by its
/// `own` passages.
fn area_of<'h>(
    root: &Path,
    home: &'h DesignHome,
    documents: &Documents,
    surface: &Surface,
    own: &[Found<'_>],
) -> Result<Option<&'h Area>> {
    match home.area_for(root, &surface.paths) {
        Some(area) => Ok(Some(area)),
        None => area_by_passage(home, documents, own),
    }
}

/// The first area one of whose passages holds one of the surface's `own`.
fn area_by_passage<'h>(
    home: &'h DesignHome,
    documents: &Documents,
    own: &[Found<'_>],
) -> Result<Option<&'h Area>> {
    if own.is_empty() {
        return Ok(None);
    }
    for area in &home.areas {
        let passages = area_passages(documents, area)?;
        if own.iter().any(|o| passages.iter().any(|p| p.holds(o))) {
            return Ok(Some(area));
        }
    }
    Ok(None)
}

/// `source` says in a refusal where the names stand.
fn find_all<'a>(
    documents: &'a Documents,
    names: &[String],
    source: &str,
) -> Result<Vec<Found<'a>>> {
    names
        .iter()
        .map(|name| {
            documents.find(name).map_err(|miss| {
                let message = format!("{source} {}", miss.told(name));
                tagged_err(miss.kind(), None, message)
            })
        })
        .collect()
}

/// The parts to choose from, as `{rows, internal}`, both empty with no table.
pub(super) fn shared_parts(tables: &[String]) -> Result<JsonValue> {
    let refuse = |what: &str| {
        let message = format!(
            "the passage headed {:?} {what}; `tomlctl design check` says what it needs",
            parts::TITLE
        );
        tagged_err(ErrorKind::Validation, None, message)
    };
    let table = match PartTable::only(tables) {
        Ok(table) => table,
        Err(NoTable::Unwritten) => return Ok(json!({ "rows": [], "internal": [] })),
        Err(NoTable::Tableless) => return Err(refuse("holds no table of parts")),
        Err(NoTable::Several(_)) => return Err(refuse("is in the document more than once")),
    };
    let rows: Vec<JsonValue> = table
        .rows
        .iter()
        .map(|row| {
            json!({
                "job": row.job,
                "parts": row.parts,
                "not_for": row.not_for,
                "use_instead": row.use_instead,
            })
        })
        .collect();
    Ok(json!({ "rows": rows, "internal": table.internal }))
}

/// The user's must-haves, then the drafter's, each in the order given.
pub(super) fn users_first(must_haves: &[MustHave]) -> Vec<&MustHave> {
    let mut sorted: Vec<&MustHave> = must_haves.iter().collect();
    sorted.sort_by_key(|must_have| must_have.by != BY_USER);
    sorted
}
