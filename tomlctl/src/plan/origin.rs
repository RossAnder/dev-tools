//! Why a task row was added. A row's add entry, its `[[changes]]` entry with
//! field `*` and an empty `old`, carries a reason, and how that reason opens
//! says whether the plan asked for the row or a check minted it to repair the
//! milestone's work. The forms are written here and nowhere else.

use std::collections::BTreeSet;

use jiff::Timestamp;

use crate::tasks::schema::{Change, Store, TaskRow};
use crate::time::instant;

/// What a row was added for, as its milestone sees it. A round is `None` when
/// the reason names none that can be read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Origin {
    /// Work of the milestone's own: every reason that opens with no form below,
    /// or names another milestone.
    Planned,
    /// `gate <id> round <n>: `.
    Gate(Option<u32>),
    /// `gate <id> stopped: `, for a gate stopped on purpose.
    GateStopped,
    /// `reproduce <id> round <n>: `.
    Reproduce(Option<u32>),
    /// `visual <id> round <n>: `.
    Visual(Option<u32>),
    /// `look <id> round <n>: `, for the n-th change the user asked for at a
    /// finished look.
    Look(Option<u32>),
    /// `base <id>: `, for a failure the base already had.
    Base,
    /// `duplicates <id>: `.
    Duplicates,
}

impl Origin {
    pub(super) fn read(reason: &str, milestone: &str) -> Self {
        let Some((check, rest)) = reason.split_once(' ') else {
            return Origin::Planned;
        };
        let Some(rest) = rest.strip_prefix(milestone) else {
            return Origin::Planned;
        };
        if let Some(rest) = rest.strip_prefix(" round ") {
            let round = rest.split_once(": ").and_then(|(n, _)| n.parse().ok());
            return match check {
                "gate" => Origin::Gate(round),
                "reproduce" => Origin::Reproduce(round),
                "visual" => Origin::Visual(round),
                "look" => Origin::Look(round),
                _ => Origin::Planned,
            };
        }
        match check {
            "gate" if rest.starts_with(" stopped: ") => Origin::GateStopped,
            "base" if rest.starts_with(": ") => Origin::Base,
            "duplicates" if rest.starts_with(": ") => Origin::Duplicates,
            _ => Origin::Planned,
        }
    }

    /// The origin of `row`, by its newest add entry.
    pub(super) fn of(tasks: &Store, row: &TaskRow) -> Self {
        tasks
            .changes
            .iter()
            .rev()
            .find(|change| is_add(change) && change.r#ref == row.r#ref)
            .map_or(Origin::Planned, |added| {
                Origin::read(&added.reason, &row.milestone)
            })
    }

    /// Whether the row repairs the milestone's work rather than being part of it.
    pub(super) fn is_repair(self) -> bool {
        self != Origin::Planned
    }
}

fn is_add(change: &Change) -> bool {
    change.field == "*" && change.old.is_empty()
}

/// Every add entry of the store, those of rows since removed among them.
pub(super) fn add_entries(tasks: &Store) -> impl Iterator<Item = &Change> {
    tasks.changes.iter().filter(|change| is_add(change))
}

/// The add entries of the rows in `refs`.
pub(super) fn added_rows<'a>(
    tasks: &'a Store,
    refs: &'a BTreeSet<&str>,
) -> impl Iterator<Item = &'a Change> {
    add_entries(tasks).filter(|change| refs.contains(change.r#ref.as_str()))
}

/// When the latest of the rows in `refs` whose origin in `milestone` is
/// `wanted` was added.
pub(super) fn latest_added(
    tasks: &Store,
    refs: &BTreeSet<&str>,
    milestone: &str,
    wanted: impl Fn(Origin) -> bool,
) -> Option<Timestamp> {
    added_rows(tasks, refs)
        .filter(|change| wanted(Origin::read(&change.reason, milestone)))
        .filter_map(|change| change.at.as_ref().and_then(instant))
        .max()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_reason_is_read_by_how_it_opens() {
        for (reason, origin) in [
            ("gate A round 2: the suite failed", Origin::Gate(Some(2))),
            ("gate A round 2 - the suite failed", Origin::Gate(None)),
            ("gate A stopped: the wrong command", Origin::GateStopped),
            ("reproduce A round 1: F1 stands", Origin::Reproduce(Some(1))),
            ("visual A round 3: empty, overlap", Origin::Visual(Some(3))),
            ("look A round 1: denser rows", Origin::Look(Some(1))),
            ("visual A round two: overlap", Origin::Visual(None)),
            ("base A: cargo test", Origin::Base),
            ("duplicates A: one parser", Origin::Duplicates),
        ] {
            assert_eq!(Origin::read(reason, "A"), origin, "{reason}");
            assert!(origin.is_repair(), "{reason}");
        }
        for reason in [
            "",
            "gate",
            "cleanup: B-1",
            "replan: a new row",
            "gate B round 1: another milestone's",
            "gate AB round 1: another milestone's",
            "duplicates AB: another milestone's",
            "base schema: add the column",
            "gate A is slow",
            "tidy A round 1: no such check",
        ] {
            assert_eq!(Origin::read(reason, "A"), Origin::Planned, "{reason}");
        }
    }
}
