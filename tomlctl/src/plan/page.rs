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
    self, BEFORE, BREAK, BUILD, Key, MUST_HAVE, PREVIOUS, RIGHT, RULE, TODAY, entry_of,
};
use super::emit::{load_milestone_store, optional_plan};
use super::milestone::refuse;
use super::run_look::attempts_building;
use super::schema::{Attempt, Deviation, PlanStore};
use super::schema_look::{SurfaceAnswer, newest_answer};
use super::surface_brief::{self, users_first};
use super::surface_round::{Round, SurfacePaths};
use crate::capture::{self, Entry};
use crate::cli::{CaptureCheckArgs, PlanPageArgs, PlanTarget};
use crate::convert::same_text;
use crate::design::passages::says;
use crate::design::{self, looks};
use crate::errors::{ErrorKind, tagged_err};
use crate::flow::tracking::runs_root;
use crate::io::{atomic_write, repo_or_cwd_root};
use crate::layout::IMPLEMENT_RUNS_DIR;
use crate::output::print_json_compact;
use crate::tasks::schema::Store;
use crate::tasks::surfaces::{BY_USER, HOW_NEW, Part, Surface, SurfaceState};
use crate::time::now_toml_datetime;
use crate::ui_capture::{self, CaptureCommand};

const TEMPLATE: &str = include_str!("page.html");
const KINDS: [(&str, Kind); 2] = [
    ("directions", Kind::Directions),
    ("finished", Kind::Finished),
];
/// More looks than this are folded away.
const LOOKS_SHOWN: usize = 12;
/// Rows of the document's table named when none has the very job.
const CLOSEST_ROWS: usize = 2;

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
    let kind = KINDS
        .into_iter()
        .find_map(|(name, kind)| (name == kind_name).then_some(kind))
        .ok_or_else(|| {
            refuse(format!(
                "`--kind {kind_name}` is no page: expected {}",
                KINDS.map(|(name, _)| name).join(" or ")
            ))
        })?;
    let root = repo_or_cwd_root()?;
    let tasks = load_milestone_store(&slug, &milestone, integrity.verify_integrity)?;
    let surfaces: Vec<&Surface> = tasks
        .milestones
        .iter()
        .filter(|spec| spec.id == milestone)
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
        "{IMPLEMENT_RUNS_DIR}/{}/pages/{}-{kind_name}.html",
        page.slug, page.milestone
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
                        told.objection(objection)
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
        let asked = critique::changes_asked(self.page.plan.as_ref(), &self.page.milestone);
        // The newest round there can be after the looks so far is `after-<asked>`,
        // so what stands before the one that would follow it is what landed.
        let next = Round::After(asked.saturating_add(1));
        let landed = critique::landed_before(root, &self.paths, next)?;
        let round = landed.as_ref().map(|(round, _)| *round);
        let critique = landed.as_ref().map(|(_, critique)| critique);
        let mut told = Told::new(self, round.unwrap_or(Round::First));
        let measured = capture::measure(
            root,
            &CaptureCheckArgs {
                dir: PathBuf::from(&dir),
                state: self.state_names(),
                must_fit: Vec::new(),
                against: round.map(|round| PathBuf::from(self.paths.round(round))),
            },
        )?;
        let same = measured.unchanged.unwrap_or_default();
        let is_changed = |state: &String| !same.contains(state);

        out.push_str(&match (round, critique) {
            (Some(round), Some(critique)) => {
                let changed: Vec<String> =
                    self.state_names().into_iter().filter(is_changed).collect();
                self.critic_word(round, critique, &changed)
            }
            _ => "<p class=\"word\">No critic has read this surface.</p>\n".to_string(),
        });
        let unread_breaks: Vec<&Entry> = measured
            .breaks
            .iter()
            .filter(|entry| is_changed(&entry.state))
            .collect();
        out.push_str(&blocks(critique, &unread_breaks));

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
            figures.push(now.figure(name, "Finished", "Not captured after the gate."));
            let entry = critique.and_then(|critique| entry_of(&critique["states"], name));
            let word = critique.map_or("", |critique| state_word(critique, name, round));
            out.push_str(&state_block(name, state, word, &figures));
            if let Some(entry) = entry {
                out.push_str(&told.whys(entry));
            }
        }

        let attempts = self.attempts();
        let departures: Vec<&Deviation> = attempts
            .iter()
            .flat_map(|attempt| &attempt.deviations)
            .collect();
        out.push_str("<h4>Where the builder left the direction</h4>\n");
        out.push_str(&if attempts.is_empty() {
            para("No note of the builder is recorded, so its departures and new patterns are not known.")
        } else if departures.is_empty() {
            para("The builder names nothing.")
        } else {
            let items: Vec<String> = departures.iter().map(|d| departure(d)).collect();
            list(&items)
        });
        out.push_str(&self.new_parts(&attempts));
        if let Some(critique) = critique {
            out.push_str(&wrong_parts(critique, &departures, &told));
            let remarks: Vec<String> = list_of(&critique["remarks"])
                .iter()
                .map(|remark| {
                    let (text, change) = (text_of(remark, "text"), text_of(remark, "change"));
                    joined_by(": ", &[text, change])
                })
                .collect();
            if !remarks.is_empty() {
                out.push_str("<h4>Remarks of the critic, which block nothing</h4>\n");
                out.push_str(&list(&remarks));
            }
        }
        out.push_str(&self.looks());
        out.push_str(&told.legend());
        Ok(out)
    }

    /// The user's newest answer on the surface, with their words.
    fn last_answer(&self) -> Option<(SurfaceAnswer, &str)> {
        let looks = &self.page.plan.as_ref()?.looks;
        let (look, surface) = newest_answer(looks, &self.page.milestone, &self.surface.id)?;
        Some((surface.answer, look.why.as_str()))
    }

    fn attempts(&self) -> Vec<&Attempt> {
        self.page.plan.as_ref().map_or_else(Vec::new, |plan| {
            attempts_building(
                plan,
                self.page.tasks,
                &self.page.milestone,
                &self.surface.id,
            )
        })
    }

    /// The critic's word on the whole surface. `changed` names the states whose
    /// picture it never saw.
    fn critic_word(&self, round: Round, critique: &JsonValue, changed: &[String]) -> String {
        let mut sentences = vec![dull_word(critique, "this surface")];
        let rival = match round {
            Round::First => "the old screen",
            Round::Second => "the builder's first version",
            Round::Change(_) => "the version you saw last",
            Round::After(_) => "the builder's own last capture",
            Round::Directions => "the other directions",
        };
        match critique["against"].as_str() {
            Some("better") => sentences.push(format!("It is better than {rival}.")),
            Some("worse") => sentences.push(format!(
                "<span class=\"bad\">It is worse than {rival}.</span>"
            )),
            Some(_) => sentences.push(format!("There is no clear difference from {rival}.")),
            None => {}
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
        } else if critique["old_screen"] == "compared" {
            sentences.push("No state is clearly worse than before.".to_string());
        } else if critique["old_screen"] == "not-compared" {
            sentences.push(
                "It was not compared with the old screen, which was not captured.".to_string(),
            );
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

    /// The parts and patterns made for the surface, each beside what the design
    /// document has for the same job.
    fn new_parts(&self, attempts: &[&Attempt]) -> String {
        let mut made: Vec<(&str, &str, &str)> = self
            .surface
            .parts
            .iter()
            .filter(|part| part.how == HOW_NEW)
            .map(|part| (part.part.as_str(), part.r#use.as_str(), part.why.as_str()))
            .collect();
        for pattern in attempts.iter().flat_map(|attempt| &attempt.new_patterns) {
            if !made.iter().any(|(name, ..)| says(pattern, name)) {
                made.push((pattern, "", "named in the builder's note"));
            }
        }
        let mut out = String::from("<h4>New parts and patterns</h4>\n");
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
    fn looks(&self) -> String {
        let mut out = String::from("<h4>Looks written outside the tokens</h4>\n");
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

/// What the critic wrote, with the pictures its letters stood for. A critic is
/// shown candidates by letter alone and may call them so in its own words.
struct Told<'a> {
    shown: &'a Shown<'a>,
    round: Round,
    /// The other rounds a word was carried over from.
    carried: BTreeSet<String>,
}

impl<'a> Told<'a> {
    fn new(shown: &'a Shown<'a>, round: Round) -> Self {
        Self {
            shown,
            round,
            carried: BTreeSet::new(),
        }
    }

    fn key(&self, round: Round) -> Option<Key> {
        let path = self.shown.page.root.join(self.shown.paths.key(round));
        Key::load(&path).ok().flatten()
    }

    /// Why each reading ranks a state as it does. The critique holds the words
    /// of the readings that compare, in their order, and leaves out an empty
    /// one, so a reading is named only when none is missing.
    fn whys(&mut self, entry: &JsonValue) -> String {
        let whys: Vec<&str> = list_of(&entry["why"])
            .iter()
            .filter_map(JsonValue::as_str)
            .collect();
        if whys.is_empty() {
            return String::new();
        }
        let carried = entry["carried"].as_str().and_then(Round::parse);
        let round = carried.unwrap_or(self.round);
        if round != self.round {
            self.carried.insert(round.to_string());
        }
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
                format!("{}: {said}", self.reading(told))
            })
            .collect();
        list(&items)
    }

    fn reading(&self, said: &JsonValue) -> String {
        let number = said["reading"].as_u64().unwrap_or_default();
        reading_name(self.round, u32::try_from(number).unwrap_or_default())
    }

    /// One reading's objection to a part.
    fn objection(&self, said: &JsonValue) -> String {
        let verdict = match text_of(said, "verdict") {
            "forced" => "forced into a use it does not fit",
            "needless-new" => "new where a shared part would do",
            "wrong-job" => "in the wrong job",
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
            out.push_str(&format!(". {}: {}", self.reading(said), esc(why)));
        }
        out
    }

    /// Which candidate each letter was, reading by reading.
    fn legend(&self) -> String {
        let carried = self.carried.iter().filter_map(|name| Round::parse(name));
        let mut lines = Vec::new();
        for round in std::iter::once(self.round).chain(carried) {
            let Some(key) = self.key(round) else {
                continue;
            };
            for reading in &key.readings {
                let letters: Vec<String> = reading
                    .letters
                    .iter()
                    .map(|(letter, name)| format!("{letter} was {}", in_words(name)))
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

fn dull_word(entry: &JsonValue, what: &str) -> String {
    if entry["dull"] == json!(true) {
        format!("<span class=\"bad\">The critic calls {what} dull.</span>")
    } else {
        format!("The critic does not call {what} dull.")
    }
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
/// picture no critic has seen.
fn blocks(critique: Option<&JsonValue>, unread_breaks: &[&Entry]) -> String {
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
    let mut out = String::from("<h4>What still blocks</h4>\n");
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
    if list_of(&critique["worse_states"])
        .iter()
        .any(|s| s == state)
    {
        return "<span class=\"bad\">Worse than before</span>";
    }
    let entry = entry_of(&critique["states"], state);
    let is_against_old = round == Some(Round::First);
    match entry.and_then(|entry| entry["against"].as_str()) {
        Some("better") if is_against_old => "Better than before",
        Some("no-difference") if is_against_old => "No clear difference from before",
        _ => "",
    }
}

/// The parts the critic calls other than right, each with what the builder's
/// note says of it.
fn wrong_parts(critique: &JsonValue, departures: &[&Deviation], told: &Told) -> String {
    let mut rows = Vec::new();
    for part in list_of(&critique["parts"]) {
        let name = text_of(part, "part");
        let objections = objections(part);
        if objections.is_empty() {
            continue;
        }
        let mut said: Vec<String> = objections
            .into_iter()
            .map(|objection| told.objection(objection))
            .collect();
        if part["wrong"] != json!(true) {
            said.push("Not every reading says so.".to_string());
        }
        let answers: Vec<String> = departures
            .iter()
            .filter(|d| says(&d.what, name) || says(&d.why, name))
            .map(|d| departure(d))
            .collect();
        let answer = if answers.is_empty() {
            "The builder's note gives none.".to_string()
        } else {
            answers.join("<br>")
        };
        rows.push(vec![esc(name), said.join("<br>"), answer]);
    }
    if rows.is_empty() {
        return String::new();
    }
    format!(
        "<h4>Parts the critic calls other than right</h4>\n{}",
        table(&["Part", "The critic", "The builder's answer"], &rows)
    )
}

/// What the readings say of a part, but for those that call it right.
fn objections(part: &JsonValue) -> Vec<&JsonValue> {
    list_of(&part["said"])
        .iter()
        .filter(|said| said["verdict"] != RIGHT)
        .collect()
}

fn departure(deviation: &Deviation) -> String {
    joined_by(": ", &[&deviation.what, &deviation.why])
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

/// The words of `text` that say what it is about, in lower case.
fn telling_words(text: &str) -> BTreeSet<String> {
    const COMMON: [&str; 8] = [
        "from", "into", "that", "their", "them", "this", "when", "with",
    ];
    text.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| word.chars().count() > 3 && !COMMON.contains(word))
        .map(str::to_string)
        .collect()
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

fn list_of(value: &JsonValue) -> &[JsonValue] {
    value.as_array().map_or(&[], Vec::as_slice)
}

fn text_of<'a>(value: &'a JsonValue, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}

/// RFC 4648 base64 in the standard alphabet, padded with `=`.
fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let at = |index: usize| chunk.get(index).copied().map_or(0, u32::from);
        let group = at(0) << 16 | at(1) << 8 | at(2);
        for place in 0..4 {
            if place <= chunk.len() {
                let six = group >> (18 - 6 * place) & 63;
                out.push(char::from(ALPHABET[six as usize]));
            } else {
                out.push('=');
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn base64_matches_the_rfc_4648_vectors() {
        for (bytes, text) in [
            (&b""[..], ""),
            (b"f", "Zg=="),
            (b"fo", "Zm8="),
            (b"foo", "Zm9v"),
            (b"foob", "Zm9vYg=="),
            (b"\xfb\xff\xfe", "+//+"),
        ] {
            assert_eq!(base64(bytes), text, "{bytes:?}");
        }
    }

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
