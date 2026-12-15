//! Content-derived identity: the fingerprint of a wording, and the `B-<hex>`
//! id minted once from an item's birth wording.
//!
//! Collision widening is ordered by fingerprint, never by insertion order, so
//! two worktrees resolve the same collision the same way. Only the row being
//! minted is ever assigned an id: a stored row keeps the id it was written
//! with, because `evidence::dir_for` keys its drop-box on that id and a
//! reassignment would orphan the captured bytes. A stored id therefore need
//! not be a prefix of any fingerprint its row holds, and an id still taken
//! once the order has been applied widens further.

use std::collections::BTreeSet;

use sha2::{Digest, Sha256};
use toml::Value as TomlValue;

use crate::backlog::normalise::normalise;
use crate::backlog::schema::{
    ARRAY_BACKLOG, ARRAY_COMPACTED, FIELD_FINGERPRINTS, FIELD_ID, FIELD_STATUS, is_live,
};
use crate::integrity::hex_lower;
use crate::io::items_array;

const ID_PREFIX: &str = "B-";

/// Hex widths an id may take, narrowest first. 8 hex is 32 bits, which
/// collides in a store of this size only by accident; the wider ones are a
/// backstop, ending at the whole fingerprint.
const ID_WIDTHS: [usize; 5] = [8, 10, 12, 14, 16];

/// Fingerprint of one wording of an item: `area` verbatim and `summary`
/// through `normalise`. `kind` is left out, so re-sorting an item never
/// changes what it is known by. A summary `normalise` empties is hashed
/// trimmed instead, or all such summaries in an area would be one item.
pub(crate) fn fingerprint(area: &str, summary: &str) -> String {
    let normalised = normalise(summary);
    let wording = if normalised.is_empty() {
        summary.trim()
    } else {
        &normalised
    };
    fingerprint_hex([area, wording])
}

/// The leading 8 bytes of the SHA-256 of `values` joined with `|`, as 16
/// lowercase hex chars. Values are hashed verbatim; the separator sits only
/// between values.
fn fingerprint_hex<'a>(values: impl IntoIterator<Item = &'a str>) -> String {
    let mut h = Sha256::new();
    for (i, value) in values.into_iter().enumerate() {
        if i > 0 {
            h.update(b"|");
        }
        h.update(value.as_bytes());
    }
    hex_lower(&h.finalize()[..8])
}

/// The id a new row born as `birth` takes in `doc`.
pub(crate) fn mint_id(doc: &TomlValue, birth: &str) -> String {
    let rows = || {
        [ARRAY_BACKLOG, ARRAY_COMPACTED]
            .into_iter()
            .flat_map(|array| items_array(doc, array))
    };
    let births = rows().filter_map(|row| fingerprints_of(row).next());
    let taken = rows().filter_map(|row| row.get(FIELD_ID)?.as_str());
    derive_id(birth, &births.collect(), &taken.collect())
}

/// The index in `array` of the first row known by `fingerprint`, whichever of
/// its wordings that digests.
pub(crate) fn position_of(doc: &TomlValue, array: &str, fingerprint: &str) -> Option<usize> {
    items_array(doc, array)
        .iter()
        .position(|row| fingerprints_of(row).any(|held| held == fingerprint))
}

/// The index in `[[backlog]]` of the row a capture known by `fingerprint`
/// folds onto: the first live one, else the first of any status. Several rows
/// may hold one fingerprint in a store converted from the old format.
pub(crate) fn position_to_fold(doc: &TomlValue, fingerprint: &str) -> Option<usize> {
    items_array(doc, ARRAY_BACKLOG)
        .iter()
        .position(|row| {
            row.get(FIELD_STATUS)
                .and_then(TomlValue::as_str)
                .is_some_and(is_live)
                && fingerprints_of(row).any(|held| held == fingerprint)
        })
        .or_else(|| position_of(doc, ARRAY_BACKLOG, fingerprint))
}

/// Every fingerprint `row` is known by, the birth one first.
pub(crate) fn fingerprints_of(row: &TomlValue) -> impl Iterator<Item = &str> {
    row.get(FIELD_FINGERPRINTS)
        .and_then(TomlValue::as_array)
        .into_iter()
        .flatten()
        .filter_map(TomlValue::as_str)
}

/// The id `birth` takes among rows whose birth fingerprints are `births` and
/// whose ids are `taken`.
///
/// Widening is decided by a total order over the fingerprints: of those
/// sharing a prefix, the lexicographically smallest keeps that width and the
/// rest widen. An insertion-order tie-break instead hands two worktrees
/// mirror-image assignments for the same pair. A prefix the order grants but
/// some row already holds as its id is passed over as well.
fn derive_id(birth: &str, births: &BTreeSet<&str>, taken: &BTreeSet<&str>) -> String {
    let mut id = String::new();
    for width in ID_WIDTHS {
        let prefix = prefix_of(birth, width);
        id = format!("{ID_PREFIX}{prefix}");
        let outranked = births
            .iter()
            .any(|other| *other < birth && prefix_of(other, width) == prefix);
        if !outranked && !taken.contains(id.as_str()) {
            break;
        }
    }
    id
}

/// Leading `width` bytes, or the whole string when it is shorter. `get`
/// rather than a slice so a fingerprint that is somehow not ASCII hex cannot
/// panic on a char boundary.
fn prefix_of(fingerprint: &str, width: usize) -> &str {
    fingerprint.get(..width).unwrap_or(fingerprint)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fingerprint_hex_joins_any_arity_with_a_single_separator() {
        assert_eq!(fingerprint_hex(["a", "b", "c"]), "a52dd81bfd5e4e66");
        assert_eq!(fingerprint_hex(["", "", ""]), "565d240f5343e625");
    }

    /// Digests computed outside this crate, with
    /// `printf '<area>|<normalised summary>' | sha256sum | cut -c1-16`, so a
    /// change to the field order, the separator or the truncation cannot
    /// silently re-key the store. The accented summary is "caf latte" to the
    /// byte pipeline and "café latte" to a char one.
    #[test]
    fn fingerprint_covers_area_and_the_normalised_summary() {
        let digest = "1a8f8a22971aa4cc";
        for summary in [
            "guard write path refuses symlinked leaf",
            "  GUARD_WRITE_PATH refuses, a symlinked leaf!! ",
        ] {
            assert_eq!(fingerprint("tomlctl/src/io.rs", summary), digest);
        }
        assert_eq!(fingerprint("tomlctl/src", "Café latte"), "d8e8ce826e8d8f5f");
        assert_eq!(fingerprint("", ""), "cbe5cfdf7c2118a9");
    }

    #[test]
    fn summaries_without_an_ascii_content_word_keep_fingerprints_of_their_own() {
        let wordings = ["修复登录", "更新文档", "to be", "!!", ""];
        let distinct: BTreeSet<String> = wordings.iter().map(|w| fingerprint("src", w)).collect();
        assert_eq!(distinct.len(), wordings.len());
        assert_eq!(
            fingerprint("src", "  修复登录 "),
            fingerprint("src", "修复登录")
        );
        assert_eq!(fingerprint("", "   "), fingerprint("", ""));
    }

    #[test]
    fn an_uncontested_id_is_the_eight_hex_prefix() {
        assert_eq!(
            ranked("0123456789abcdef", &["ffffffffffffffff"]),
            "B-01234567"
        );
    }

    /// The id `birth` takes by the order alone, no prefix being taken.
    fn ranked(birth: &str, births: &[&str]) -> String {
        derive_id(birth, &births.iter().copied().collect(), &BTreeSet::new())
    }

    /// Re-deriving a row already in the store must not widen: the row's own
    /// fingerprint is not a competitor with itself.
    #[test]
    fn a_row_does_not_collide_with_itself() {
        assert_eq!(
            ranked("0123456789abcdef", &["0123456789abcdef"]),
            "B-01234567"
        );
    }

    /// The load-bearing property: which of a colliding pair widens is fixed by
    /// the fingerprint order, so both insertion orders reach the same
    /// assignment. An insertion-order tie-break inverts the second block.
    #[test]
    fn the_larger_fingerprint_widens_whichever_is_stored_first() {
        let smaller = "0123456789abcdef";
        let larger = "01234567ffffffff";

        // Smaller minted first.
        assert_eq!(ranked(smaller, &[]), "B-01234567");
        assert_eq!(ranked(larger, &[smaller]), "B-01234567ff");

        // Larger minted first: it takes the short id alone, and the smaller
        // one arriving after still ranks ahead of it.
        assert_eq!(ranked(larger, &[]), "B-01234567");
        assert_eq!(ranked(smaller, &[larger]), "B-01234567");

        // Both stored: one assignment, reached from either direction.
        assert_eq!(ranked(smaller, &[smaller, larger]), "B-01234567");
        assert_eq!(ranked(larger, &[smaller, larger]), "B-01234567ff");
    }

    #[test]
    fn a_ten_hex_collision_widens_to_twelve() {
        let smaller = "0123456789abcdef";
        let larger = "0123456789ffffff";
        assert_eq!(ranked(smaller, &[larger]), "B-01234567");
        assert_eq!(ranked(larger, &[smaller]), "B-0123456789ff");
    }

    /// The stored ids are prefixes of no fingerprint their rows hold, as an
    /// item minted under an earlier fingerprint leaves them.
    const STORED: &str = r#"
[[backlog]]
id = "B-01234567"
fingerprints = ["aaaaaaaaaaaaaaaa", "bbbbbbbbbbbbbbbb"]

[[backlog]]
id = "B-89abcdef"

[[compacted]]
id = "B-0123456789"
fingerprints = ["cccccccccccccccc"]
"#;

    #[test]
    fn an_id_any_live_or_compacted_row_holds_is_widened_past() {
        let doc: TomlValue = toml::from_str(STORED).unwrap();
        assert_eq!(mint_id(&doc, "0123456789abcdef"), "B-0123456789ab");
        assert_eq!(mint_id(&doc, "89abcdef01234567"), "B-89abcdef01");
        assert_eq!(mint_id(&doc, "ffffffffffffffff"), "B-ffffffff");
    }

    #[test]
    fn a_row_is_found_by_any_of_its_fingerprints() {
        let doc: TomlValue = toml::from_str(STORED).unwrap();
        for held in ["aaaaaaaaaaaaaaaa", "bbbbbbbbbbbbbbbb"] {
            assert_eq!(position_of(&doc, ARRAY_BACKLOG, held), Some(0), "{held}");
        }
        assert_eq!(position_of(&doc, ARRAY_BACKLOG, "cccccccccccccccc"), None);
        assert_eq!(
            position_of(&doc, ARRAY_COMPACTED, "cccccccccccccccc"),
            Some(0)
        );
    }

    #[test]
    fn a_capture_folds_onto_a_live_row_before_an_earlier_decided_one() {
        let store = |statuses: &[&str]| -> TomlValue {
            let rows: String = statuses
                .iter()
                .map(|s| format!("[[backlog]]\nfingerprints = [\"aa\"]\nstatus = \"{s}\"\n"))
                .collect();
            toml::from_str(&rows).unwrap()
        };
        for (statuses, folded) in [
            (&["dismissed", "open", "open"][..], 1),
            (&["resolved", "promoted"], 1),
            (&["dismissed", "resolved"], 0),
        ] {
            let found = position_to_fold(&store(statuses), "aa");
            assert_eq!(found, Some(folded), "{statuses:?}");
        }
        assert_eq!(position_to_fold(&store(&["open"]), "bb"), None);
    }
}
