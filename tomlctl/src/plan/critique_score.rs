//! `plan critique score`: what a critic said of the stored test pairs beside
//! the answers to them. The two readings of a pair are joined as a round's are.
//! It counts and judges nothing.

use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use anyhow::Result;
use serde_json::{Map, Value as JsonValue, json};

use super::claims::escapes;
use super::critique::{Against, Block, Grounds, NONE, joined, read_note, standings_in};
use super::emit::{PairBrief, captured_states};
use super::surface_round::{SIDES, pair_note, pair_sides};
use crate::capture;
use crate::cli::{CaptureCheckArgs, PlanCritiqueScoreArgs};
use crate::convert::toml_to_json;
use crate::errors::{ErrorKind, tagged_err};
use crate::generated::canonical_path;
use crate::io::{read_toml, repo_or_cwd_root};
use crate::output::{Rows, print_report};
use crate::ui_capture::CaptureCommand;

const ANSWERS: &str = "answers.toml";

struct Answer {
    pair: String,
    better: String,
    dull: BTreeSet<String>,
    wrong_part: BTreeSet<String>,
}

struct Planted {
    pair: String,
    broken: String,
}

/// How many of some agree.
#[derive(Default)]
struct Tally {
    agree: usize,
    of: usize,
}

impl Tally {
    fn count(&mut self, agrees: bool) {
        self.of += 1;
        self.agree += usize::from(agrees);
    }
}

pub(super) fn run(args: &PlanCritiqueScoreArgs) -> Result<()> {
    let root = repo_or_cwd_root()?;
    let path = root.join(&args.pairs).join(ANSWERS);
    let doc = toml_to_json(&read_toml(&path)?);
    let (answers, planted) = parse_answers(&doc).map_err(|reason| {
        let message = format!("{}: {reason}", path.display());
        tagged_err(ErrorKind::Validation, Some(path.clone()), message)
    })?;
    let set = Set {
        root,
        pairs: canonical_path(&args.pairs.to_string_lossy()),
        notes: args.notes.clone(),
    };

    let mut unread = Vec::new();
    let mut pairs = Vec::new();
    let (mut better, mut dull, mut parts) = Default::default();
    for answer in &answers {
        let said = Said::of(&set.readings(&answer.pair)?);
        let agrees = said.better == Some(answer.better.as_str());
        Tally::count(&mut better, agrees);
        let marked = |tally: &mut Tally, answer: &BTreeSet<String>, said: &BTreeSet<String>| {
            (!answer.is_empty()).then(|| {
                tally.count(answer == said);
                answer == said
            })
        };
        let dull_agrees = marked(&mut dull, &answer.dull, &said.dull);
        let parts_agree = marked(&mut parts, &answer.wrong_part, &said.wrong_part);
        pairs.push(json!({
            "pair": answer.pair,
            "agrees": agrees,
            "answer": {
                "better": answer.better,
                "dull": answer.dull,
                "wrong_part": answer.wrong_part,
            },
            "said": {
                "better": said.better,
                "dull": said.dull,
                "wrong_part": said.wrong_part,
            },
            "dull_agrees": dull_agrees,
            "wrong_part_agrees": parts_agree,
        }));
        unread.extend(said.unread);
    }

    let mut breaks = Vec::new();
    let (mut named, mut blocked) = (0, 0);
    for one in &planted {
        let readings = set.readings(&one.pair)?;
        let found = set.blocked_sides(&one.pair, &readings)?;
        let is_named = found.standing.contains(one.broken.as_str());
        let is_clean_blocked = found.named.iter().any(|side| *side != one.broken);
        named += usize::from(is_named);
        blocked += usize::from(is_clean_blocked);
        breaks.push(json!({
            "pair": one.pair,
            "broken": one.broken,
            "named": is_named,
            "clean_blocked": is_clean_blocked,
        }));
        unread.extend(Said::of(&readings).unread);
    }

    let tally = |t: &Tally| json!({ "agree": t.agree, "of": t.of });
    print_report(
        json!({
            "better": tally(&better),
            "dull": tally(&dull),
            "wrong_part": tally(&parts),
            "breaks": { "named": named, "of": planted.len() },
            "clean_sides": { "blocked": blocked, "of": planted.len() },
            "unread": unread,
            "planted": breaks,
            "pairs": pairs,
        }),
        Rows::Field("pairs"),
    )
}

/// The stored pairs and the notes a run over them left.
struct Set {
    root: PathBuf,
    pairs: String,
    notes: PathBuf,
}

/// One reading of a pair, with the side behind each letter.
struct PairReading {
    note: String,
    sides: [(char, &'static str); 2],
    states: Vec<String>,
    said: std::result::Result<Block, String>,
}

impl PairReading {
    fn side(&self, letter: char) -> &'static str {
        self.sides
            .iter()
            .find(|(l, _)| *l == letter)
            .map_or("", |(_, side)| side)
    }

    fn letter(&self, side: &str) -> char {
        self.sides
            .iter()
            .find(|(_, s)| *s == side)
            .map_or(' ', |(letter, _)| *letter)
    }
}

/// The sides of a pair a reading blocked.
struct Blocked {
    /// With a blocker a round would take.
    standing: BTreeSet<&'static str>,
    /// With any at all.
    named: BTreeSet<&'static str>,
}

impl Set {
    fn side_dir(&self, pair: &str, side: &str) -> String {
        format!("{}/{pair}/{side}", self.pairs)
    }

    fn readings(&self, pair: &str) -> Result<Vec<PairReading>> {
        let brief = PairBrief::read(&self.root.join(&self.pairs).join(pair))?;
        let folders: Vec<(char, String)> = SIDES
            .into_iter()
            .map(|side| (' ', self.side_dir(pair, side)))
            .collect();
        let shown = captured_states(
            &self.root,
            &folders,
            &brief.surface.states,
            &CaptureCommand::default(),
        )?;
        let states: Vec<String> = shown.into_iter().map(|state| state.name).collect();
        let notes = self.notes.to_string_lossy();
        Ok([1, 2]
            .into_iter()
            .filter_map(|number| {
                let sides = pair_sides(number)?;
                let note = pair_note(&notes, pair, number);
                let said = read_note(
                    &self.root.join(Path::new(&note)),
                    &sides.map(|(letter, _)| letter),
                    &states,
                    true,
                );
                Some(PairReading {
                    note,
                    sides,
                    states: states.clone(),
                    said,
                })
            })
            .collect())
    }

    fn blocked_sides(&self, pair: &str, readings: &[PairReading]) -> Result<Blocked> {
        let brief = PairBrief::read(&self.root.join(&self.pairs).join(pair))?;
        let mut measured = BTreeMap::new();
        for side in SIDES {
            let args = CaptureCheckArgs {
                dir: PathBuf::from(self.side_dir(pair, side)),
                state: readings.first().map_or(Vec::new(), |r| r.states.clone()),
                must_fit: brief
                    .surface
                    .states
                    .iter()
                    .filter(|state| state.must_fit)
                    .map(|state| state.name.clone())
                    .collect(),
                against: None,
            };
            measured.insert(side.to_string(), capture::measure(&self.root, &args)?);
        }
        let heard = || {
            readings
                .iter()
                .filter_map(|reading| Some((reading, reading.said.as_ref().ok()?)))
        };
        let grounds = Grounds {
            measured,
            must_haves: brief.surface.must_haves.clone(),
            grade: Some(brief.grade),
            quotes: heard()
                .flat_map(|(_, block)| block.blockers.iter().filter_map(|named| named.rule()))
                .map(|quote| (quote.to_string(), standings_in(&brief.passages, quote)))
                .collect(),
        };
        let mut blocked = Blocked {
            standing: BTreeSet::new(),
            named: BTreeSet::new(),
        };
        for (reading, block) in heard() {
            for named in &block.blockers {
                let side = reading.side(named.candidate);
                blocked.named.insert(side);
                if grounds.judge(named, side, &reading.states).is_ok() {
                    blocked.standing.insert(side);
                }
            }
        }
        Ok(blocked)
    }
}

/// What both readings of a pair say, nothing when either cannot be read: one
/// order alone cannot show that an answer holds.
struct Said {
    better: Option<&'static str>,
    dull: BTreeSet<String>,
    wrong_part: BTreeSet<String>,
    unread: Vec<JsonValue>,
}

impl Said {
    fn of(readings: &[PairReading]) -> Self {
        let mut unread = Vec::new();
        let mut heard = Vec::new();
        for reading in readings {
            match &reading.said {
                Ok(block) => heard.push((reading, block)),
                Err(reason) => unread.push(json!({ "note": reading.note, "reason": reason })),
            }
        }
        if !unread.is_empty() {
            return Self {
                better: None,
                dull: BTreeSet::new(),
                wrong_part: BTreeSet::new(),
                unread,
            };
        }
        let [one, two] = SIDES;
        let answers: Vec<Option<bool>> = heard
            .iter()
            .map(|(reading, block)| block.prefers(reading.letter(one), reading.letter(two)))
            .collect();
        let sides_where = |holds: &dyn Fn(&str) -> bool| -> BTreeSet<String> {
            SIDES
                .into_iter()
                .filter(|side| holds(side))
                .map(str::to_string)
                .collect()
        };
        Self {
            better: Some(match joined(&answers) {
                Against::Better => one,
                Against::Worse => two,
                Against::NoDifference => NONE,
            }),
            dull: sides_where(&|side| heard.iter().all(|(r, block)| block.is_dull(r.letter(side)))),
            wrong_part: sides_where(&|side| {
                let mut called = heard
                    .iter()
                    .map(|(r, block)| block.wrong_parts(r.letter(side)));
                let first = called.next().unwrap_or_default();
                let agreed = called.fold(first, |agreed, next| &agreed & &next);
                !agreed.is_empty()
            }),
            unread,
        }
    }
}

fn parse_answers(doc: &JsonValue) -> std::result::Result<(Vec<Answer>, Vec<Planted>), String> {
    let doc = doc.as_object().ok_or("not a table")?;
    if let Some(key) = doc
        .keys()
        .find(|key| !["answer", "break"].contains(&key.as_str()))
    {
        return Err(format!("unknown key `{key}`"));
    }
    let mut seen = BTreeSet::new();
    let mut pair = |entry: &Map<String, JsonValue>| {
        let pair = text(entry, "pair")?;
        if pair.is_empty() || escapes(&pair).is_some() {
            return Err(format!("`{pair}` is no pair's name"));
        }
        if !seen.insert(pair.clone()) {
            return Err(format!("pair `{pair}` is answered twice"));
        }
        Ok(pair)
    };
    let mut answers = Vec::new();
    for entry in entries(
        doc,
        "answer",
        &["pair", "better", "dull", "wrong_part", "by", "at"],
    )? {
        let pair = pair(entry)?;
        let better = text(entry, "better")?;
        if better != NONE {
            side(&better, &pair)?;
        }
        answers.push(Answer {
            better,
            dull: sides(entry, "dull", &pair)?,
            wrong_part: sides(entry, "wrong_part", &pair)?,
            pair,
        });
    }
    let mut planted = Vec::new();
    for entry in entries(doc, "break", &["pair", "broken"])? {
        let pair = pair(entry)?;
        let broken = text(entry, "broken")?;
        side(&broken, &pair)?;
        planted.push(Planted { pair, broken });
    }
    Ok((answers, planted))
}

fn entries<'a>(
    doc: &'a Map<String, JsonValue>,
    key: &str,
    known: &[&str],
) -> std::result::Result<Vec<&'a Map<String, JsonValue>>, String> {
    let wrong = || format!("`{key}` is not an array of tables");
    let Some(raw) = doc.get(key) else {
        return Ok(Vec::new());
    };
    raw.as_array()
        .ok_or_else(wrong)?
        .iter()
        .map(|entry| {
            let entry = entry.as_object().ok_or_else(wrong)?;
            match entry.keys().find(|key| !known.contains(&key.as_str())) {
                Some(unknown) => Err(format!("unknown key `{key}.{unknown}`")),
                None => Ok(entry),
            }
        })
        .collect()
}

fn text(entry: &Map<String, JsonValue>, key: &str) -> std::result::Result<String, String> {
    entry
        .get(key)
        .and_then(JsonValue::as_str)
        .map(str::to_string)
        .ok_or_else(|| format!("an entry has no `{key}` text"))
}

fn side(given: &str, pair: &str) -> std::result::Result<(), String> {
    if SIDES.contains(&given) {
        Ok(())
    } else {
        Err(format!(
            "pair `{pair}` names the side `{given}`, not {}",
            SIDES.join(" or ")
        ))
    }
}

fn sides(
    entry: &Map<String, JsonValue>,
    key: &str,
    pair: &str,
) -> std::result::Result<BTreeSet<String>, String> {
    let wrong = || format!("`{key}` of pair `{pair}` is not a list of sides");
    let Some(raw) = entry.get(key) else {
        return Ok(BTreeSet::new());
    };
    raw.as_array()
        .ok_or_else(wrong)?
        .iter()
        .map(|given| {
            let given = given.as_str().ok_or_else(wrong)?;
            side(given, pair)?;
            Ok(given.to_string())
        })
        .collect()
}
