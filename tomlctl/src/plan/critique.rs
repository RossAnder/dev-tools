//! `plan critique`: `open` lays out the readings of a surface's round for a
//! critic who is not told which candidate is new, and `read` makes one verdict
//! of the notes it wrote.
//!
//! Three things block, and [`Grounds::judge`] is where a named blocker has to
//! show it is one of them: a break the capture check measured, a rule the design
//! document holds at the surface's grade, or a must-have the user confirmed.
//! What is dull or the wrong part is the critic's word, and only told.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::Result;
use serde_json::{Value as JsonValue, json};
use sha2::{Digest, Sha256};
use toml::{Table, Value as TomlValue};

use super::emit::{load_milestone_store, optional_plan, parse_round, surface_in};
use super::run_note::{self, Placement};
use super::schema::PlanStore;
use super::schema_look::{SurfaceAnswer, answers_on};
use super::surface_brief::{self, Standing};
use super::surface_round::{self, LETTERS, Round, SurfacePaths};
use crate::capture::{self, Report, state_names};
use crate::cli::{PlanCritiqueOp, PlanCritiqueReadArgs, PlanCritiqueRoundArgs, PlanTarget};
use crate::convert::{json_to_toml, one_line, same_text, toml_to_json};
use crate::design::{Grade, passages};
use crate::errors::{ErrorKind, refusal as refuse, tagged_err};
use crate::flow::tracking::runs_root;
use crate::integrity::hex_lower;
use crate::io::{
    atomic_write, parse_toml_reason, read_dir_sorted, read_toml, remove_if_present,
    repo_or_cwd_root,
};
use crate::output::{Rows, print_json_compact, print_rows_compact};
use crate::tasks::surfaces::{BY_USER, MustHave, Surface};
use crate::ui_capture;

const INFO_STRING: &str = "toml ui-critique";
/// The heading under which a critic says what it should not have known.
const SEEN_BY_MISTAKE: &[u8] = b"## Seen by mistake";

/// The candidates of every round but the directions, whose candidates go by the
/// names of their folders.
pub(super) const BUILD: &str = "build";
pub(super) const PREVIOUS: &str = "previous";
pub(super) const BEFORE: &str = "before";
pub(super) const TODAY: &str = "today";

pub(super) const NONE: &str = "none";

/// How one build stands against another.
pub(super) const BETTER: &str = "better";
pub(super) const WORSE: &str = "worse";
pub(super) const NO_DIFFERENCE: &str = "no-difference";

/// Whether the old screen was a candidate, [`NONE`] where there is none.
pub(super) const COMPARED: &str = "compared";
pub(super) const NOT_COMPARED: &str = "not-compared";

/// What a part is called.
pub(super) const RIGHT: &str = "right";
pub(super) const FORCED: &str = "forced";
pub(super) const NEEDLESS_NEW: &str = "needless-new";
pub(super) const WRONG_JOB: &str = "wrong-job";
const PART_VERDICTS: [&str; 4] = [RIGHT, FORCED, NEEDLESS_NEW, WRONG_JOB];
const MAX_REMARKS: usize = 3;

/// The three kinds of blocker.
pub(super) const BREAK: &str = "break";
pub(super) const RULE: &str = "rule";
pub(super) const MUST_HAVE: &str = "must-have";
/// The faults of a capture that a surface's own code can cause.
const FAULTS_THAT_BLOCK: [&str; 2] = [capture::COVERED, capture::DID_NOT_FIT];

/// The keys of a critique that say what the build is as a whole, and which
/// states that was judged on.
const WORD: [&str; 5] = ["dull", "particular", "bolder", "against_old", "judged_on"];

pub(super) fn dispatch(op: PlanCritiqueOp) -> Result<()> {
    match op {
        PlanCritiqueOp::Open(args) => open(&args),
        PlanCritiqueOp::Read(args) => read(&args),
        PlanCritiqueOp::Score(args) => super::critique_score::run(&args),
    }
}

/// The surface and round a verb was given.
struct Target {
    root: PathBuf,
    slug: String,
    milestone: String,
    surface: Surface,
    round: Round,
    /// Every state of the surface by its captured name.
    states: Vec<String>,
    must_fit: Vec<String>,
    verify_integrity: bool,
}

impl Target {
    fn load(args: &PlanCritiqueRoundArgs) -> Result<Self> {
        let PlanCritiqueRoundArgs {
            target: PlanTarget { slug, .. },
            milestone,
            surface,
            round,
            integrity,
        } = args;
        let root = repo_or_cwd_root()?;
        let round = parse_round(round)?;
        let tasks = load_milestone_store(slug, milestone, integrity.verify_integrity)?;
        let surface = surface_in(&tasks, milestone, surface)?.clone();
        let command = ui_capture::command_or_refusal(&root)?;
        let mut states = Vec::new();
        let mut must_fit = Vec::new();
        for state in &surface.states {
            let name = command.captured_name(&state.name, &state.theme);
            if state.must_fit {
                must_fit.push(name.clone());
            }
            states.push(name);
        }
        if states.is_empty() {
            return Err(refuse(format!(
                "surface `{}` names no state, so there is nothing to judge",
                surface.id
            )));
        }
        Ok(Self {
            root,
            slug: slug.clone(),
            milestone: milestone.clone(),
            surface,
            round,
            states,
            must_fit,
            verify_integrity: integrity.verify_integrity,
        })
    }

    fn paths(&self) -> SurfacePaths<'_> {
        SurfacePaths {
            slug: &self.slug,
            milestone: &self.milestone,
            surface: &self.surface.id,
        }
    }

    fn at(&self, path: &str) -> PathBuf {
        self.root.join(path)
    }

    fn critique(&self, round: Round) -> Result<Option<JsonValue>> {
        critique_of(&self.root, &self.paths(), round)
    }

    fn measure(&self, dir: &str, against: Option<&str>) -> Result<Report> {
        capture::measure(
            &self.root,
            &capture::Asked {
                dir: PathBuf::from(dir),
                states: self.states.clone(),
                must_fit: self.must_fit.clone(),
                against: against.map(PathBuf::from),
            },
        )
    }
}

/// How often the user has asked for a change of the milestone's surfaces.
fn changes_asked(plan: Option<&PlanStore>, milestone: &str) -> u32 {
    let asked = plan
        .into_iter()
        .flat_map(|plan| &plan.looks)
        .filter(|look| look.milestone == milestone)
        .filter(|look| look.asks_change())
        .count();
    u32::try_from(asked).unwrap_or(u32::MAX)
}

/// What was made of `round`, `None` while it is unread.
pub(super) fn critique_of(
    root: &Path,
    paths: &SurfacePaths<'_>,
    round: Round,
) -> Result<Option<JsonValue>> {
    let path = root.join(paths.critique(round));
    if !path.is_file() {
        return Ok(None);
    }
    let damaged = |reason: String| {
        let message = format!("{}: {reason}", path.display());
        tagged_err(ErrorKind::Parse, Some(path.clone()), message)
    };
    let bytes = fs::read(&path).map_err(|e| damaged(e.to_string()))?;
    let critique: JsonValue = serde_json::from_slice(&bytes).map_err(|e| damaged(e.to_string()))?;
    if !critique.is_object() {
        return Err(damaged("not an object".to_string()));
    }
    Ok(Some(critique))
}

/// Which build of a surface landed, and which other one the user may still pick.
/// A version is a build a builder saved, round 1, round 2 or a `change-<n>`; an
/// `after-<n>` is a capture of one.
pub(super) struct Versions {
    /// The version the tree holds once the user's last answer is carried out.
    pub(super) landed: Round,
    /// The one of rounds 1 and 2 that did not land, while it can take its place.
    pub(super) other: Option<Round>,
    /// The round that judged the landed version last, with its critique; `None`
    /// where no critic read it.
    pub(super) judged: Option<(Round, JsonValue)>,
}

impl Versions {
    /// As the rounds and the looks stand now, `None` before the first build.
    pub(super) fn now(
        root: &Path,
        paths: &SurfacePaths<'_>,
        plan: Option<&PlanStore>,
    ) -> Result<Option<Self>> {
        // `after-<asked>` is the newest round there can be, so what stands
        // before the one that would follow it is everything.
        let asked = changes_asked(plan, paths.milestone);
        Self::before(root, paths, plan, Round::After(asked.saturating_add(1)))
    }

    /// As they stood when `round` opens, which is never compared with itself.
    fn before(
        root: &Path,
        paths: &SurfacePaths<'_>,
        plan: Option<&PlanStore>,
        round: Round,
    ) -> Result<Option<Self>> {
        let rounds = rounds_before(round);
        let mut read = ReadRounds(Vec::new());
        for earlier in &rounds {
            if let Some(critique) = critique_of(root, paths, *earlier)? {
                read.0.push((*earlier, critique));
            }
        }
        let is_built =
            |round: Round| is_saved(root, paths, round) || read.critique(round).is_some();
        let answers: Vec<SurfaceAnswer> = plan
            .into_iter()
            .flat_map(|plan| answers_on(&plan.looks, paths.milestone, paths.surface))
            .map(|(_, surface)| surface.answer)
            .collect();

        let change = rounds
            .iter()
            .copied()
            .find(|round| matches!(round, Round::Change(_)) && is_built(*round));
        let first_two: Vec<Round> = [Round::Second, Round::First]
            .into_iter()
            .filter(|round| rounds.contains(round) && is_built(*round))
            .collect();
        let (landed, passed_over) = if let Some(change) = change {
            (change, None)
        } else {
            let Some(newest) = first_two.first() else {
                return Ok(None);
            };
            let kept = match read.critique(*newest) {
                Some(critique) => kept_by(paths, *newest, critique)?,
                None => *newest,
            };
            let passed_over = first_two.iter().copied().find(|round| *round != kept);
            let picks = answers
                .iter()
                .filter(|answer| **answer == SurfaceAnswer::OtherVersion)
                .count();
            match passed_over {
                Some(picked) if picks % 2 == 1 => (picked, Some(kept)),
                _ => (kept, passed_over),
            }
        };

        // Neither of the two can take the place of a changed build or of the
        // old screen.
        let is_gone = answers.contains(&SurfaceAnswer::Change)
            || answers.last() == Some(&SurfaceAnswer::KeepOld);
        let can_land = |round: Round| is_saved(root, paths, round) && read.is_clean(round);
        let other = passed_over.filter(|other| !is_gone && can_land(*other) && can_land(landed));
        let judged = read.last_judged(landed).cloned();
        Ok(Some(Self {
            landed,
            other,
            judged,
        }))
    }
}

/// Whether the build of `round` can be put in and taken out of the tree.
pub(super) fn is_saved(root: &Path, paths: &SurfacePaths<'_>, round: Round) -> bool {
    root.join(paths.patch(round)).is_file()
}

/// The round the critique of `round` names to land.
fn kept_by(paths: &SurfacePaths<'_>, round: Round, critique: &JsonValue) -> Result<Round> {
    Round::parse(text_of(critique, "keep"))
        .ok_or_else(|| refuse(format!("{} names no round to keep", paths.critique(round))))
}

/// The rounds of a surface that are read, the newest first.
struct ReadRounds(Vec<(Round, JsonValue)>);

impl ReadRounds {
    fn critique(&self, round: Round) -> Option<&JsonValue> {
        let (_, critique) = self.0.iter().find(|(read, _)| *read == round)?;
        Some(critique)
    }

    /// The version `round` shows: itself, or for an `after-<n>` the one its
    /// `previous` goes back to.
    fn version_of(&self, mut round: Round) -> Option<Round> {
        while let Round::After(n) = round {
            let previous = Round::parse(text_of(self.critique(round)?, "previous"))?;
            if matches!(previous, Round::After(earlier) if earlier >= n) {
                return None;
            }
            round = previous;
        }
        Some(round)
    }

    /// The newest round that judged `version`.
    fn last_judged(&self, version: Round) -> Option<&(Round, JsonValue)> {
        self.0
            .iter()
            .find(|(round, _)| self.version_of(*round) == Some(version))
    }

    /// Whether `version` is read and no blocker stands in it, neither in its own
    /// round nor in the one that judged it last.
    fn is_clean(&self, version: Round) -> bool {
        self.critique(version).is_some_and(|own| !is_blocked(own))
            && self
                .last_judged(version)
                .is_some_and(|(_, last)| !is_blocked(last))
    }
}

/// Whether `critique` holds a blocker, or does not say.
fn is_blocked(critique: &JsonValue) -> bool {
    critique["blockers"]
        .as_array()
        .is_none_or(|blockers| !blockers.is_empty())
}

/// The folders of the directions round that can hold a direction, by name.
pub(super) fn directions_drawn(root: &Path, paths: &SurfacePaths<'_>) -> Result<Vec<String>> {
    let dir = root.join(paths.round(Round::Directions));
    if !dir.is_dir() {
        return Ok(Vec::new());
    }
    let mut names = Vec::new();
    for entry in read_dir_sorted(&dir)? {
        let name = entry.file_name().to_string_lossy().into_owned();
        if name != TODAY && !surface_round::is_reading(&name) {
            names.push(name);
        }
    }
    Ok(names)
}

/// The rounds that can stand before `round`, the newest first.
fn rounds_before(round: Round) -> Vec<Round> {
    let mut before = Vec::new();
    let looks = match round {
        Round::Directions | Round::First => return before,
        Round::Second => return vec![Round::First],
        Round::Change(n) => n,
        Round::After(n) => {
            if n > 0 {
                before.push(Round::Change(n));
            }
            n
        }
    };
    for n in (0..looks).rev() {
        before.push(Round::After(n));
        if n > 0 {
            before.push(Round::Change(n));
        }
    }
    before.extend([Round::Second, Round::First]);
    before
}

/// Why `round` may not open after the user asked for `asked` changes.
fn too_early_or_late(round: Round, asked: u32) -> Option<String> {
    match round {
        Round::Change(n) if n > asked => Some(format!(
            "round {round} answers change {n}, and the user has asked for {asked}"
        )),
        Round::After(n) if n != asked => Some(format!(
            "round {round} is not the one to open: the user has asked for {asked} changes, so it \
             is after-{asked}"
        )),
        _ => None,
    }
}

/// A capture that is a candidate.
struct Source {
    name: String,
    dir: String,
    /// Those of the surface's states it holds.
    holds: BTreeSet<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Reading {
    pub(super) number: u32,
    /// It shows the states the old screen never had, and says nothing of which
    /// candidate is better.
    pub(super) new_states: bool,
    states: Vec<String>,
    pub(super) letters: Vec<(char, String)>,
}

impl Reading {
    fn compares(&self) -> bool {
        !self.new_states && self.letters.len() > 1
    }

    fn letter(&self, name: &str) -> Option<char> {
        let (letter, _) = self.letters.iter().find(|(_, n)| n == name)?;
        Some(*letter)
    }

    fn name(&self, letter: char) -> &str {
        self.letters
            .iter()
            .find(|(l, _)| *l == letter)
            .map_or("", |(_, name)| name.as_str())
    }

    fn names(&self, order: &[char]) -> Vec<&str> {
        order.iter().map(|letter| self.name(*letter)).collect()
    }
}

/// The readings of `states`: two that compare `judged` and `old` with the order
/// turned round, or one where there is nothing to compare, then one of `alone`
/// for the states `old` does not hold. `seed` settles the order, so the same
/// round is always laid out alike.
fn lay_out(
    seed: &str,
    states: &[String],
    judged: &[&str],
    old: Option<&Source>,
    alone: &[&str],
) -> Vec<Reading> {
    let shuffled = |names: Vec<&str>| {
        let mut names: Vec<String> = names.into_iter().map(str::to_string).collect();
        names.sort_by_key(|name| Sha256::digest(format!("{seed}\n{name}")).to_vec());
        names
    };
    let lettered = |names: Vec<String>| LETTERS.into_iter().zip(names).collect::<Vec<_>>();
    let (compared, new): (Vec<String>, Vec<String>) = states
        .iter()
        .cloned()
        .partition(|state| old.is_none_or(|old| old.holds.contains(state)));

    let mut readings = Vec::new();
    let mut push = |new_states, states: &[String], names: Vec<String>| {
        readings.push(Reading {
            number: readings.len() as u32 + 1,
            new_states,
            states: states.to_vec(),
            letters: lettered(names),
        });
    };
    if !compared.is_empty() {
        let mut names = judged.to_vec();
        names.extend(old.map(|old| old.name.as_str()));
        let order = shuffled(names);
        push(false, &compared, order.clone());
        if order.len() > 1 {
            push(false, &compared, order.into_iter().rev().collect());
        }
    }
    if !new.is_empty() {
        push(true, &new, shuffled(alone.to_vec()));
    }
    readings
}

/// `key.toml`: how a round was laid out.
pub(super) struct Key {
    /// A digest of every file the critic was given.
    layout: String,
    /// The round whose build this one follows, `None` with none.
    previous: Option<Round>,
    old_screen: OldScreen,
    unchanged: Vec<String>,
    pub(super) readings: Vec<Reading>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum OldScreen {
    /// The surface replaces nothing.
    None,
    Compared,
    /// It replaces a screen nobody captured.
    NotCompared,
}

impl OldScreen {
    fn as_str(self) -> &'static str {
        match self {
            OldScreen::None => NONE,
            OldScreen::Compared => COMPARED,
            OldScreen::NotCompared => NOT_COMPARED,
        }
    }
}

impl Key {
    fn to_toml(&self) -> Result<String> {
        let readings: Vec<JsonValue> = self
            .readings
            .iter()
            .map(|reading| {
                let letters: serde_json::Map<String, JsonValue> = reading
                    .letters
                    .iter()
                    .map(|(letter, name)| (letter.to_string(), json!(name)))
                    .collect();
                json!({
                    "number": reading.number,
                    "new_states": reading.new_states,
                    "states": reading.states,
                    "letters": letters,
                })
            })
            .collect();
        let key = json!({
            "layout": self.layout,
            "previous": self.previous.map_or(String::new(), |round| round.to_string()),
            "old_screen": self.old_screen.as_str(),
            "unchanged": self.unchanged,
            "reading": readings,
        });
        Ok(toml::to_string(&json_to_toml(&key)?)?)
    }

    /// `None` when the round was never laid out.
    pub(super) fn load(path: &Path) -> Result<Option<Self>> {
        if !path.is_file() {
            return Ok(None);
        }
        Self::from_json(&toml_to_json(&read_toml(path)?))
            .map(Some)
            .ok_or_else(|| {
                let message = format!("{}: not the key of a round; open it again", path.display());
                tagged_err(ErrorKind::Parse, Some(path.to_path_buf()), message)
            })
    }

    fn from_json(key: &JsonValue) -> Option<Self> {
        let texts = |value: &JsonValue| -> Option<Vec<String>> {
            value
                .as_array()?
                .iter()
                .map(|text| Some(text.as_str()?.to_string()))
                .collect()
        };
        Some(Self {
            layout: key["layout"].as_str()?.to_string(),
            previous: match key["previous"].as_str()? {
                "" => None,
                name => Some(Round::parse(name)?),
            },
            old_screen: [OldScreen::None, OldScreen::Compared, OldScreen::NotCompared]
                .into_iter()
                .find(|known| Some(known.as_str()) == key["old_screen"].as_str())?,
            unchanged: texts(&key["unchanged"])?,
            readings: key["reading"]
                .as_array()?
                .iter()
                .map(|reading| {
                    Some(Reading {
                        number: u32::try_from(reading["number"].as_u64()?).ok()?,
                        new_states: reading["new_states"].as_bool()?,
                        states: texts(&reading["states"])?,
                        letters: reading["letters"]
                            .as_object()?
                            .iter()
                            .map(|(letter, name)| {
                                Some((letter.parse().ok()?, name.as_str()?.to_string()))
                            })
                            .collect::<Option<_>>()?,
                    })
                })
                .collect::<Option<_>>()?,
        })
    }
}

fn open(args: &PlanCritiqueRoundArgs) -> Result<()> {
    let target = Target::load(args)?;
    let (paths, round) = (target.paths(), target.round);
    let plan = optional_plan(&target.slug, target.verify_integrity)?;
    let asked = changes_asked(plan.as_ref(), &target.milestone);
    if let Some(reason) = too_early_or_late(round, asked) {
        return Err(refuse(reason));
    }
    let critique = paths.critique(round);
    let already_read = || {
        refuse(format!(
            "round {round} of surface `{}` is read already: {critique} holds what was made of it",
            target.surface.id
        ))
    };
    let is_read = target.at(&critique).is_file();
    // The capture after a gate is not a builder's, so it may be judged again
    // when a later gate changed it.
    if is_read && !matches!(round, Round::After(_)) {
        return Err(already_read());
    }
    let versions = Versions::before(&target.root, &paths, plan.as_ref(), round)?;
    let version = versions.as_ref().map(|versions| versions.landed);
    let landed = versions.and_then(|versions| versions.judged);
    if landed.is_none() {
        let first = match round {
            Round::Second => Some("round 1 is not read yet: run `plan critique read` on it"),
            Round::After(_) => {
                Some("no round before it is read that judged the version which landed")
            }
            Round::Directions | Round::First | Round::Change(_) => None,
        };
        if let Some(reason) = first {
            return Err(refuse(format!("round {round} cannot open: {reason}")));
        }
    }

    let judged = judged_sources(&target, landed.as_ref().map(|(round, _)| *round))?;
    let old = old_source(&target)?;
    let old_screen = match (target.surface.replaces, &old) {
        (_, Some(_)) => OldScreen::Compared,
        (true, None) => OldScreen::NotCompared,
        (false, None) => OldScreen::None,
    };
    let held = judged.len() + usize::from(old.is_some());
    if held > LETTERS.len() {
        return Err(refuse(format!(
            "round {round} holds {held} candidates, and a critic is given {} at most",
            LETTERS.len()
        )));
    }

    let unchanged = match &round {
        Round::Directions => Vec::new(),
        _ => unchanged_states(&target, &judged[0].dir, landed.as_ref())?,
    };
    let states: Vec<String> = target
        .states
        .iter()
        .filter(|state| !unchanged.contains(state))
        .filter(|state| judged.iter().any(|source| source.holds.contains(*state)))
        .cloned()
        .collect();
    let names: Vec<&str> = judged.iter().map(|source| source.name.as_str()).collect();
    let alone = match round {
        Round::Directions => &names[..],
        _ => &names[..1],
    };
    let seed = format!(
        "{}\n{}\n{}\n{round}",
        target.slug, target.milestone, target.surface.id
    );
    let readings = lay_out(&seed, &states, &names, old.as_ref(), alone);
    let previous = landed.map(|(round, _)| round);

    let mut files: Vec<(String, Vec<u8>)> = Vec::new();
    for reading in &readings {
        for (letter, name) in &reading.letters {
            let Some(source) = judged.iter().chain(&old).find(|s| s.name == *name) else {
                continue;
            };
            let folder = format!("{}/{letter}", paths.reading(round, reading.number));
            for (file, bytes) in capture::files_of(&target.at(&source.dir), &reading.states)? {
                files.push((format!("{folder}/{file}"), bytes));
            }
        }
    }
    let key = Key {
        layout: digest(&files),
        previous,
        old_screen,
        unchanged,
        readings,
    };
    let key_path = target.at(&paths.key(round));
    let was = Key::load(&key_path).ok().flatten();
    // The same pictures beside another version are another round to judge.
    let is_same = was.is_some_and(|was| was.layout == key.layout && was.previous == key.previous);
    if is_read && is_same {
        return Err(already_read());
    }

    runs_root(&target.root)?;
    // The key goes first and comes back last, so a layout cut short is never
    // taken for a whole one.
    remove_if_present(&key_path)?;
    remove_if_present(&target.at(&critique))?;
    for number in 1..=MAX_READINGS {
        let dir = target.at(&paths.reading(round, number));
        if dir.is_dir() {
            fs::remove_dir_all(&dir).map_err(|e| unwritten(&dir, &e))?;
        }
        if !is_same {
            // A note on pictures that have since changed is no reading of these.
            remove_if_present(&target.at(&paths.note(round, number)))?;
        }
    }
    if !key.readings.is_empty() {
        if matches!(round, Round::After(_)) {
            let dir = paths.round(round);
            for (file, bytes) in capture::files_of(&target.at(&judged[0].dir), &target.states)? {
                files.push((format!("{dir}/{file}"), bytes));
            }
        }
        for (file, bytes) in &files {
            let path = target.at(file);
            if let Some(dir) = path.parent() {
                fs::create_dir_all(dir).map_err(|e| unwritten(dir, &e))?;
            }
            fs::write(&path, bytes).map_err(|e| unwritten(&path, &e))?;
        }
        atomic_write(&key_path, key.to_toml()?.as_bytes())?;
    }

    let lines: Vec<JsonValue> = key
        .readings
        .iter()
        .map(|reading| {
            json!({
                "reading": reading.number,
                "args": format!(
                    "--slug {} --milestone {} --surface {} --round {round} --reading {}",
                    target.slug, target.milestone, target.surface.id, reading.number
                ),
            })
        })
        .collect();
    let new_states: Vec<&String> = key
        .readings
        .iter()
        .filter(|reading| reading.new_states)
        .flat_map(|reading| &reading.states)
        .collect();
    let stands = key.previous.filter(|_| lines.is_empty());
    print_rows_compact(
        &json!({
            "ok": true,
            "round": round.to_string(),
            "old_screen": key.old_screen.as_str(),
            "new_states": new_states,
            "unchanged": key.unchanged,
            "stands": stands.map(|round| round.to_string()),
            "version": stands.and(version).map(|round| round.to_string()),
            "readings": lines,
        }),
        Rows::Field("readings"),
    )
}

/// Two that compare and one of the states the old screen never had.
const MAX_READINGS: u32 = 3;

fn digest(files: &[(String, Vec<u8>)]) -> String {
    let mut hash = Sha256::new();
    for (name, bytes) in files {
        hash.update(format!("{name}\n{}\n", bytes.len()));
        hash.update(bytes);
    }
    hex_lower(&hash.finalize())
}

fn unwritten(path: &Path, e: &std::io::Error) -> anyhow::Error {
    let message = format!("{}: {e}", path.display());
    tagged_err(ErrorKind::Other, Some(path.to_path_buf()), message)
}

/// The capture at `dir`, `None` when it holds none of the surface's states.
fn source(target: &Target, name: &str, dir: String) -> Result<Option<Source>> {
    let at = target.at(&dir);
    if !at.is_dir() {
        return Ok(None);
    }
    let mut holds = state_names(&at)?;
    holds.retain(|state| target.states.contains(state));
    Ok((!holds.is_empty()).then(|| Source {
        name: name.to_string(),
        dir,
        holds,
    }))
}

/// Every candidate but the old screen, the build first where there is one.
fn judged_sources(target: &Target, landed: Option<Round>) -> Result<Vec<Source>> {
    let paths = target.paths();
    let round_dir = paths.round(target.round);
    if target.round == Round::Directions {
        let mut drawn = Vec::new();
        for name in directions_drawn(&target.root, &paths)? {
            drawn.extend(source(target, &name, paths.direction(&name))?);
        }
        if drawn.is_empty() {
            return Err(tagged_err(
                ErrorKind::NotFound,
                Some(target.at(&round_dir)),
                format!("{round_dir} holds no direction with a capture of the surface's states"),
            ));
        }
        return Ok(drawn);
    }

    let needed = |name: &str, dir: String| {
        source(target, name, dir.clone())?.ok_or_else(|| {
            tagged_err(
                ErrorKind::NotFound,
                Some(target.at(&dir)),
                format!("{dir} holds no capture of the surface's states"),
            )
        })
    };
    let (build, previous) = match target.round {
        Round::After(_) => (paths.after_gate(), landed.map(|landed| paths.round(landed))),
        Round::Change(_) => (round_dir, Some(paths.after_gate())),
        _ => (round_dir, landed.map(|landed| paths.round(landed))),
    };
    let mut judged = vec![needed(BUILD, build)?];
    if let Some(previous) = previous {
        judged.push(needed(PREVIOUS, previous)?);
    }
    Ok(judged)
}

/// The capture of the screen the surface replaces, `None` when it replaces none
/// or the capture was skipped.
fn old_source(target: &Target) -> Result<Option<Source>> {
    if !target.surface.replaces {
        return Ok(None);
    }
    let paths = target.paths();
    match target.round {
        Round::Directions => source(target, TODAY, paths.direction(TODAY)),
        _ => source(target, BEFORE, paths.before()),
    }
}

/// The states whose capture is the same as in the build that was to land, and
/// that were judged there. A build whose capture is not whole is refused.
fn unchanged_states(
    target: &Target,
    build: &str,
    landed: Option<&(Round, JsonValue)>,
) -> Result<Vec<String>> {
    let against = landed
        .map(|(round, _)| target.paths().round(*round))
        .filter(|dir| target.at(dir).is_dir());
    let report = target.measure(build, against.as_deref())?;
    let holes: Vec<String> = report
        .faults
        .iter()
        .filter(|fault| [capture::MISSING, capture::UNREADABLE].contains(&fault.kind.as_str()))
        .map(|fault| format!("{} {}: {}", fault.state, fault.locator, fault.detail))
        .collect();
    if !holes.is_empty() {
        return Err(refuse(format!(
            "{build} is not a whole capture of the surface: {}",
            holes.join("; ")
        )));
    }
    let mut unchanged = report.unchanged.unwrap_or_default();
    unchanged.retain(|state| {
        landed.is_some_and(|(_, critique)| entry_of(&critique["states"], state).is_some())
    });
    Ok(unchanged)
}

/// The entry of a critique's list `entries` whose `name` is `name`.
pub(super) fn entry_of<'a>(entries: &'a JsonValue, name: &str) -> Option<&'a JsonValue> {
    entries
        .as_array()?
        .iter()
        .find(|entry| entry["name"] == *name)
}

pub(super) fn list_of(value: &JsonValue) -> &[JsonValue] {
    value.as_array().map_or(&[], Vec::as_slice)
}

pub(super) fn text_of<'a>(value: &'a JsonValue, key: &str) -> &'a str {
    value[key].as_str().unwrap_or_default()
}

/// What one reading says, by the letters the critic was given.
pub(super) struct Block {
    /// `None` for no difference.
    better: Option<char>,
    /// Every letter, best first.
    order: Vec<char>,
    candidates: Vec<Told>,
    states: Vec<StateTold>,
    pub(super) blockers: Vec<Named>,
    parts: Vec<PartTold>,
    remarks: Vec<[String; 2]>,
}

struct Told {
    letter: char,
    dull: bool,
    particular: String,
    bolder: String,
}

struct StateTold {
    name: String,
    better: Option<char>,
    order: Vec<char>,
    why: String,
}

/// A blocker as the critic named it, before anything vouches for it.
pub(super) struct Named {
    pub(super) candidate: char,
    state: String,
    kind: String,
    locator: String,
    quote: String,
    text: String,
    detail: String,
}

impl Named {
    /// What the critic rests it on: the key its kind asks for, or for a kind
    /// that does not block whatever it gave.
    fn evidence(&self) -> &str {
        match self.kind.as_str() {
            BREAK => &self.locator,
            RULE => &self.quote,
            MUST_HAVE => &self.text,
            _ => [&self.locator, &self.quote, &self.text]
                .into_iter()
                .find(|given| !given.is_empty())
                .map_or("", String::as_str),
        }
    }

    pub(super) fn rule(&self) -> Option<&str> {
        (self.kind == RULE).then_some(self.quote.as_str())
    }
}

struct PartTold {
    candidate: char,
    part: String,
    verdict: String,
    instead: String,
    why: String,
}

impl Block {
    /// Whether the reading puts `one` before `two`, `None` for no difference.
    pub(super) fn prefers(&self, one: char, two: char) -> Option<bool> {
        prefers(self.better, &self.order, one, two)
    }

    pub(super) fn is_dull(&self, letter: char) -> bool {
        self.candidates.iter().any(|c| c.letter == letter && c.dull)
    }

    /// The parts of `letter` called other than right.
    pub(super) fn wrong_parts(&self, letter: char) -> BTreeSet<&str> {
        self.parts
            .iter()
            .filter(|part| part.candidate == letter && part.verdict != RIGHT)
            .map(|part| part.part.as_str())
            .collect()
    }
}

fn prefers(better: Option<char>, order: &[char], one: char, two: char) -> Option<bool> {
    better?;
    let place = |letter| order.iter().position(|l| *l == letter);
    Some(place(one)? < place(two)?)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Against {
    Better,
    Worse,
    NoDifference,
}

impl Against {
    fn as_str(self) -> &'static str {
        match self {
            Against::Better => BETTER,
            Against::Worse => WORSE,
            Against::NoDifference => NO_DIFFERENCE,
        }
    }
}

/// What the readings say together, each given as whether it prefers the first
/// of two. An answer that changes with the order they were shown in is none.
pub(super) fn joined(answers: &[Option<bool>]) -> Against {
    if answers.is_empty() {
        Against::NoDifference
    } else if answers.iter().all(|answer| *answer == Some(true)) {
        Against::Better
    } else if answers.iter().all(|answer| *answer == Some(false)) {
        Against::Worse
    } else {
        Against::NoDifference
    }
}

/// A critic's note on one reading.
pub(super) struct Note {
    /// What it says, or why it is no reading.
    pub(super) said: std::result::Result<Block, String>,
    /// Its critic had learned what it should not have known.
    pub(super) not_blind: bool,
}

/// The note at `path` read as a reading of `states` under `letters`.
pub(super) fn read_note(path: &Path, letters: &[char], states: &[String], compares: bool) -> Note {
    let bytes = match fs::read(path) {
        Ok(bytes) => bytes,
        Err(e) => {
            let reason = match e.kind() {
                std::io::ErrorKind::NotFound => "there is no note".to_string(),
                _ => e.to_string(),
            };
            return Note {
                said: Err(reason),
                not_blind: false,
            };
        }
    };
    Note {
        // Looked for in the bytes, so that a note nothing else can be read from
        // still tells it.
        not_blind: bytes
            .split(|byte| *byte == b'\n')
            .any(|line| line.starts_with(SEEN_BY_MISTAKE)),
        said: std::io::read_to_string(bytes.as_slice())
            .map_err(|e| e.to_string())
            .and_then(|text| parse_block(&text, letters, states, compares)),
    }
}

/// `compares` asks for a preference over the whole and in every state.
fn parse_block(
    text: &str,
    letters: &[char],
    states: &[String],
    compares: bool,
) -> std::result::Result<Block, String> {
    let lines: Vec<&str> = text.lines().skip(1).collect();
    let body = run_note::find_block(&lines, INFO_STRING, Placement::AfterFirstLine)
        .ok_or_else(|| format!("no `{INFO_STRING}` block follows the note's first line"))??;
    let mut table =
        parse_toml_reason(&body).map_err(|e| format!("the block is not valid TOML: {e}"))?;

    let letter = |given: &str, place: &str| -> std::result::Result<char, String> {
        given
            .parse()
            .ok()
            .filter(|letter| letters.contains(letter))
            .ok_or_else(|| format!("`{place}` is `{given}`, which is no candidate's letter"))
    };
    let preference = |table: &mut Table, place: &str| {
        let better = match table.remove("better") {
            None if !compares => None,
            Some(TomlValue::String(given)) if given == NONE => None,
            Some(TomlValue::String(given)) => Some(letter(&given, &format!("{place}better"))?),
            _ => return Err(format!("`{place}better` is not a letter or `{NONE}`")),
        };
        let order = match table.remove("order") {
            None if !compares => letters.to_vec(),
            None => return Err(format!("`{place}order` is missing")),
            Some(given) => run_note::string_list(&given, &format!("{place}order"))?
                .iter()
                .map(|given| letter(given, &format!("{place}order")))
                .collect::<std::result::Result<Vec<_>, _>>()?,
        };
        let distinct: BTreeSet<&char> = order.iter().collect();
        if order.len() != letters.len() || distinct.len() != letters.len() {
            return Err(format!("`{place}order` does not name every letter once"));
        }
        if better.is_some_and(|better| order[0] != better) {
            return Err(format!(
                "`{place}better` is not the first of `{place}order`"
            ));
        }
        Ok((better, order))
    };

    let (better, order) = preference(&mut table, "")?;
    let mut block = Block {
        better,
        order,
        candidates: Vec::new(),
        states: Vec::new(),
        blockers: Vec::new(),
        parts: Vec::new(),
        remarks: Vec::new(),
    };
    for (key, value) in &table {
        match key.as_str() {
            "candidate" => {
                block.candidates = run_note::tables(value, key, |entry| {
                    let mut entry = entry.clone();
                    let dull = entry
                        .remove("dull")
                        .and_then(|dull| dull.as_bool())
                        .ok_or("`candidate.dull` is not true or false")?;
                    let [given, particular, bolder] =
                        run_note::strings(&entry, key, ["letter", "particular", "bolder"])?;
                    if dull && bolder.trim().is_empty() {
                        return Err(format!("candidate `{given}` is dull with no `bolder` move"));
                    }
                    Ok(Told {
                        letter: letter(&given, "candidate.letter")?,
                        dull,
                        particular,
                        bolder,
                    })
                })?;
            }
            "state" => {
                block.states = run_note::tables(value, key, |entry| {
                    let mut entry = entry.clone();
                    let (better, order) = preference(&mut entry, "state.")?;
                    let [name, why] = run_note::strings(&entry, key, ["name", "why"])?;
                    if !states.contains(&name) {
                        return Err(format!("`{name}` is no state of this reading"));
                    }
                    Ok(StateTold {
                        name,
                        better,
                        order,
                        why,
                    })
                })?;
            }
            "blocker" => {
                block.blockers = run_note::tables(value, key, |entry| {
                    let [given, state, kind, locator, quote, text, detail] = run_note::strings(
                        entry,
                        key,
                        [
                            "candidate",
                            "state",
                            "kind",
                            "locator",
                            "quote",
                            "text",
                            "detail",
                        ],
                    )?;
                    Ok(Named {
                        candidate: letter(&given, "blocker.candidate")?,
                        state,
                        kind,
                        locator,
                        quote,
                        text,
                        detail,
                    })
                })?;
            }
            "part" => {
                block.parts = run_note::tables(value, key, |entry| {
                    let [given, part, verdict, instead, why] = run_note::strings(
                        entry,
                        key,
                        ["candidate", "part", "verdict", "instead", "why"],
                    )?;
                    if !PART_VERDICTS.contains(&verdict.as_str()) {
                        return Err(format!(
                            "`part.verdict` is `{verdict}`, expected one of {}",
                            PART_VERDICTS.join(", ")
                        ));
                    }
                    Ok(PartTold {
                        candidate: letter(&given, "part.candidate")?,
                        part: part.trim().to_string(),
                        verdict,
                        instead,
                        why,
                    })
                })?;
            }
            "remark" => {
                block.remarks = run_note::tables(value, key, |entry| {
                    run_note::strings(entry, key, ["text", "change"])
                })?;
                block.remarks.truncate(MAX_REMARKS);
            }
            other => return Err(format!("the block holds the unknown key `{other}`")),
        }
    }

    let told: BTreeSet<char> = block.candidates.iter().map(|c| c.letter).collect();
    if block.candidates.len() != letters.len() || told.len() != letters.len() {
        return Err("there is not one `[[candidate]]` for each letter".to_string());
    }
    let judged: BTreeSet<&str> = block.states.iter().map(|s| s.name.as_str()).collect();
    if judged.len() != block.states.len() || (compares && judged.len() != states.len()) {
        return Err("there is not one `[[state]]` for each state".to_string());
    }
    Ok(block)
}

/// A blocker something vouches for.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct Blocker {
    state: String,
    kind: &'static str,
    evidence: String,
    detail: String,
}

impl Blocker {
    /// Whether a blocker of `kind` in `state` that rests on `evidence` is this
    /// one, said again.
    fn is_same(&self, state: &str, kind: &str, evidence: &str) -> bool {
        self.state == state
            && self.kind == kind
            && match self.kind {
                RULE => passages::same_quote(&self.evidence, evidence),
                MUST_HAVE => same_text(&self.evidence, evidence),
                _ => self.evidence == evidence.trim(),
            }
    }
}

/// What a named blocker is checked against.
pub(super) struct Grounds {
    /// The capture check's report on each candidate.
    pub(super) measured: BTreeMap<String, Report>,
    pub(super) must_haves: Vec<MustHave>,
    /// `None` when no design document is declared.
    pub(super) grade: Option<Grade>,
    /// Where each quoted rule stands, `None` for one the document does not hold.
    pub(super) quotes: BTreeMap<String, Option<Vec<Standing>>>,
}

impl Grounds {
    /// `named`, of the candidate called `candidate` in a reading of `states`, as
    /// a blocker, or why it is none.
    pub(super) fn judge(
        &self,
        named: &Named,
        candidate: &str,
        states: &[String],
    ) -> std::result::Result<Blocker, String> {
        let state = match states {
            [only] if named.state.is_empty() => only,
            _ => states
                .iter()
                .find(|state| **state == named.state)
                .ok_or_else(|| {
                    format!("`{}` is no state of the reading that names it", named.state)
                })?,
        };
        let (kind, evidence) = match named.kind.as_str() {
            BREAK => (
                BREAK,
                self.measured_break(&named.locator, candidate, state)?,
            ),
            RULE => {
                self.rule_blocks(&named.quote)?;
                (RULE, one_line(&passages::unquoted(&named.quote)))
            }
            MUST_HAVE => (MUST_HAVE, self.must_have(&named.text)?),
            other => {
                return Err(format!(
                    "`{other}` does not block: only a {BREAK}, a {RULE} and a {MUST_HAVE} do"
                ));
            }
        };
        Ok(Blocker {
            state: state.clone(),
            kind,
            evidence,
            detail: named.detail.clone(),
        })
    }

    /// The locator as the capture check has it. A fault of the whole state has
    /// none, and is named by its kind.
    fn measured_break(
        &self,
        locator: &str,
        candidate: &str,
        state: &str,
    ) -> std::result::Result<String, String> {
        let locator = locator.trim();
        let is_named = |entry: &&capture::Entry| {
            entry.state == state
                && if entry.locator.is_empty() {
                    locator.is_empty() || locator == entry.kind
                } else {
                    locator == entry.locator
                }
        };
        let Some(report) = self.measured.get(candidate) else {
            return Err("nothing was measured of this candidate".to_string());
        };
        let faults = report
            .faults
            .iter()
            .filter(|fault| FAULTS_THAT_BLOCK.contains(&fault.kind.as_str()));
        if let Some(entry) = report.breaks.iter().chain(faults).find(is_named) {
            return Ok(place_of(entry));
        }
        Err(match report.evidence.iter().find(is_named) {
            Some(told) => format!(
                "the capture check lists it as evidence alone (`{}`), which blocks nothing",
                told.kind
            ),
            None => format!("the capture check measured no break at `{locator}` in `{state}`"),
        })
    }

    fn rule_blocks(&self, quote: &str) -> std::result::Result<(), String> {
        let grade = self
            .grade
            .ok_or("the project declares no design document to quote")?;
        // A single word stands somewhere in any document.
        if passages::unquoted(quote).split_whitespace().count() < 2 {
            return Err("a rule is quoted by its sentence, not by one word".to_string());
        }
        let standings = self
            .quotes
            .get(quote)
            .and_then(Option::as_deref)
            .ok_or("the design document does not hold the quoted rule")?;
        rule_refusal(grade, standings).map_or(Ok(()), Err)
    }

    fn must_have(&self, text: &str) -> std::result::Result<String, String> {
        let mut same = self
            .must_haves
            .iter()
            .filter(|must_have| same_text(&must_have.text, text))
            .peekable();
        if same.peek().is_none() {
            return Err("the surface lists no such must-have".to_string());
        }
        same.find(|must_have| must_have.by == BY_USER)
            .map(|must_have| must_have.text.clone())
            .ok_or_else(|| "the user has not confirmed this must-have".to_string())
    }
}

/// Why a rule of the document does not block at `grade`. `standings` is each
/// place it stands in, and one that blocks is enough.
fn rule_refusal(grade: Grade, standings: &[Standing]) -> Option<String> {
    if standings.iter().any(|standing| standing.firm) {
        return None;
    }
    if grade == Grade::Placeholder {
        return Some("under a placeholder design only its firm passages block".to_string());
    }
    let mut areas = Vec::new();
    for standing in standings {
        areas.push(standing.lower_area.as_deref()?);
    }
    let area = areas.first()?;
    Some(format!(
        "the rule belongs to the area `{area}`, which is less settled than this surface"
    ))
}

/// Where a measured entry is, or its kind when it is about the whole state.
pub(super) fn place_of(entry: &capture::Entry) -> String {
    let place = if entry.locator.is_empty() {
        &entry.kind
    } else {
        &entry.locator
    };
    place.clone()
}

/// The `detail` of the blocker a measured break makes.
pub(super) fn detail_of(entry: &capture::Entry) -> String {
    format!("{}: {}", entry.kind, entry.detail)
}

/// The blockers and refusals of one candidate, each kept once with who named it.
#[derive(Default)]
struct Sorted {
    blockers: Vec<(Blocker, Vec<String>)>,
    refused: Vec<JsonValue>,
}

impl Sorted {
    /// With every break measured in the candidate's own capture.
    fn measured(report: Option<&Report>) -> Self {
        let mut sorted = Self::default();
        for entry in report.iter().flat_map(|report| &report.breaks) {
            let blocker = Blocker {
                state: entry.state.clone(),
                kind: BREAK,
                evidence: place_of(entry),
                detail: detail_of(entry),
            };
            // Two kinds of break can be measured at one place.
            if !sorted.blockers.iter().any(|(held, _)| *held == blocker) {
                sorted.blockers.push((blocker, vec!["capture".to_string()]));
            }
        }
        sorted
    }

    fn holds(&self, state: &str, kind: &str, evidence: &str) -> bool {
        self.blockers
            .iter()
            .any(|(held, _)| held.is_same(state, kind, evidence))
    }

    /// Adds `blocker`, or `by` to every one held that rests on the same evidence.
    fn add(&mut self, blocker: Blocker, by: String) {
        let mut is_held = false;
        for (known, named_by) in &mut self.blockers {
            if known.is_same(&blocker.state, blocker.kind, &blocker.evidence) {
                is_held = true;
                if !named_by.contains(&by) {
                    named_by.push(by.clone());
                }
            }
        }
        if !is_held {
            self.blockers.push((blocker, vec![by]));
        }
    }

    /// Adds the blocker `reading` names of `candidate`, or refuses it with why it
    /// is none.
    fn judge(&mut self, grounds: &Grounds, named: &Named, candidate: &str, reading: &Reading) {
        match grounds.judge(named, candidate, &reading.states) {
            Ok(blocker) => self.add(blocker, format!("reading-{}", reading.number)),
            Err(reason) => self.refuse(named, candidate, reading.number, &reason),
        }
    }

    fn refuse(&mut self, named: &Named, candidate: &str, reading: u32, reason: &str) {
        self.refused.push(json!({
            "candidate": candidate,
            "state": named.state,
            "kind": named.kind,
            "evidence": named.evidence(),
            "detail": named.detail,
            "reading": reading,
            "reason": reason,
        }));
    }

    fn blockers_json(&self) -> Vec<JsonValue> {
        self.blockers
            .iter()
            .map(|(blocker, by)| {
                json!({
                    "state": blocker.state,
                    "kind": blocker.kind,
                    "evidence": blocker.evidence,
                    "detail": blocker.detail,
                    "by": by,
                })
            })
            .collect()
    }
}

/// A reading and what its note says.
struct Heard<'a> {
    reading: &'a Reading,
    block: Block,
}

impl Heard<'_> {
    /// Whether it calls `candidate` dull, `None` when it does not show it.
    fn calls_dull(&self, candidate: &str) -> Option<bool> {
        Some(self.block.is_dull(self.reading.letter(candidate)?))
    }
}

fn read(args: &PlanCritiqueReadArgs) -> Result<()> {
    let target = Target::load(&args.round)?;
    let (paths, round) = (target.paths(), target.round);
    let key = Key::load(&target.at(&paths.key(round)))?.ok_or_else(|| {
        tagged_err(
            ErrorKind::NotFound,
            Some(target.at(&paths.key(round))),
            format!("round {round} is not laid out: run `plan critique open` on it"),
        )
    })?;

    let mut heard = Vec::new();
    let mut unread = Vec::new();
    let mut not_blind = Vec::new();
    for reading in &key.readings {
        let note = paths.note(round, reading.number);
        let letters: Vec<char> = reading.letters.iter().map(|(letter, _)| *letter).collect();
        let told = read_note(
            &target.at(&note),
            &letters,
            &reading.states,
            reading.compares(),
        );
        if told.not_blind {
            not_blind.push(json!({ "reading": reading.number, "note": note }));
        }
        match told.said {
            Ok(block) => heard.push(Heard { reading, block }),
            Err(reason) => unread.push(json!({
                "reading": reading.number,
                "note": note,
                "reason": reason,
            })),
        }
    }
    if heard.is_empty() || (!unread.is_empty() && !args.partial) {
        return print_json_compact(&json!({
            "round": round.to_string(),
            "unread": unread,
            "next": "reread",
        }));
    }

    let mut critique = json!({
        "surface": target.surface.id,
        "round": round.to_string(),
        "old_screen": key.old_screen.as_str(),
        "unread": unread,
        "not_blind": not_blind,
    });
    let made = match round {
        Round::Directions => read_directions(&target, &heard)?,
        _ => read_build(&target, &key, &heard)?,
    };
    if let (Some(critique), JsonValue::Object(made)) = (critique.as_object_mut(), made) {
        critique.extend(made);
    }
    runs_root(&target.root)?;
    let mut text = serde_json::to_string_pretty(&critique)?;
    text.push('\n');
    atomic_write(&target.at(&paths.critique(round)), text.as_bytes())?;
    print_json_compact(&critique)
}

fn grounds(target: &Target, dirs: &[(&str, String)], heard: &[Heard<'_>]) -> Result<Grounds> {
    let mut measured = BTreeMap::new();
    for (name, dir) in dirs {
        measured.insert(name.to_string(), target.measure(dir, None)?);
    }
    let quoted: BTreeSet<&str> = heard
        .iter()
        .flat_map(|heard| heard.block.blockers.iter().filter_map(Named::rule))
        .collect();
    let quoted: Vec<&str> = quoted.into_iter().collect();
    let rules = surface_brief::rules_quoted(&target.root, &target.surface, &quoted)?;
    let (grade, quotes) = match rules {
        None => (None, BTreeMap::new()),
        Some(rules) => (
            Some(rules.grade),
            quoted
                .iter()
                .map(ToString::to_string)
                .zip(rules.standings)
                .collect(),
        ),
    };
    Ok(Grounds {
        measured,
        must_haves: target.surface.must_haves.clone(),
        grade,
        quotes,
    })
}

/// The verdict on the build of a round.
fn read_build(target: &Target, key: &Key, heard: &[Heard<'_>]) -> Result<JsonValue> {
    let round = target.round;
    let prior = match key.previous {
        Some(previous) => target
            .critique(previous)?
            .map(|critique| (previous, critique)),
        None => None,
    };
    let grounds = grounds(target, &[(BUILD, target.paths().round(round))], heard)?;
    let mut sorted = sort_build_blockers(&grounds, heard);
    if let Some((_, critique)) = &prior {
        carry_blockers(&mut sorted, critique, &key.unchanged);
    }

    let whole: Vec<&Heard<'_>> = heard.iter().filter(|h| !h.reading.new_states).collect();
    let rival = if round == Round::First {
        BEFORE
    } else {
        PREVIOUS
    };
    let against = against(&whole, BUILD, rival, overall);
    let word = word_of(round, key, &whole, prior.as_ref());
    let mut parts = parts_of(heard, BUILD);
    let has_wrong_part = parts.iter().any(|part| part["wrong"] == json!(true));
    if let Some((previous, critique)) = &prior
        && !key.unchanged.is_empty()
    {
        carry_parts(&mut parts, *previous, critique);
    }
    let (states, worse_states) = states_of(target, key, &whole, prior.as_ref(), rival);

    let blockers = sorted.blockers_json();
    let has_blocker = !blockers.is_empty();
    let first_blocked = prior
        .as_ref()
        .is_some_and(|(_, critique)| is_blocked(critique));
    let kept = keep(round, against, has_blocker, first_blocked);
    let is_dull = word["dull"] == json!(true);
    let next = next_step(round, is_dull, against, has_wrong_part, has_blocker);
    let mut made = json!({
        "previous": prior.map(|(round, _)| round.to_string()),
        "unchanged": key.unchanged,
        "against": against.map(Against::as_str),
        "states": states,
        "worse_states": worse_states,
        "blockers": blockers,
        "refused": sorted.refused,
        "parts": parts,
        "remarks": remarks_of(heard),
        "keep": kept.to_string(),
        "next": next,
    });
    if let (Some(made), JsonValue::Object(word)) = (made.as_object_mut(), word) {
        made.extend(word);
    }
    Ok(made)
}

/// What the readings say of the build as a whole, less the further one of new
/// states, under the keys of [`WORD`]. The round before keeps the last word,
/// `carried` as a state's is, where no such reading was laid out and where a capture
/// after the gate has states nobody rebuilt. `dull` is null when none was heard.
fn word_of(
    round: Round,
    key: &Key,
    whole: &[&Heard<'_>],
    prior: Option<&(Round, JsonValue)>,
) -> JsonValue {
    let is_same_build = matches!(round, Round::After(_)) && !key.unchanged.is_empty();
    let is_compared = key.readings.iter().any(|reading| !reading.new_states);
    if let Some((previous, critique)) = prior
        && (is_same_build || !is_compared)
    {
        let mut word = carried(critique, *previous);
        if let Some(keys) = word.as_object_mut() {
            keys.retain(|key, _| key == "carried" || WORD.contains(&key.as_str()));
        }
        return word;
    }
    let is_dull = || whole.iter().all(|h| h.calls_dull(BUILD) == Some(true));
    let (particular, bolder) = told_of(whole, BUILD);
    let judged_on = whole
        .first()
        .map_or(&[][..], |h| h.reading.states.as_slice());
    json!({
        "dull": (!whole.is_empty()).then(is_dull),
        "particular": particular,
        "bolder": bolder,
        "against_old": against(whole, BUILD, BEFORE, overall).map(Against::as_str),
        "judged_on": judged_on,
    })
}

/// Every blocker of the build, measured or named, and what is refused. One named
/// of another candidate says nothing of the build, so it is told only when no
/// reading names it of the build too.
fn sort_build_blockers(grounds: &Grounds, heard: &[Heard<'_>]) -> Sorted {
    let mut sorted = Sorted::measured(grounds.measured.get(BUILD));
    let mut elsewhere = Vec::new();
    for Heard { reading, block } in heard {
        for named in &block.blockers {
            let candidate = reading.name(named.candidate);
            if candidate != BUILD {
                elsewhere.push((named, candidate, reading.number));
                continue;
            }
            sorted.judge(grounds, named, BUILD, reading);
        }
    }
    for (named, candidate, reading) in elsewhere {
        if !sorted.holds(&named.state, &named.kind, named.evidence()) {
            let reason = format!("it is named of `{candidate}` alone, not of this build");
            sorted.refuse(named, candidate, reading, &reason);
        }
    }
    sorted
}

/// The blockers `critique` lists for the states that did not change since.
fn carry_blockers(sorted: &mut Sorted, critique: &JsonValue, unchanged: &[String]) {
    for entry in list_of(&critique["blockers"]) {
        let state = text_of(entry, "state").to_string();
        let kind = [BREAK, RULE, MUST_HAVE]
            .into_iter()
            .find(|kind| entry["kind"] == **kind);
        let Some(kind) = kind.filter(|_| unchanged.contains(&state)) else {
            continue;
        };
        let evidence = text_of(entry, "evidence").to_string();
        if !sorted.holds(&state, kind, &evidence) {
            let blocker = Blocker {
                state,
                kind,
                evidence,
                detail: text_of(entry, "detail").to_string(),
            };
            let first = list_of(&entry["by"])
                .iter()
                .filter_map(JsonValue::as_str)
                .find(|by| by.starts_with("round-"));
            let by = first.map_or_else(
                || format!("round-{}", text_of(critique, "round")),
                str::to_string,
            );
            sorted.add(blocker, by);
        }
    }
}

/// The parts `critique` lists that `parts` does not name. The critique does not
/// say which state a part was seen in, so all of them stay.
fn carry_parts(parts: &mut Vec<JsonValue>, round: Round, critique: &JsonValue) {
    let named: Vec<String> = parts
        .iter()
        .map(|entry| text_of(entry, "part").to_string())
        .collect();
    for entry in list_of(&critique["parts"]) {
        if !named.iter().any(|part| part == text_of(entry, "part")) {
            parts.push(carried(entry, round));
        }
    }
}

/// `entry` of the critique of `round`, with the round it was first said in.
fn carried(entry: &JsonValue, round: Round) -> JsonValue {
    let mut entry = entry.clone();
    if entry.get("carried").is_none() {
        entry["carried"] = json!(round.to_string());
    }
    entry
}

type Preference<'a> = Option<(Option<char>, &'a Vec<char>)>;

/// A reading's preference over the whole surface.
fn overall(block: &Block) -> Preference<'_> {
    Some((block.better, &block.order))
}

/// How `one` stands against `two` over the readings that show both, `None` when
/// none does.
fn against<'a>(
    whole: &[&'a Heard<'a>],
    one: &str,
    two: &str,
    told: impl Fn(&'a Block) -> Preference<'a>,
) -> Option<Against> {
    let answers: Vec<Option<bool>> = whole
        .iter()
        .filter_map(|h| {
            let (one, two) = (h.reading.letter(one)?, h.reading.letter(two)?);
            let (better, order) = told(&h.block)?;
            Some(prefers(better, order, one, two))
        })
        .collect();
    (!answers.is_empty()).then(|| joined(&answers))
}

/// Each state's own comparison, and the states where the old screen is better,
/// `None` when none is known and some comparison went unheard. A state left out
/// of the round keeps what was last said of it; round 1 compares with the old
/// screen and not with a build, so there that is no difference.
fn states_of(
    target: &Target,
    key: &Key,
    whole: &[&Heard<'_>],
    prior: Option<&(Round, JsonValue)>,
    rival: &str,
) -> (Vec<JsonValue>, Option<Vec<String>>) {
    let mut states = Vec::new();
    let mut worse = Vec::new();
    let mut is_heard = true;
    for name in &target.states {
        if key.unchanged.contains(name) {
            let Some((round, critique)) = prior else {
                continue;
            };
            let Some(entry) = entry_of(&critique["states"], name) else {
                continue;
            };
            let mut entry = carried(entry, *round);
            if *round == Round::First && !entry["against"].is_null() {
                entry["against"] = json!(Against::NoDifference.as_str());
            }
            states.push(entry);
            match critique["worse_states"].as_array() {
                Some(listed) if listed.iter().any(|state| state == name) => {
                    worse.push(name.clone());
                }
                Some(_) => {}
                None => is_heard = false,
            }
            continue;
        }
        let told = |block: &'_ Block| -> Option<usize> {
            block.states.iter().position(|state| state.name == *name)
        };
        let compared = |with: &str| {
            against(whole, BUILD, with, |block| {
                let state = &block.states[told(block)?];
                Some((state.better, &state.order))
            })
        };
        let why: Vec<&str> = whole
            .iter()
            .filter_map(|h| Some(h.block.states[told(&h.block)?].why.as_str()))
            .filter(|why| !why.is_empty())
            .collect();
        let is_new = key
            .readings
            .iter()
            .any(|reading| reading.new_states && reading.states.contains(name));
        is_heard &= is_new || !whole.is_empty();
        states.push(json!({
            "name": name,
            "against": compared(rival).map(Against::as_str),
            "new": is_new,
            "why": why,
        }));
        if compared(BEFORE) == Some(Against::Worse) {
            worse.push(name.clone());
        }
    }
    let is_known = is_heard || !worse.is_empty();
    (states, is_known.then_some(worse))
}

/// What is particular to `candidate` and the bolder moves named for it, each
/// said once.
fn told_of(whole: &[&Heard<'_>], candidate: &str) -> (Vec<String>, Vec<String>) {
    let (mut particular, mut bolder) = (Vec::new(), Vec::new());
    for h in whole {
        let letter = h.reading.letter(candidate);
        for told in &h.block.candidates {
            if Some(told.letter) != letter {
                continue;
            }
            for (said, list) in [
                (&told.particular, &mut particular),
                (&told.bolder, &mut bolder),
            ] {
                if !said.trim().is_empty() && !list.contains(said) {
                    list.push(said.clone());
                }
            }
        }
    }
    (particular, bolder)
}

/// The parts named of `candidate`, in the order they were first named. `wrong`
/// when every reading of the same states that could have shown it calls it other
/// than right.
fn parts_of(heard: &[Heard<'_>], candidate: &str) -> Vec<JsonValue> {
    let mut parts: Vec<&str> = Vec::new();
    for h in heard {
        for told in &h.block.parts {
            if h.reading.name(told.candidate) == candidate && !parts.contains(&told.part.as_str()) {
                parts.push(&told.part);
            }
        }
    }
    parts
        .into_iter()
        .map(|part| {
            let is_wrong = |new_states: bool| {
                let mut readings = heard
                    .iter()
                    .filter(|h| h.reading.new_states == new_states)
                    .filter_map(|h| Some((h, h.reading.letter(candidate)?)))
                    .peekable();
                readings.peek().is_some()
                    && readings.all(|(h, letter)| h.block.wrong_parts(letter).contains(part))
            };
            let mut said = Vec::new();
            for h in heard {
                for told in &h.block.parts {
                    if told.part == part && h.reading.name(told.candidate) == candidate {
                        said.push(json!({
                            "reading": h.reading.number,
                            "verdict": told.verdict,
                            "instead": told.instead,
                            "why": told.why,
                        }));
                    }
                }
            }
            json!({
                "part": part,
                "wrong": is_wrong(false) || is_wrong(true),
                "said": said,
            })
        })
        .collect()
}

fn remarks_of(heard: &[Heard<'_>]) -> Vec<JsonValue> {
    let mut remarks: Vec<JsonValue> = Vec::new();
    for h in heard {
        for [text, change] in &h.block.remarks {
            let remark = json!({ "text": text, "change": change });
            if !remarks.contains(&remark) {
                remarks.push(remark);
            }
        }
    }
    remarks
}

/// The round to land once `round` is read.
fn keep(round: Round, against: Option<Against>, is_blocked: bool, first_blocked: bool) -> Round {
    let gives_way = is_blocked || against == Some(Against::Worse);
    if round == Round::Second && !first_blocked && gives_way {
        Round::First
    } else {
        round
    }
}

/// What the builder does next. Only round 1 leads to another build, which is
/// what holds a builder to two.
fn next_step(
    round: Round,
    dull: bool,
    against: Option<Against>,
    has_wrong_part: bool,
    is_blocked: bool,
) -> &'static str {
    let is_first = round == Round::First;
    if is_first && (dull || has_wrong_part || against == Some(Against::Worse)) {
        "bolder"
    } else if is_first && is_blocked {
        "fix"
    } else if is_blocked {
        "stop"
    } else {
        "done"
    }
}

/// What was said of each direction and of today's screen, with each reading's
/// order of preference. Which one to build is the user's to pick.
fn read_directions(target: &Target, heard: &[Heard<'_>]) -> Result<JsonValue> {
    let paths = target.paths();
    let mut names: Vec<&str> = Vec::new();
    for (_, name) in heard.iter().flat_map(|h| &h.reading.letters) {
        if !names.contains(&name.as_str()) {
            names.push(name);
        }
    }
    names.sort_unstable();
    let dirs: Vec<(&str, String)> = names
        .iter()
        .map(|name| (*name, paths.direction(name)))
        .collect();
    let grounds = grounds(target, &dirs, heard)?;
    let whole: Vec<&Heard<'_>> = heard.iter().filter(|h| !h.reading.new_states).collect();

    let mut refused = Vec::new();
    let mut candidates = Vec::new();
    for name in names {
        let mut sorted = Sorted::measured(grounds.measured.get(name));
        for Heard { reading, block } in heard {
            for named in &block.blockers {
                if reading.name(named.candidate) != name {
                    continue;
                }
                sorted.judge(&grounds, named, name, reading);
            }
        }
        let said: Vec<bool> = whole.iter().filter_map(|h| h.calls_dull(name)).collect();
        let dull = !said.is_empty() && !said.contains(&false);
        let (particular, bolder) = told_of(&whole, name);
        candidates.push(json!({
            "name": name,
            "dull": dull,
            "particular": particular,
            "bolder": bolder,
            "blockers": sorted.blockers_json(),
            "parts": parts_of(heard, name),
        }));
        refused.append(&mut sorted.refused);
    }

    let preference = |h: &Heard<'_>, better: Option<char>, order: &[char]| {
        json!({
            "reading": h.reading.number,
            "better": better.map(|letter| h.reading.name(letter)),
            "order": h.reading.names(order),
        })
    };
    let orders: Vec<JsonValue> = whole
        .iter()
        .map(|h| preference(h, h.block.better, &h.block.order))
        .collect();
    let states: Vec<JsonValue> = target
        .states
        .iter()
        .map(|name| {
            let orders: Vec<JsonValue> = whole
                .iter()
                .flat_map(|h| {
                    h.block
                        .states
                        .iter()
                        .filter(|state| state.name == *name)
                        .map(|state| {
                            let mut told = preference(h, state.better, &state.order);
                            told["why"] = json!(state.why);
                            told
                        })
                })
                .collect();
            json!({ "name": name, "orders": orders })
        })
        .collect();
    Ok(json!({
        "candidates": candidates,
        "orders": orders,
        "states": states,
        "refused": refused,
        "remarks": remarks_of(heard),
    }))
}

/// Where each of `quotes` stands in the passages of a test pair.
pub(super) fn standings_in(
    held: &[surface_brief::HeldPassage],
    quote: &str,
) -> Option<Vec<Standing>> {
    let standings: Vec<Standing> = held
        .iter()
        .filter(|passage| passages::says(&passage.text, quote))
        .map(|passage| Standing {
            firm: passage.firm,
            lower_area: None,
        })
        .collect();
    (!standings.is_empty()).then_some(standings)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn firm(firm: bool) -> Standing {
        Standing {
            firm,
            lower_area: None,
        }
    }

    fn in_area() -> Standing {
        Standing {
            firm: false,
            lower_area: Some("charts".to_string()),
        }
    }

    #[test]
    fn a_rule_blocks_by_its_grade() {
        for (grade, standings, blocks) in [
            (Grade::Placeholder, vec![firm(false)], false),
            (Grade::Placeholder, vec![firm(true)], true),
            (Grade::Forming, vec![firm(false)], true),
            (Grade::Forming, vec![in_area()], false),
            (Grade::Settled, vec![in_area()], false),
            (Grade::Settled, vec![in_area(), firm(false)], true),
            (Grade::Settled, vec![], true),
        ] {
            assert_eq!(rule_refusal(grade, &standings).is_none(), blocks);
        }
    }

    #[test]
    fn the_worse_or_blocked_second_build_gives_way_to_a_clean_first() {
        let worse = Some(Against::Worse);
        let better = Some(Against::Better);
        for (round, against, blocked, first_blocked, kept) in [
            (Round::Second, worse, false, false, Round::First),
            (Round::Second, better, true, false, Round::First),
            (Round::Second, better, false, false, Round::Second),
            (Round::Second, worse, false, true, Round::Second),
            (Round::Change(1), worse, true, false, Round::Change(1)),
            (Round::First, worse, true, false, Round::First),
        ] {
            assert_eq!(keep(round, against, blocked, first_blocked), kept);
        }
    }

    #[test]
    fn only_the_first_round_asks_for_another_build() {
        let worse = Some(Against::Worse);
        for (round, dull, against, part, blocked, next) in [
            (Round::First, true, None, false, true, "bolder"),
            (Round::First, false, worse, false, false, "bolder"),
            (Round::First, false, None, true, false, "bolder"),
            (Round::First, false, None, false, true, "fix"),
            (Round::First, false, None, false, false, "done"),
            (Round::Second, true, worse, true, false, "done"),
            (Round::Second, false, None, false, true, "stop"),
            (Round::Change(1), true, worse, true, true, "stop"),
            (Round::After(0), false, None, false, false, "done"),
        ] {
            assert_eq!(next_step(round, dull, against, part, blocked), next);
        }
    }

    #[test]
    fn an_answer_that_changes_with_the_order_is_no_difference() {
        for (answers, said) in [
            (&[Some(true), Some(true)][..], Against::Better),
            (&[Some(false), Some(false)], Against::Worse),
            (&[Some(true), Some(false)], Against::NoDifference),
            (&[Some(true), None], Against::NoDifference),
            (&[Some(false)], Against::Worse),
        ] {
            assert_eq!(joined(answers), said);
        }
    }

    #[test]
    fn the_rounds_before_one_run_back_to_the_first() {
        let names = |round| {
            rounds_before(round)
                .iter()
                .map(ToString::to_string)
                .collect::<Vec<_>>()
        };
        assert!(names(Round::First).is_empty());
        assert_eq!(names(Round::Second), ["1"]);
        assert_eq!(names(Round::After(0)), ["2", "1"]);
        assert_eq!(names(Round::Change(1)), ["after-0", "2", "1"]);
        assert_eq!(names(Round::After(1)), ["change-1", "after-0", "2", "1"]);
    }

    #[test]
    fn a_layout_turns_the_order_round_and_keeps_new_states_apart() {
        let states = ["s1".to_string(), "s2".to_string()];
        let old = Source {
            name: BEFORE.to_string(),
            dir: String::new(),
            holds: BTreeSet::from(["s1".to_string()]),
        };
        let judged = [BUILD, PREVIOUS];
        let laid = lay_out("seed", &states, &judged, Some(&old), &judged[..1]);
        assert_eq!(
            laid,
            lay_out("seed", &states, &judged, Some(&old), &judged[..1])
        );
        assert_eq!(laid.len(), 3);
        let order = |reading: &Reading| {
            let names = reading.letters.iter().map(|(_, name)| name.clone());
            names.collect::<Vec<_>>()
        };
        let mut turned = order(&laid[1]);
        turned.reverse();
        assert_eq!(order(&laid[0]), turned);
        assert_eq!(laid[0].states, ["s1"]);
        assert!(laid[2].new_states);
        assert_eq!(laid[2].states, ["s2"]);
        assert_eq!(laid[2].letters, [('a', BUILD.to_string())]);

        let single = lay_out("seed", &states, &judged[..1], None, &judged[..1]);
        assert_eq!(single.len(), 1);
        assert_eq!(single[0].states, states);
    }

    #[test]
    fn a_seed_can_put_either_candidate_first() {
        let states = ["s".to_string()];
        let first: BTreeSet<String> = (0..32)
            .map(|n| {
                let laid = lay_out(&n.to_string(), &states, &[BUILD, PREVIOUS], None, &[BUILD]);
                laid[0].letters[0].1.clone()
            })
            .collect();
        assert_eq!(first.len(), 2);
    }
}
