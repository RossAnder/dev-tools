//! Which states of a capture are the same as in an earlier one, so that a
//! judgement already made of them still holds.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use anyhow::Result;

use super::picture::{Unseen, unseen_difference};
use super::{Entry, GEOMETRY, Measured, Report, StateFiles, read_states, state_files};

/// The states of `names` that look the same in `against`, an earlier capture
/// directory: the picture differs in nothing a person would see, the grid holds
/// the same bytes and the `geometry.json` value is equal. Whatever cannot be
/// compared is left out, since calling it unchanged would keep a judgement
/// nobody made of it.
pub(super) fn unchanged(
    names: &BTreeSet<&str>,
    files: &BTreeMap<String, StateFiles>,
    geometry: &Measured,
    against: &Path,
    report: &mut Report,
) -> Result<Vec<String>> {
    let earlier_files = state_files(against)?;
    let earlier_geometry = match read_states(&against.join(GEOMETRY)) {
        Ok(Some(states)) => Measured::States(states),
        Ok(None) => Measured::Absent,
        Err(reason) => {
            // Told only: the capture being judged is not at fault for it.
            let detail = format!(
                "the one to compare with is unreadable, so no state is unchanged: {reason}"
            );
            report
                .evidence
                .push(Entry::new("", "not-read", GEOMETRY, detail));
            Measured::Unreadable
        }
    };
    let mut same = Vec::new();
    for &name in names {
        let (Some(now), Some(then)) = (files.get(name), earlier_files.get(name)) else {
            continue;
        };
        if !same_geometry(name, now.picture.is_some(), geometry, &earlier_geometry)
            || !same_bytes(now.grid.as_deref(), then.grid.as_deref())
        {
            continue;
        }
        match (&now.picture, &then.picture) {
            (None, None) => {}
            (Some(now), Some(then)) => {
                let Some(Unseen { pixels, shades }) = unseen_difference(now, then) else {
                    continue;
                };
                if pixels > 0 {
                    let detail = format!(
                        "taken as unchanged: pixels that differ from the earlier picture: \
                         {pixels}, by at most {shades} of 255 shades"
                    );
                    let file = format!("{name}.png");
                    report
                        .evidence
                        .push(Entry::new(name, "faint-difference", &file, detail));
                }
            }
            _ => continue,
        }
        same.push(name.to_string());
    }
    Ok(same)
}

fn same_geometry(name: &str, is_picture: bool, now: &Measured, then: &Measured) -> bool {
    let value = |measured: &Measured| match measured {
        Measured::Unreadable => None,
        Measured::Absent => Some(None),
        Measured::States(states) => Some(states.get(name).cloned()),
    };
    match (value(now), value(then)) {
        // Only a grid may go unmeasured.
        (Some(None), Some(None)) => !is_picture,
        (Some(now), Some(then)) => now == then,
        _ => false,
    }
}

/// Whether both files are absent, or both can be read and hold the same bytes.
fn same_bytes(now: Option<&Path>, then: Option<&Path>) -> bool {
    match (now, then) {
        (None, None) => true,
        (Some(now), Some(then)) => {
            matches!((fs::read(now), fs::read(then)), (Ok(a), Ok(b)) if a == b)
        }
        _ => false,
    }
}
