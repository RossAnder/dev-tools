//! The rounds a surface is judged in: their names, which of them a task opens,
//! and where each keeps its captures, its readings and its notes. Every path is
//! relative to the repository root and written with `/`.

use std::fmt;
use std::path::Path;

use super::claims::{FlowPaths, escapes};
use super::holders::run_dir;
use super::origin::Origin;
use crate::generated::canonical_path;
use crate::tasks::schema::{Store, TaskRow};

/// The most candidates a round holds, `a` to `d`.
pub(super) const LETTERS: [char; 4] = ['a', 'b', 'c', 'd'];
/// The two sides of a test pair, each the name of its folder.
pub(super) const SIDES: [&str; 2] = ["one", "two"];
/// The folder every test pair stands under.
const PAIRS_DIR: &str = "pairs";
const READING: &str = "reading-";
const AFTER: &str = "after";
const CHANGE: &str = "change";
/// The words a numbered round's name begins with, `-<n>` after them.
pub(super) const NUMBERED: [&str; 2] = [CHANGE, AFTER];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Round {
    /// The directions drawn while planning, beside today's screen.
    Directions,
    /// A builder's first and second build.
    First,
    Second,
    /// The capture after the gate, `0` at the first finished look and one more
    /// for each look that asked for a change.
    After(u32),
    /// The build that answers the n-th change the user asked for.
    Change(u32),
}

impl Round {
    /// Every name [`Round::parse`] takes, as a refusal lists them.
    pub(super) const NAMES: &str = "directions, 1, 2, after-<n> or change-<n>";

    /// `None` for a name no round has.
    pub(super) fn parse(name: &str) -> Option<Self> {
        let round = match name {
            "directions" => Round::Directions,
            "1" => Round::First,
            "2" => Round::Second,
            _ => {
                let (word, n) = name.split_once('-')?;
                let n = n.parse().ok()?;
                match word {
                    AFTER => Round::After(n),
                    CHANGE if n > 0 => Round::Change(n),
                    _ => return None,
                }
            }
        };
        // `after-01` would be a second name for `after-1`.
        (round.to_string() == name).then_some(round)
    }
}

impl fmt::Display for Round {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Round::Directions => f.write_str("directions"),
            Round::First => f.write_str("1"),
            Round::Second => f.write_str("2"),
            Round::After(n) => write!(f, "{AFTER}-{n}"),
            Round::Change(n) => write!(f, "{CHANGE}-{n}"),
        }
    }
}

/// The rounds the builder of `row` opens: the one its change was minted for, or
/// the two every other builder has.
pub(super) fn rounds_opened_by(tasks: &Store, row: &TaskRow) -> Vec<Round> {
    match Origin::of(tasks, row) {
        Origin::Look(Some(n)) if n > 0 => vec![Round::Change(n)],
        _ => vec![Round::First, Round::Second],
    }
}

/// Where one surface's captures and notes are kept.
pub(super) struct SurfacePaths<'a> {
    pub(super) slug: &'a str,
    pub(super) milestone: &'a str,
    pub(super) surface: &'a str,
}

impl SurfacePaths<'_> {
    fn within(&self, name: &str) -> String {
        let SurfacePaths {
            slug,
            milestone,
            surface,
        } = self;
        format!("{}/ui/{milestone}/{surface}/{name}", run_dir(slug))
    }

    /// The capture of the screen the surface replaces.
    pub(super) fn before(&self) -> String {
        self.within("before")
    }

    /// The capture after the gate.
    pub(super) fn after_gate(&self) -> String {
        self.within("final")
    }

    pub(super) fn round(&self, round: Round) -> String {
        self.within(&format!("round-{round}"))
    }

    /// The diff of the builder's own files as the round captured them.
    pub(super) fn patch(&self, round: Round) -> String {
        format!("{}/changes.patch", self.round(round))
    }

    /// What was made of the round's readings, there once it is read.
    pub(super) fn critique(&self, round: Round) -> String {
        format!("{}/critique.json", self.round(round))
    }

    /// Which candidate is behind each letter. No critic is told of it.
    pub(super) fn key(&self, round: Round) -> String {
        format!("{}/key.toml", self.round(round))
    }

    /// The capture of one direction, or of the present screen as `today`.
    pub(super) fn direction(&self, name: &str) -> String {
        format!("{}/{name}", self.round(Round::Directions))
    }

    /// One folder per candidate, named by its letter.
    pub(super) fn reading(&self, round: Round, reading: u32) -> String {
        format!("{}/{READING}{reading}", self.round(round))
    }

    /// The note the critic writes on one reading.
    pub(super) fn note(&self, round: Round, reading: u32) -> String {
        let SurfacePaths {
            slug,
            milestone,
            surface,
        } = self;
        let notes = FlowPaths::new(slug).run_notes_dir;
        let stem = note_stem(milestone, surface);
        format!("{notes}ui-{stem}-{round}-{reading}.md")
    }
}

fn note_stem(milestone: &str, surface: &str) -> String {
    format!("{milestone}-{surface}")
}

/// Whether some round of `one` and some round of `other`, each a milestone and
/// its surface, have their critic's notes at one path.
pub(super) fn share_a_note(one: (&str, &str), other: (&str, &str)) -> bool {
    let [one, other] = [one, other].map(|(milestone, surface)| note_stem(milestone, surface));
    let is_round_of = |long: &str, short: &str| {
        long.strip_prefix(short)
            .and_then(|rest| rest.strip_prefix('-'))
            .is_some_and(|word| NUMBERED.contains(&word))
    };
    one == other || is_round_of(&one, &other) || is_round_of(&other, &one)
}

/// Whether a folder of a round called `name` holds a reading, so that it is no
/// direction.
pub(super) fn is_reading(name: &str) -> bool {
    name.strip_prefix(READING)
        .is_some_and(|number| number.parse::<u32>().is_ok())
}

/// The candidates laid out in the reading at `dir`, each letter with its folder.
pub(super) fn candidates(root: &Path, dir: &str) -> Vec<(char, String)> {
    LETTERS
        .into_iter()
        .map(|letter| (letter, format!("{dir}/{letter}")))
        .filter(|(_, folder)| root.join(folder).is_dir())
        .collect()
}

/// The side of a test pair behind each letter: reading 2 swaps them, and there
/// is no other reading.
pub(super) fn pair_sides(reading: u32) -> Option<[(char, &'static str); 2]> {
    let [one, two] = SIDES;
    match reading {
        1 => Some([('a', one), ('b', two)]),
        2 => Some([('a', two), ('b', one)]),
        _ => None,
    }
}

/// The name the answers call the pair at `dir` by, its path below `pairs/`, as
/// `07` or `breaks/2`. `None` when it stands under no such folder.
pub(super) fn pair_name(dir: &str) -> Option<String> {
    let path = canonical_path(dir);
    let segments: Vec<&str> = path.split('/').collect();
    let at = segments.iter().rposition(|segment| *segment == PAIRS_DIR)?;
    let name = segments[at + 1..].join("/");
    (!name.is_empty() && escapes(&name).is_none()).then_some(name)
}

/// The note on one reading of the test pair `pair`, under the folder `out`.
pub(super) fn pair_note(out: &str, pair: &str, reading: u32) -> String {
    format!("{}/{pair}-{reading}.md", canonical_path(out))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_round_is_read_by_the_one_name_it_has() {
        for (name, round) in [
            ("directions", Round::Directions),
            ("1", Round::First),
            ("2", Round::Second),
            ("after-0", Round::After(0)),
            ("after-12", Round::After(12)),
            ("change-1", Round::Change(1)),
        ] {
            assert_eq!(Round::parse(name), Some(round), "{name}");
            assert_eq!(round.to_string(), name);
        }
        for name in [
            "", "0", "3", "01", "after", "after-", "after-01", "after-+1", "change-0", "Change-1",
            "../1",
        ] {
            assert_eq!(Round::parse(name), None, "{name}");
        }
    }

    #[test]
    fn a_pair_is_named_by_its_path_below_the_pairs() {
        for (dir, name) in [
            ("claude/skills/ui-critique/pairs/07", Some("07")),
            ("./x/pairs/breaks/2/", Some("breaks/2")),
            ("/tmp/pairs/old/pairs/03", Some("03")),
            ("x/pairs/", None),
            ("x/07", None),
            ("x/pairs/../07", None),
        ] {
            assert_eq!(pair_name(dir).as_deref(), name, "{dir}");
        }
        assert_eq!(
            pair_note("runs/set/", "breaks/2", 1),
            "runs/set/breaks/2-1.md"
        );
    }
}
