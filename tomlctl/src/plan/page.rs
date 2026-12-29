//! `plan page`: the two pages the user looks at, each one HTML file with its
//! pictures inside it: the directions drawn for a milestone's surfaces beside
//! today's screens, and its finished surfaces beside what they replace.
//!
//! The page only tells what the records hold. Every text that comes from a
//! note, a store or a capture goes through [`esc`] on its way in.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::PathBuf;

use anyhow::{Context, Result};
use serde_json::{Value as JsonValue, json};

use super::critique::{
    self, BEFORE, BETTER, BREAK, BUILD, COMPARED, FORCED, Key, MUST_HAVE, NEEDLESS_NEW,
    NO_DIFFERENCE, NOT_COMPARED, PREVIOUS, RIGHT, RULE, TODAY, Versions, WORSE, WRONG_JOB,
    entry_of, list_of, text_of,
};
use super::emit::{load_milestone_store, optional_plan};
use super::holders::run_dir;
use super::run_look::speaking_for;
use super::schema::PlanStore;
use super::schema_look::{SurfaceAnswer, newest_answer};
use super::surface_brief::{self, users_first};
use super::surface_round::{Round, SurfacePaths};
use crate::capture::{self, Entry};
use crate::cli::{PlanPageArgs, PlanTarget};
use crate::convert::{base64, same_text, telling_words};
use crate::design::passages::says;
use crate::design::{self, looks};
use crate::errors::{ErrorKind, refusal as refuse, tagged_err};
use crate::flow::tracking::runs_root;
use crate::io::{atomic_write, repo_or_cwd_root};
use crate::output::print_json_compact;
use crate::tasks::schema::Store;
use crate::tasks::surfaces::{BY_USER, HOW_NEW, Part, Surface, SurfaceState};
use crate::time::now_toml_datetime;
use crate::ui_capture::{self, CaptureCommand};

const TEMPLATE: &str = include_str!("page.html");
const DIRECTIONS: &str = "directions";
const FINISHED: &str = "finished";
/// The `--kind` vocabulary, shared by validation and the capabilities report.
pub(crate) const PAGE_KINDS: &[&str] = &[DIRECTIONS, FINISHED];
/// More looks than this are folded away.
const LOOKS_SHOWN: usize = 12;
/// Rows of the document's table named when none has the very job.
const CLOSEST_ROWS: usize = 2;
/// What the page calls the two versions of a surface.
const IN_PLACE: &str = "the version in place";
const OTHER: &str = "the other version";
const NONE_AT_THE_PICK: &str = "None was recorded when you took this version.";

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Directions,
    Finished,
}

pub(super) fn run(args: PlanPageArgs) -> Result<()> {
    let PlanPageArgs {
        target: PlanTarget { slug },
        milestone,
        kind: kind_name,
        integrity,
    } = args;
    let kind = match kind_name.as_str() {
        DIRECTIONS => Kind::Directions,
        FINISHED => Kind::Finished,
        other => {
            return Err(refuse(format!(
                "`--kind {other}` is no page: expected {}",
                PAGE_KINDS.join(" or ")
            )));
        }
    };
    let root = repo_or_cwd_root()?;
    let tasks = load_milestone_store(&slug, &milestone, integrity.verify_integrity)?;
    let surfaces: Vec<&Surface> = tasks
        .milestone(&milestone)
        .into_iter()
        .flat_map(|spec| &spec.surfaces)
        .collect();
    if surfaces.is_empty() {
        return Err(refuse(format!(
            "milestone {milestone} holds no surface, so there is no page to write"
        )));
    }
    let page = Page {
        capture: ui_capture::command_or_refusal(&root)?,
        plan: optional_plan(&slug, integrity.verify_integrity)?,
        root,
        slug,
        milestone,
        tasks: &tasks,
    };

    let mut sections = String::new();
    let mut is_any_drawn = false;
    for surface in &surfaces {
        let shown = Shown::new(&page, surface);
        let (body, is_drawn) = match kind {
            Kind::Directions => shown.directions()?,
            Kind::Finished => (shown.finished()?, true),
        };
        is_any_drawn |= is_drawn;
        sections.push_str(&format!(
            "<section id=\"{0}\">\n<h2>{0}</h2>\n<p class=\"job\">{1}</p>\n{body}</section>\n",
            esc(&surface.id),
            esc(&surface.job),
        ));
    }
    if !is_any_drawn {
        return Err(tagged_err(
            ErrorKind::NotFound,
            None,
            format!(
                "no direction of milestone {} has a capture under its surface's round-directions/",
                page.milestone
            ),
        ));
    }

    let path = format!(
        "{}/pages/{}-{kind_name}.html",
        run_dir(&page.slug),
        page.milestone
    );
    runs_root(&page.root)?;
    let html = page.whole(kind, &surfaces, &sections)?;
    let file = page.root.join(&path);
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    }
    atomic_write(&file, html.as_bytes())?;
    let ids: Vec<&str> = surfaces.iter().map(|surface| surface.id.as_str()).collect();
    print_json_compact(&json!({
        "ok": true,
        "kind": kind_name,
        "milestone": page.milestone,
        "path": path,
        "surfaces": ids,
    }))
}

struct Page<'a> {
    root: PathBuf,
    slug: String,
    milestone: String,
    tasks: &'a Store,
    plan: Option<PlanStore>,
    capture: CaptureCommand,
}

impl Page<'_> {
    fn whole(&self, kind: Kind, surfaces: &[&Surface], sections: &str) -> Result<String> {
        let title = match kind {
            Kind::Directions => format!("Directions for milestone {}", self.milestone),
            Kind::Finished => format!("Finished surfaces of milestone {}", self.milestone),
        };
        let mut body = format!(
            "<header>\n<h1>{}</h1>\n<p class=\"quiet\">{}, written <time>{}</time>. Click a \
             picture to see it at its full size, and click again to close it.</p>\n",
            esc(&title),
            esc(&self.slug),
            now_toml_datetime()?,
        );
        if surfaces.len() > 1 {
            body.push_str("<nav>\n");
            for surface in surfaces {
                body.push_str(&format!("<a href=\"#{0}\">{0}</a>\n", esc(&surface.id)));
            }
            body.push_str("</nav>\n");
        }
        body.push_str(&format!("</header>\n<main>\n{sections}</main>"));
        let marks = [("{{title}}", esc(&title)), ("{{body}}", body)];
        Ok(fill(
            TEMPLATE,
            &marks.each_ref().map(|(m, t)| (*m, t.as_str())),
        ))
    }
}

/// `template` with each mark, in the order they stand in it, replaced. What is
/// put in is never searched, so a text holding a mark is left as it is.
fn fill(template: &str, marks: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(template.len());
    let mut rest = template;
    for (mark, text) in marks {
        let (before, after) = rest.split_once(mark).unwrap_or((rest, ""));
        out.push_str(before);
        out.push_str(text);
        rest = after;
    }
    out.push_str(rest);
    out
}

/// One surface as a page shows it.
struct Shown<'a> {
    page: &'a Page<'a>,
    surface: &'a Surface,
    paths: SurfacePaths<'a>,
    /// Each state under its captured name.
    states: Vec<(String, &'a SurfaceState)>,
}

impl<'a> Shown<'a> {
    fn new(page: &'a Page<'a>, surface: &'a Surface) -> Self {
        Self {
            page,
            surface,
            paths: SurfacePaths {
                slug: &page.slug,
                milestone: &page.milestone,
                surface: &surface.id,
            },
            states: surface
                .states
                .iter()
                .map(|state| {
                    let name = page.capture.captured_name(&state.name, &state.theme);
                    (name, state)
                })
                .collect(),
        }
    }

    fn state_names(&self) -> Vec<String> {
        self.states.iter().map(|(name, _)| name.clone()).collect()
    }

    /// The capture at `dir`, `None` when it was never taken.
    fn shots(&self, dir: &str) -> Result<Option<Shots>> {
        let dir = self.page.root.join(dir);
        if !dir.is_dir() {
            return Ok(None);
        }
        let files = capture::files_of(&dir, &self.state_names())?;
        Ok(Some(Shots::of(files)))
    }

    /// The section of the directions page, and whether any direction is drawn.
    fn directions(&self) -> Result<(String, bool)> {
        let mut out = String::from("<h4>What it must keep</h4>\n");
        out.push_str(&self.must_haves());
        out.push_str("<h4>Parts</h4>\n");
        out.push_str(&self.parts());

        let mut candidates = Vec::new();
        for name in critique::directions_drawn(&self.page.root, &self.paths)? {
            if let Some(shots) = self.shots(&self.paths.direction(&name))?
                && !shots.0.is_empty()
            {
                candidates.push((name, shots));
            }
        }
        if candidates.is_empty() {
            out.push_str(&para("No direction is drawn for this surface."));
            return Ok((out, false));
        }
        let round = Round::Directions;
        let critique = critique::critique_of(&self.page.root, &self.paths, round)?;
        let told = Told::new(self, round);
        out.push_str("<h4>The critic's word</h4>\n");
        out.push_str(&match &critique {
            Some(critique) => self.said_of_directions(critique, &candidates, &told),
            None => para("No critic has read these directions."),
        });

        let today = if self.surface.replaces {
            Some(self.shots(&self.paths.direction(TODAY))?)
        } else {
            None
        };
        for (name, state) in &self.states {
            let mut figures = Vec::new();
            if let Some(today) = &today {
                let caption = in_words(TODAY);
                figures.push(match today {
                    None => absent(caption, "Today's screen was not captured."),
                    Some(shots) => {
                        shots.figure(name, caption, "New: today's screen has no such state.")
                    }
                });
            }
            for (direction, shots) in &candidates {
                figures.push(shots.figure(
                    name,
                    direction,
                    "This direction was not captured here.",
                ));
            }
            out.push_str(&state_block(name, state, "", &figures));
            let orders = critique
                .as_ref()
                .and_then(|critique| entry_of(&critique["states"], name))
                .map(|entry| list_of(&entry["orders"]));
            out.push_str(&told.orders(orders.unwrap_or_default()));
        }
        out.push_str(&told.legend());
        Ok((out, true))
    }

    /// What the critic said of each direction, and how it ranks them.
    fn said_of_directions(
        &self,
        critique: &JsonValue,
        candidates: &[(String, Shots)],
        told: &Told,
    ) -> String {
        let mut out = unread(critique);
        let named = std::iter::once(TODAY)
            .filter(|_| self.surface.replaces)
            .chain(candidates.iter().map(|(name, _)| name.as_str()));
        for name in named {
            let Some(entry) = entry_of(&critique["candidates"], name) else {
                if name != TODAY {
                    out.push_str(&para(&format!("{name}: the critic has not read it.")));
                }
                continue;
            };
            out.push_str(&format!(
                "<p class=\"word\"><strong>{}</strong>: {}</p>\n",
                esc(in_words(name)),
                dull_word(entry, "it")
            ));
            let mut said = particulars(entry);
            for blocker in list_of(&entry["blockers"]) {
                said.push(format!(
                    "<span class=\"bad\">Blocks:</span> {}",
                    blocker_line(blocker)
                ));
            }
            for part in list_of(&entry["parts"]) {
                for objection in objections(part) {
                    said.push(format!(
                        "{}: {}",
                        esc(text_of(part, "part")),
                        told.objection(objection, told.round)
                    ));
                }
            }
            out.push_str(&list(&said));
        }
        out.push_str(&told.orders(list_of(&critique["orders"])));
        out
    }

    fn must_haves(&self) -> String {
        if self.surface.must_haves.is_empty() {
            return para("Nothing is proposed.");
        }
        let items: Vec<String> = users_first(&self.surface.must_haves)
            .into_iter()
            .map(|must_have| {
                let by = if must_have.by == BY_USER {
                    ""
                } else {
                    " <span class=\"mark\">proposed by the drafter, not confirmed by you</span>"
                };
                format!("{}{by}", esc(&must_have.text))
            })
            .collect();
        list(&items)
    }

    fn parts(&self) -> String {
        if self.surface.parts.is_empty() {
            return para("No part is chosen.");
        }
        let rows: Vec<Vec<String>> = self
            .surface
            .parts
            .iter()
            .map(|part| {
                let Part {
                    r#use,
                    part,
                    how,
                    why,
                } = part;
                [r#use, part, how, why].map(|cell| esc(cell)).to_vec()
            })
            .collect();
        table(&["For", "Part", "How", "Why"], &rows)
    }

    /// The section of the finished page.
    fn finished(&self) -> Result<String> {
        let mut out = String::new();
        match self.last_answer() {
            Some((SurfaceAnswer::KeepOld, _)) => {
                return Ok(para(
                    "You kept the old screen, so there is nothing to answer here.",
                ));
            }
            Some((SurfaceAnswer::Land, _)) => {
                out.push_str(&para("You landed this surface at an earlier look."));
            }
            Some((SurfaceAnswer::OtherVersion, _)) => {
                out.push_str(&para(
                    "You took this version in place of the other at an earlier look.",
                ));
            }
            Some((SurfaceAnswer::Change, why)) => {
                out.push_str(&para(&format!("You asked for a change: {why}")));
            }
            None => {}
        }

        let dir = self.paths.after_gate();
        let now = self
            .shots(&dir)?
            .filter(|shots| !shots.0.is_empty())
            .ok_or_else(|| {
                tagged_err(
                    ErrorKind::NotFound,
                    Some(self.page.root.join(&dir)),
                    format!(
                        "{dir} holds no capture of surface `{}`: capture it after the gate first",
                        self.surface.id
                    ),
                )
            })?;
        let before = if self.surface.replaces {
            Some(self.shots(&self.paths.before())?)
        } else {
            None
        };

        let root = &self.page.root;
        let versions = Versions::now(root, &self.paths, self.page.plan.as_ref())?;
        let rival = match &versions {
            Some(versions) => self.rival(versions)?,
            None => None,
        };
        let judged = versions.and_then(|versions| versions.judged);
        let round = judged.as_ref().map(|(round, _)| *round);
        let critique = judged.as_ref().map(|(_, critique)| critique);
        let mut told = Told::new(self, round.unwrap_or(Round::First));
        if let Some(rival) = &rival {
            told.tell_apart(rival.landed);
        }
        let in_place = rival.as_ref().map(|_| IN_PLACE);
        let measured = capture::measure(
            root,
            &capture::Asked {
                dir: PathBuf::from(&dir),
                states: self.state_names(),
                must_fit: Vec::new(),
                against: round.map(|round| PathBuf::from(self.paths.round(round))),
            },
        )?;
        let same = measured.unchanged.unwrap_or_default();
        let is_changed = |state: &String| !same.contains(state);

        if let Some(rival) = &rival {
            out.push_str(&rival.preference());
        }
        out.push_str(&match (round, critique) {
            (Some(round), Some(critique)) => {
                told.round_of(critique, round);
                let changed: Vec<String> =
                    self.state_names().into_iter().filter(is_changed).collect();
                critic_word(round, critique, &changed, in_place)
            }
            _ => "<p class=\"word\">No critic has read this surface.</p>\n".to_string(),
        });
        if let Some(rival) = &rival {
            out.push_str(&critic_word(rival.round, &rival.critique, &[], Some(OTHER)));
        }
        let unread_breaks: Vec<&Entry> = measured
            .breaks
            .iter()
            .filter(|entry| is_changed(&entry.state))
            .collect();
        out.push_str(&blocks(critique, &unread_breaks, in_place));

        for (name, state) in &self.states {
            let mut figures = Vec::new();
            if let Some(before) = &before {
                let caption = in_words(BEFORE);
                figures.push(match before {
                    None => absent(caption, "The old screen was not captured."),
                    Some(shots) => {
                        shots.figure(name, caption, "New: the old screen had no such state.")
                    }
                });
            }
            let caption = in_place.unwrap_or("Finished");
            figures.push(now.figure(name, caption, "Not captured after the gate."));
            // Only round 2 compares the two versions, so its reasons are the
            // ones to choose by, whichever version is in place.
            let (word, reasons) = match &rival {
                Some(rival) => {
                    figures.push(rival.shots.figure(
                        name,
                        OTHER,
                        "This version was not captured here.",
                    ));
                    let word = rival.state_word(critique, name);
                    (word, Some((Round::Second, &rival.second)))
                }
                None => {
                    let word = critique.map_or("", |critique| state_word(critique, name, round));
                    (word.to_string(), round.zip(critique))
                }
            };
            out.push_str(&state_block(name, state, &word, &figures));
            if let Some((round, critique)) = reasons
                && let Some(entry) = entry_of(&critique["states"], name)
            {
                out.push_str(&told.whys(entry, round));
            }
        }

        let noted = self.noted();
        out.push_str(&heading("Where the builder left the direction", in_place));
        out.push_str(&if !noted.is_recorded {
            para("No note of the builder is recorded, so its departures and new patterns are not known.")
        } else if noted.departures.is_empty() {
            para(if noted.is_picked {
                NONE_AT_THE_PICK
            } else {
                "The builder names nothing."
            })
        } else {
            let items: Vec<String> = noted.departures.iter().map(Departure::line).collect();
            list(&items)
        });
        out.push_str(&self.new_parts(&noted, in_place));
        if let Some((round, critique)) = round.zip(critique) {
            out.push_str(&wrong_parts(
                critique,
                round,
                Some(&noted),
                in_place,
                &mut told,
            ));
            out.push_str(&remarks(critique, in_place));
        }
        if let Some(rival) = &rival {
            // What the builder's note answers for is the version in place.
            out.push_str(&wrong_parts(
                &rival.critique,
                rival.round,
                None,
                Some(OTHER),
                &mut told,
            ));
            out.push_str(&remarks(&rival.critique, Some(OTHER)));
        }
        out.push_str(&self.looks(in_place));
        out.push_str(&told.legend());
        Ok(out)
    }

    /// The version the user may take in place of the one that landed.
    fn rival(&self, versions: &Versions) -> Result<Option<Rival>> {
        let Some(round) = versions.other else {
            return Ok(None);
        };
        let read = |round| critique::critique_of(&self.page.root, &self.paths, round);
        let (Some(critique), Some(second)) = (read(round)?, read(Round::Second)?) else {
            return Ok(None);
        };
        let shots = self.shots(&self.paths.round(round))?;
        Ok(Some(Rival {
            landed: versions.landed,
            round,
            critique,
            second,
            shots: shots.unwrap_or_else(|| Shots(BTreeMap::new())),
        }))
    }

    /// The user's newest answer on the surface, with their words.
    fn last_answer(&self) -> Option<(SurfaceAnswer, &str)> {
        let looks = &self.page.plan.as_ref()?.looks;
        let (look, surface) = newest_answer(looks, &self.page.milestone, &self.surface.id)?;
        Some((surface.answer, look.why.as_str()))
    }

    /// What is recorded of the version in place: by the look that picked it,
    /// when one did, and by the builders whose notes speak for it.
    fn noted(&self) -> Noted<'_> {
        let Some(plan) = &self.page.plan else {
            return Noted::default();
        };
        let (milestone, surface) = (&self.page.milestone, &self.surface.id);
        let (picked, attempts) = speaking_for(plan, self.page.tasks, milestone, surface);
        let mut noted = Noted {
            is_recorded: picked.is_some() || !attempts.is_empty(),
            is_picked: picked.is_some(),
            ..Noted::default()
        };
        if let Some(picked) = picked {
            noted.departures.extend(
                picked
                    .departures
                    .iter()
                    .map(|what| Departure { what, why: "" }),
            );
            let named = picked.new_patterns.iter();
            noted.new_patterns.extend(
                named.map(|pattern| (pattern.as_str(), "named when you took this version")),
            );
        }
        for attempt in attempts {
            noted
                .departures
                .extend(attempt.deviations.iter().map(|deviation| Departure {
                    what: &deviation.what,
                    why: &deviation.why,
                }));
            let named = attempt.new_patterns.iter();
            noted
                .new_patterns
                .extend(named.map(|pattern| (pattern.as_str(), "named in the builder's note")));
        }
        noted
    }

    /// The parts and patterns made for the surface, each beside what the design
    /// document has for the same job.
    fn new_parts(&self, noted: &Noted, of: Option<&str>) -> String {
        let mut made: Vec<(&str, &str, &str)> = self
            .surface
            .parts
            .iter()
            .filter(|part| part.how == HOW_NEW)
            .map(|part| (part.part.as_str(), part.r#use.as_str(), part.why.as_str()))
            .collect();
        for (pattern, source) in &noted.new_patterns {
            if !made.iter().any(|(name, ..)| says(pattern, name)) {
                made.push((pattern, "", source));
            }
        }
        let mut out = heading("New parts and patterns", of);
        if made.is_empty() {
            out.push_str(&para("None."));
            return out;
        }
        let documented = self.documented_parts();
        let rows: Vec<Vec<String>> = made
            .into_iter()
            .map(|(name, job, why)| {
                let asked = if job.is_empty() { name } else { job };
                let beside = match &documented {
                    Ok(rows) => beside(rows, asked),
                    Err(reason) => esc(reason),
                };
                vec![esc(name), esc(job), esc(why), beside]
            })
            .collect();
        out.push_str(&table(
            &["New", "For", "Why", "What the design document has for it"],
            &rows,
        ));
        out
    }

    /// The rows of the document's table of parts, or why there are none.
    fn documented_parts(&self) -> std::result::Result<Vec<JsonValue>, String> {
        let unreadable = |e: anyhow::Error| format!("The design document could not be read: {e}");
        let held = surface_brief::held_to(&self.page.root, self.surface)
            .map_err(unreadable)?
            .ok_or("The project declares no design document.")?;
        let parts = surface_brief::shared_parts(&held.part_tables).map_err(unreadable)?;
        let rows = list_of(&parts["rows"]);
        if rows.is_empty() {
            return Err("The design document has no table of parts.".to_string());
        }
        Ok(rows.to_vec())
    }

    /// The looks in the surface's files that no token and no shared part holds.
    fn looks(&self, of: Option<&str>) -> String {
        let mut out = heading("Looks written outside the tokens", of);
        // With no path the search would read the whole project.
        if self.surface.paths.is_empty() {
            out.push_str(&para(
                "Not searched: the surface's record names no file it is built from.",
            ));
            return out;
        }
        let report = design::load(&self.page.root).and_then(|home| {
            home.map(|home| looks::report(&self.page.root, &home, &self.surface.paths))
                .transpose()
        });
        let report = match report {
            Ok(Some(report)) => report,
            Ok(None) => {
                out.push_str(&para(
                    "Not searched: the project declares no design document.",
                ));
                return out;
            }
            Err(e) => {
                out.push_str(&para(&format!("Not searched: {e}")));
                return out;
            }
        };
        let found: Vec<String> = list_of(&report["looks"])
            .iter()
            .map(|look| {
                format!(
                    "<code>{}:{}</code> <code>{}</code>",
                    esc(text_of(look, "path")),
                    look["line"],
                    esc(text_of(look, "text"))
                )
            })
            .collect();
        out.push_str(&if found.is_empty() {
            para("None found.")
        } else if found.len() > LOOKS_SHOWN {
            format!(
                "<details><summary>{} found</summary>\n{}</details>\n",
                found.len(),
                list(&found)
            )
        } else {
            list(&found)
        });
        let mut not_read: Vec<String> = report["not_read"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(ending, count)| match count.as_u64() {
                Some(1) => format!("1 file ending in {ending}"),
                _ => format!("{count} files ending in {ending}"),
            })
            .collect();
        not_read.extend(
            list_of(&report["warnings"])
                .iter()
                .filter_map(JsonValue::as_str)
                .map(str::to_string),
        );
        if !not_read.is_empty() {
            let line = format!("Could not be read for looks: {}.", not_read.join("; "));
            out.push_str(&format!("<p class=\"quiet\">{}</p>\n", esc(&line)));
        }
        out
    }
}

/// The version of a surface that did not land, which the user may take.
struct Rival {
    /// The round of the version in place, the other of rounds 1 and 2.
    landed: Round,
    round: Round,
    critique: JsonValue,
    /// Round 2's critique, the one that compares the two.
    second: JsonValue,
    shots: Shots,
}

impl Rival {
    /// Which version the critic prefers, as the user can tell them apart.
    fn preference(&self) -> String {
        let has_reasons = list_of(&self.second["states"])
            .iter()
            .any(|entry| entry["carried"].is_null() && !list_of(&entry["why"]).is_empty());
        let reasons = if has_reasons {
            ", for the reasons beside each state"
        } else {
            ""
        };
        let said = match self.preferred(&self.second) {
            Compared::Prefers(version) => format!("The critic prefers {version}{reasons}"),
            Compared::NoDifference => {
                "The critic sees no clear difference between the two versions".to_string()
            }
            Compared::Never => "The critic did not compare the two versions".to_string(),
        };
        format!("<p class=\"word\">{said}, and which one lands is your choice.</p>\n")
    }

    /// `told` is round 2's critique or its entry for a state.
    fn preferred(&self, told: &JsonValue) -> Compared {
        match told["against"].as_str() {
            Some(BETTER) => Compared::Prefers(version_name(Round::Second, self.landed)),
            Some(WORSE) => Compared::Prefers(version_name(Round::First, self.landed)),
            Some(_) => Compared::NoDifference,
            None => Compared::Never,
        }
    }

    /// How the two versions stand in `state`, and which is worse there than the
    /// old screen. `landed` is the critique of the version in place.
    fn state_word(&self, landed: Option<&JsonValue>, state: &str) -> String {
        let compared = entry_of(&self.second["states"], state)
            .map_or(Compared::Never, |entry| self.preferred(entry));
        let mut sentences = vec![if names_state(&self.second["unchanged"], state) {
            "The two versions were the same here when the critic read them.".to_string()
        } else {
            match compared {
                Compared::Prefers(version) => format!("The critic prefers {version} here."),
                Compared::NoDifference => "The critic sees no clear difference here.".to_string(),
                Compared::Never => "The critic did not compare the two versions here.".to_string(),
            }
        }];
        for (critique, version) in [(landed, IN_PLACE), (Some(&self.critique), OTHER)] {
            if critique.is_some_and(|critique| names_state(&critique["worse_states"], state)) {
                sentences.push(format!(
                    "<span class=\"bad\">Worse than before in {version}.</span>"
                ));
            }
        }
        sentences.join(" ")
    }
}

/// What round 2 says of the two versions.
enum Compared {
    Prefers(&'static str),
    NoDifference,
    Never,
}

/// What the user is told `round`, the first or second build, is.
fn version_name(round: Round, landed: Round) -> &'static str {
    if round == landed { IN_PLACE } else { OTHER }
}

fn names_state(states: &JsonValue, state: &str) -> bool {
    list_of(states).iter().any(|named| named == state)
}

/// What is recorded of a version beside its pictures.
#[derive(Default)]
struct Noted<'a> {
    is_recorded: bool,
    /// The user took the version in place of the one that had landed.
    is_picked: bool,
    departures: Vec<Departure<'a>>,
    /// Each with where it was named.
    new_patterns: Vec<(&'a str, &'static str)>,
}

struct Departure<'a> {
    what: &'a str,
    why: &'a str,
}

impl Departure<'_> {
    fn line(&self) -> String {
        joined_by(": ", &[self.what, self.why])
    }
}

/// What the critic wrote, with the pictures its letters stood for. A critic is
/// shown candidates by letter alone and may call them so in its own words.
struct Told<'a> {
    shown: &'a Shown<'a>,
    round: Round,
    /// The other rounds a word comes from.
    others: BTreeSet<String>,
    /// The version in place, where the page shows two.
    landed: Option<Round>,
}

impl<'a> Told<'a> {
    fn new(shown: &'a Shown<'a>, round: Round) -> Self {
        Self {
            shown,
            round,
            others: BTreeSet::new(),
            landed: None,
        }
    }

    /// Calls the first two builds by what the page calls them, and covers the
    /// words of both.
    fn tell_apart(&mut self, landed: Round) {
        self.landed = Some(landed);
        for round in [Round::First, Round::Second] {
            self.cover(round);
        }
    }

    fn cover(&mut self, round: Round) {
        if round != self.round {
            self.others.insert(round.to_string());
        }
    }

    /// What the page calls the candidate `name` of `round`.
    fn called<'n>(&self, name: &'n str, round: Round) -> &'n str {
        let Some(landed) = self.landed else {
            return in_words(name);
        };
        match (round, name) {
            (Round::First | Round::Second, BUILD) => version_name(round, landed),
            (Round::Second, PREVIOUS) => version_name(Round::First, landed),
            (Round::After(_), BUILD) => IN_PLACE,
            (Round::After(_), PREVIOUS) => "an earlier capture of the version in place",
            _ => in_words(name),
        }
    }

    fn key(&self, round: Round) -> Option<Key> {
        let path = self.shown.page.root.join(self.shown.paths.key(round));
        Key::load(&path).ok().flatten()
    }

    /// The round `entry` of the critique of `round` was first said in, which the
    /// legend then covers.
    fn round_of(&mut self, entry: &JsonValue, round: Round) -> Round {
        let carried = entry["carried"].as_str().and_then(Round::parse);
        let round = carried.unwrap_or(round);
        self.cover(round);
        round
    }

    /// Why each reading ranks a state as it does. The critique holds the words
    /// of the readings that compare, in their order, and leaves out an empty
    /// one, so a reading is named only when none is missing.
    fn whys(&mut self, entry: &JsonValue, round: Round) -> String {
        let whys: Vec<&str> = list_of(&entry["why"])
            .iter()
            .filter_map(JsonValue::as_str)
            .collect();
        if whys.is_empty() {
            return String::new();
        }
        let round = self.round_of(entry, round);
        let numbers: Vec<u32> = self
            .key(round)
            .iter()
            .flat_map(|key| &key.readings)
            .filter(|reading| !reading.new_states)
            .map(|reading| reading.number)
            .collect();
        let items: Vec<String> = whys
            .iter()
            .enumerate()
            .map(|(at, why)| {
                if numbers.len() == whys.len() {
                    format!("{}: {}", reading_name(round, numbers[at]), esc(why))
                } else {
                    esc(why)
                }
            })
            .collect();
        list(&items)
    }

    /// Each reading's order of preference, best first.
    fn orders(&self, orders: &[JsonValue]) -> String {
        let items: Vec<String> = orders
            .iter()
            .map(|told| {
                let names: Vec<&str> = list_of(&told["order"])
                    .iter()
                    .filter_map(JsonValue::as_str)
                    .map(in_words)
                    .collect();
                let order = if told["better"].is_null() {
                    "no clear difference".to_string()
                } else {
                    format!("best first, {}", names.join(", "))
                };
                let said = joined_by(". ", &[&order, text_of(told, "why")]);
                format!("{}: {said}", reading_of(told, self.round))
            })
            .collect();
        list(&items)
    }

    /// One reading's objection to a part, made in `round`.
    fn objection(&self, said: &JsonValue, round: Round) -> String {
        let verdict = match text_of(said, "verdict") {
            FORCED => "forced into a use it does not fit",
            NEEDLESS_NEW => "new where a shared part would do",
            WRONG_JOB => "in the wrong job",
            other => other,
        };
        let mut out = format!("<span class=\"mark\">{}</span>", esc(verdict));
        let instead = text_of(said, "instead");
        if !instead.is_empty() {
            out.push_str(&format!(
                ", where it would use <strong>{}</strong>",
                esc(instead)
            ));
        }
        let why = text_of(said, "why");
        if !why.is_empty() {
            out.push_str(&format!(". {}: {}", reading_of(said, round), esc(why)));
        } else if round != self.round {
            out.push_str(&format!(". {}", reading_of(said, round)));
        }
        out
    }

    /// Which candidate each letter was, reading by reading.
    fn legend(&self) -> String {
        let others = self.others.iter().filter_map(|name| Round::parse(name));
        let mut lines = Vec::new();
        for round in std::iter::once(self.round).chain(others) {
            let Some(key) = self.key(round) else {
                continue;
            };
            for reading in &key.readings {
                let letters: Vec<String> = reading
                    .letters
                    .iter()
                    .map(|(letter, name)| format!("{letter} was {}", self.called(name, round)))
                    .collect();
                lines.push(format!(
                    "{}: {}",
                    reading_name(round, reading.number),
                    esc(&letters.join(", "))
                ));
            }
        }
        if lines.is_empty() {
            return String::new();
        }
        format!(
            "<details class=\"quiet\"><summary>What the critic's letters stand for</summary>\n\
             {}</details>\n",
            list(&lines)
        )
    }
}

/// The name of the reading of `round` that `said` came from.
fn reading_of(said: &JsonValue, round: Round) -> String {
    let number = said["reading"].as_u64().unwrap_or_default();
    reading_name(round, u32::try_from(number).unwrap_or_default())
}

fn reading_name(round: Round, number: u32) -> String {
    match round {
        Round::Directions => format!("Reading {number}"),
        _ => format!("Round {round}, reading {number}"),
    }
}

/// A candidate's name as the user would say it. A direction goes by its own.
fn in_words(name: &str) -> &str {
    match name {
        BUILD => "the build",
        PREVIOUS => "the build before it",
        BEFORE => "the old screen",
        TODAY => "today's screen",
        other => other,
    }
}

/// The critic's word on the whole surface, or on the one of two versions called
/// `version`. `changed` names the states whose picture it never saw.
fn critic_word(
    round: Round,
    critique: &JsonValue,
    changed: &[String],
    version: Option<&str>,
) -> String {
    let mut sentences = vec![dull_word(critique, version.unwrap_or("this surface"))];
    sentences.extend(judged_in_part(critique));
    let rival = match round {
        Round::First => "the old screen",
        Round::Second => "the builder's first version",
        Round::Change(_) => "the version you saw last",
        Round::After(_) => "the builder's own last capture",
        Round::Directions => "the other directions",
    };
    // Of two versions shown, the page says ahead which one is preferred.
    let is_told = version.is_some() && round == Round::Second;
    match critique["against"].as_str().filter(|_| !is_told) {
        Some(BETTER) => sentences.push(format!("It is better than {rival}.")),
        Some(WORSE) => sentences.push(format!(
            "<span class=\"bad\">It is worse than {rival}.</span>"
        )),
        Some(_) => sentences.push(format!("There is no clear difference from {rival}.")),
        None => {}
    }
    // In round 1 the comparison above is the one with the old screen.
    let prefers_old = round != Round::First && critique["against_old"] == WORSE;
    if prefers_old {
        let than = version.map_or(String::new(), |version| format!(" than {version}"));
        sentences.push(format!(
            "<span class=\"bad\">The critic would rather have the old screen{than}.</span>"
        ));
    }
    let worse: Vec<&str> = list_of(&critique["worse_states"])
        .iter()
        .filter_map(JsonValue::as_str)
        .collect();
    if !worse.is_empty() {
        sentences.push(format!(
            "<span class=\"bad\">Worse than before in {}.</span>",
            esc(&worse.join(", "))
        ));
    } else if critique["old_screen"] == COMPARED {
        if !prefers_old && !critique["worse_states"].is_null() {
            sentences.push("No state is clearly worse than before.".to_string());
        }
    } else if critique["old_screen"] == NOT_COMPARED {
        sentences
            .push("It was not compared with the old screen, which was not captured.".to_string());
    }
    let mut out = format!("<p class=\"word\">{}</p>\n", sentences.join(" "));
    out.push_str(&list(&particulars(critique)));
    out.push_str(&unread(critique));
    if !changed.is_empty() {
        out.push_str(&format!(
            "<p class=\"bad\">Changed since the critic read it: {}. Its word may not fit \
             there.</p>\n",
            esc(&changed.join(", "))
        ));
    }
    out
}

fn dull_word(entry: &JsonValue, what: &str) -> String {
    match entry["dull"].as_bool() {
        Some(true) => format!("<span class=\"bad\">The critic calls {what} dull.</span>"),
        Some(false) => format!("The critic does not call {what} dull."),
        None => format!("The critic did not judge the whole of {what}."),
    }
}

/// Which states the word on the whole goes by, where one the old screen had too
/// was left out because it had not changed.
fn judged_in_part(critique: &JsonValue) -> Option<String> {
    let judged_on = &critique["judged_on"];
    let is_left_out = |entry: &JsonValue| {
        entry["new"] != json!(true) && !names_state(judged_on, text_of(entry, "name"))
    };
    let names: Vec<&str> = list_of(judged_on)
        .iter()
        .filter_map(JsonValue::as_str)
        .collect();
    let is_partial = !names.is_empty() && list_of(&critique["states"]).iter().any(is_left_out);
    is_partial.then(|| {
        format!(
            "That was judged on {} alone, without the states that had not changed.",
            esc(&names.join(", "))
        )
    })
}

/// What is particular to a candidate and what would make it bolder.
fn particulars(entry: &JsonValue) -> Vec<String> {
    let mut out = Vec::new();
    for (key, label) in [
        ("particular", "Particular to it"),
        ("bolder", "To make it bolder"),
    ] {
        for said in list_of(&entry[key]).iter().filter_map(JsonValue::as_str) {
            if said != critique::NONE {
                out.push(format!("{label}: {}", esc(said)));
            }
        }
    }
    out
}

fn unread(critique: &JsonValue) -> String {
    match list_of(&critique["unread"]).len() {
        0 => String::new(),
        1 => para("One reading of the critic could not be read and is not counted here."),
        n => para(&format!(
            "{n} readings of the critic could not be read and are not counted here."
        )),
    }
}

/// What still blocks: what the critique lists, and each break measured in a
/// picture no critic has seen. `version` is whose they are, where there are two.
fn blocks(critique: Option<&JsonValue>, unread_breaks: &[&Entry], version: Option<&str>) -> String {
    let mut items: Vec<String> = critique
        .into_iter()
        .flat_map(|critique| list_of(&critique["blockers"]))
        .map(blocker_line)
        .collect();
    for entry in unread_breaks {
        let place = critique::place_of(entry);
        let detail = esc(&critique::detail_of(entry));
        let item = blocker_text(&entry.state, BREAK, &place, &detail);
        if !items.contains(&item) {
            items.push(item);
        }
    }
    // Nothing blocks the other of two versions, or it would not be shown.
    let mut out = heading("What still blocks", version.filter(|_| !items.is_empty()));
    out.push_str(&if !items.is_empty() {
        format!("<div class=\"blocks\">{}</div>\n", list(&items))
    } else if critique.is_some() {
        para("Nothing.")
    } else {
        para("No break is measured. Rules and must-haves are not judged without a critic.")
    });
    out
}

fn blocker_line(blocker: &JsonValue) -> String {
    let [state, kind, evidence, detail] =
        ["state", "kind", "evidence", "detail"].map(|key| text_of(blocker, key));
    blocker_text(state, kind, evidence, &esc(detail))
}

/// `detail` is markup already.
fn blocker_text(state: &str, kind: &str, evidence: &str, detail: &str) -> String {
    let (what, evidence) = match kind {
        RULE => (
            "a rule of the design document",
            format!("“{}”", esc(evidence)),
        ),
        MUST_HAVE => ("a must-have of yours", format!("“{}”", esc(evidence))),
        _ => (
            "a measured break",
            format!("<code>{}</code>", esc(evidence)),
        ),
    };
    let detail = if detail.is_empty() {
        String::new()
    } else {
        format!(": {detail}")
    };
    format!(
        "<strong>{}</strong>: {what}, {evidence}{detail}",
        esc(state)
    )
}

/// How the state stands against the old screen. A comparison with an earlier
/// build, which the user never saw, is left out.
fn state_word(critique: &JsonValue, state: &str, round: Option<Round>) -> &'static str {
    if names_state(&critique["worse_states"], state) {
        return "<span class=\"bad\">Worse than before</span>";
    }
    let entry = entry_of(&critique["states"], state);
    let is_against_old = round == Some(Round::First);
    match entry.and_then(|entry| entry["against"].as_str()) {
        Some(BETTER) if is_against_old => "Better than before",
        Some(NO_DIFFERENCE) if is_against_old => "No clear difference from before",
        _ => "",
    }
}

fn remarks(critique: &JsonValue, version: Option<&str>) -> String {
    let remarks: Vec<String> = list_of(&critique["remarks"])
        .iter()
        .map(|remark| {
            let (text, change) = (text_of(remark, "text"), text_of(remark, "change"));
            joined_by(": ", &[text, change])
        })
        .collect();
    if remarks.is_empty() {
        return String::new();
    }
    let mut out = heading("Remarks of the critic, which block nothing", version);
    out.push_str(&list(&remarks));
    out
}

/// The parts the critique of `round` calls other than right, each with what
/// `noted` says of it, or without an answer where nothing is noted of `version`.
fn wrong_parts(
    critique: &JsonValue,
    round: Round,
    noted: Option<&Noted>,
    version: Option<&str>,
    told: &mut Told,
) -> String {
    let mut rows = Vec::new();
    for part in list_of(&critique["parts"]) {
        let name = text_of(part, "part");
        let objections = objections(part);
        if objections.is_empty() {
            continue;
        }
        let round = told.round_of(part, round);
        let mut said: Vec<String> = objections
            .into_iter()
            .map(|objection| told.objection(objection, round))
            .collect();
        if part["wrong"] != json!(true) {
            said.push("Not every reading says so.".to_string());
        }
        let mut row = vec![esc(name), said.join("<br>")];
        if let Some(noted) = noted {
            let answers: Vec<String> = noted
                .departures
                .iter()
                .filter(|d| says(d.what, name) || says(d.why, name))
                .map(Departure::line)
                .collect();
            row.push(if !answers.is_empty() {
                answers.join("<br>")
            } else if noted.is_picked {
                NONE_AT_THE_PICK.to_string()
            } else {
                "The builder's note gives none.".to_string()
            });
        }
        rows.push(row);
    }
    if rows.is_empty() {
        return String::new();
    }
    let heads = ["Part", "The critic", "The builder's answer"];
    let shown = if noted.is_some() { 3 } else { 2 };
    let mut out = heading("Parts the critic calls other than right", version);
    out.push_str(&table(&heads[..shown], &rows));
    out
}

/// What the readings say of a part, but for those that call it right.
fn objections(part: &JsonValue) -> Vec<&JsonValue> {
    list_of(&part["said"])
        .iter()
        .filter(|said| said["verdict"] != RIGHT)
        .collect()
}

/// The rows of the document's table for `job`: the one that names it, else the
/// closest by the words they share, which are said to be only that.
fn beside(rows: &[JsonValue], job: &str) -> String {
    let show = |row: &JsonValue| {
        let parts: Vec<String> = list_of(&row["parts"])
            .iter()
            .filter_map(JsonValue::as_str)
            .map(|part| format!("<strong>{}</strong>", esc(part)))
            .collect();
        let parts = if parts.is_empty() {
            "no part".to_string()
        } else {
            parts.join(", ")
        };
        format!("{parts}, for “{}”", esc(text_of(row, "job")))
    };
    if let Some(row) = rows.iter().find(|row| same_text(text_of(row, "job"), job)) {
        return show(row);
    }
    let asked = telling_words(job);
    let shared = |row: &JsonValue| {
        telling_words(text_of(row, "job"))
            .intersection(&asked)
            .count()
    };
    let most = rows.iter().map(shared).max().unwrap_or_default();
    if most == 0 {
        return "No row is for this job.".to_string();
    }
    let closest: Vec<String> = rows
        .iter()
        .filter(|row| shared(row) == most)
        .take(CLOSEST_ROWS)
        .map(show)
        .collect();
    format!(
        "No row names this very job. Closest: {}",
        closest.join("; ")
    )
}

/// A capture's pictures and grids as markup, by state.
struct Shots(BTreeMap<String, Vec<Shot>>);

enum Shot {
    /// Its bytes in base64.
    Picture(String),
    Grid(String),
}

impl Shots {
    fn of(files: Vec<(String, Vec<u8>)>) -> Self {
        let mut shots: BTreeMap<String, Vec<Shot>> = BTreeMap::new();
        for (file, bytes) in files {
            let (state, shot) = if let Some(state) = file.strip_suffix(".png") {
                (state, Shot::Picture(base64(&bytes)))
            } else if let Some(state) = file.strip_suffix(".txt") {
                let text = String::from_utf8_lossy(&bytes).into_owned();
                (state, Shot::Grid(text))
            } else {
                continue;
            };
            shots.entry(state.to_string()).or_default().push(shot);
        }
        Self(shots)
    }

    /// `missing` stands where the capture holds nothing of the state.
    fn figure(&self, state: &str, caption: &str, missing: &str) -> Figure {
        let Some(shots) = self.0.get(state) else {
            return absent(caption, missing);
        };
        let mut html = String::new();
        for shot in shots {
            match shot {
                Shot::Picture(data) => html.push_str(&format!(
                    "<button class=\"shot\" type=\"button\"><img \
                     src=\"data:image/png;base64,{data}\" alt=\"{}, {}\"></button>",
                    esc(state),
                    esc(caption)
                )),
                // HTML drops a line break that opens a <pre>.
                Shot::Grid(text) => {
                    html.push_str(&format!("<pre>\n{}</pre>", esc(text.trim_end())));
                }
            }
        }
        Figure {
            html: captioned(caption, &html),
            is_grid: shots.iter().any(|shot| matches!(shot, Shot::Grid(_))),
        }
    }
}

struct Figure {
    html: String,
    is_grid: bool,
}

fn absent(caption: &str, why: &str) -> Figure {
    Figure {
        html: captioned(caption, &format!("<p class=\"absent\">{}</p>", esc(why))),
        is_grid: false,
    }
}

fn captioned(caption: &str, html: &str) -> String {
    let mut letters = esc(caption).into_bytes();
    if let Some(first) = letters.first_mut() {
        first.make_ascii_uppercase();
    }
    format!(
        "<figure><figcaption>{}</figcaption>{html}</figure>\n",
        String::from_utf8_lossy(&letters)
    )
}

/// `word` is markup.
fn state_block(name: &str, state: &SurfaceState, word: &str, figures: &[Figure]) -> String {
    let about: Vec<&str> = [&state.shows, &state.size, &state.theme]
        .into_iter()
        .map(String::as_str)
        .filter(|text| !text.is_empty())
        .collect();
    let word = if word.is_empty() {
        String::new()
    } else {
        format!("<p>{word}</p>\n")
    };
    let grids = if figures.iter().any(|figure| figure.is_grid) {
        " grids"
    } else {
        ""
    };
    let shown: String = figures.iter().map(|figure| figure.html.as_str()).collect();
    format!(
        "<div class=\"state\">\n<h3>{} <small>{}</small></h3>\n{word}<div class=\"side{grids}\" \
         style=\"--across: {}\">\n{shown}</div>\n</div>\n",
        esc(name),
        esc(&about.join(", ")),
        figures.len()
    )
}

/// `version` is the one of two versions that what follows tells of.
fn heading(text: &str, version: Option<&str>) -> String {
    let of = version.map_or(String::new(), |version| format!(": {version}"));
    format!("<h4>{}</h4>\n", esc(&format!("{text}{of}")))
}

/// A paragraph of plain text.
fn para(text: &str) -> String {
    format!("<p>{}</p>\n", esc(text))
}

/// A list of `items`, each markup, and nothing at all for none.
fn list(items: &[String]) -> String {
    if items.is_empty() {
        return String::new();
    }
    let items: String = items
        .iter()
        .map(|item| format!("<li>{item}</li>\n"))
        .collect();
    format!("<ul>\n{items}</ul>\n")
}

/// `rows` are markup.
fn table(heads: &[&str], rows: &[Vec<String>]) -> String {
    let heads: String = heads
        .iter()
        .map(|head| format!("<th>{}</th>", esc(head)))
        .collect();
    let rows: String = rows
        .iter()
        .map(|cells| {
            let cells: String = cells
                .iter()
                .map(|cell| format!("<td>{cell}</td>"))
                .collect();
            format!("<tr>{cells}</tr>\n")
        })
        .collect();
    format!("<div class=\"table\"><table>\n<tr>{heads}</tr>\n{rows}</table></div>\n")
}

/// The texts that say something, escaped, with `mark` between them. A full stop
/// that ends one is not doubled.
fn joined_by(mark: &str, texts: &[&str]) -> String {
    let texts: Vec<String> = texts
        .iter()
        .map(|text| text.trim())
        .filter(|text| !text.is_empty())
        .map(|text| esc(text.strip_suffix('.').unwrap_or(text)))
        .collect();
    texts.join(mark)
}

/// `text` as it can stand in an element or a quoted attribute.
fn esc(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            c => out.push(c),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mark_inside_a_text_is_left_as_it_is() {
        let marks = [("{{title}}", "a {{body}} title"), ("{{body}}", "b")];
        assert_eq!(fill("<{{title}}|{{body}}>", &marks), "<a {{body}} title|b>");
        for mark in ["{{title}}", "{{body}}"] {
            assert_eq!(TEMPLATE.matches(mark).count(), 1, "{mark}");
        }
    }

    #[test]
    fn a_part_is_named_by_a_whole_word() {
        assert!(says("kept the card: rows would hide the covers", "Card"));
        assert!(says("Card", "Card"));
        assert!(says("a `BookCard` for each", "BookCard"));
        assert!(!says("the cardinal rule", "Card"));
        assert!(!says("anything", ""));
    }

    #[test]
    fn a_job_no_row_names_gets_the_closest_and_says_so() {
        let rows = [
            json!({"job": "show many like things", "parts": ["Table"]}),
            json!({"job": "choose one of a few filters", "parts": ["SegmentedControl"]}),
        ];
        let exact = beside(&rows, "Choose one of a  few filters");
        assert!(exact.starts_with("<strong>SegmentedControl"), "{exact}");
        let close = beside(&rows, "browse many things by their cover");
        assert!(close.starts_with("No row names"), "{close}");
        assert!(close.contains("Table"), "{close}");
        assert!(!beside(&rows, "draw a map").contains("strong"));
    }
}
