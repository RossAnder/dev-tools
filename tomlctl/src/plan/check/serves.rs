//! `plan/milestone-unserved`, `plan/serves-unknown` and
//! `plan/criteria-unnumbered`: what each milestone works towards, held against
//! the success criteria the brief numbers.
//!
//! A criterion is a bullet opening `S<n>:`, outside fenced blocks and HTML
//! comments. An approved plan whose brief numbers none was planned without ids,
//! so it raises none of the three. Neither does a brief with no success
//! criteria, which `plan/brief-section-empty` already reports.

use std::collections::BTreeSet;

use super::{Outline, body_is_filled, error, strip_comments};
use crate::plan::store::BRIEF_FILE;
use crate::tasks::finding::{Finding, WARNING, quoted_list};
use crate::tasks::markdown::FenceState;
use crate::tasks::schema::Store;
use crate::tasks::slug::derive_ref;

const CRITERIA_SECTION: &str = "Success criteria";

pub(super) fn serves_findings(brief: &str, tasks: &Store, approved: bool) -> Vec<Finding> {
    let outline = Outline::of_brief(brief);
    let Some((_, section)) = outline.section(&derive_ref(CRITERIA_SECTION)) else {
        return Vec::new();
    };
    let body = section[1..].join("\n");
    if !body_is_filled(&body) {
        return Vec::new();
    }
    let criteria = criterion_ids(&body);
    if approved && criteria.is_empty() {
        return Vec::new();
    }

    let mut findings = Vec::new();
    if criteria.is_empty() {
        findings.push(Finding {
            class: "plan/criteria-unnumbered",
            severity: WARNING,
            ids: Vec::new(),
            detail: format!(
                "`{BRIEF_FILE}` numbers no criterion under `{CRITERIA_SECTION}`; open each \
                 bullet with an id, such as `- S1: <criterion>`"
            ),
        });
    }
    for milestone in &tasks.milestones {
        let rows = || -> Vec<u32> {
            let ids: BTreeSet<u32> = tasks
                .items
                .iter()
                .filter(|row| row.milestone == milestone.id)
                .map(|row| row.id)
                .collect();
            ids.into_iter().collect()
        };
        if milestone.serves.is_empty() && milestone.support.trim().is_empty() {
            findings.push(Finding {
                class: "plan/milestone-unserved",
                severity: WARNING,
                ids: rows(),
                detail: format!(
                    "milestone `{}` names no success criterion it serves and is not marked as \
                     support work",
                    milestone.id
                ),
            });
        }
        let unknown: Vec<&String> = milestone
            .serves
            .iter()
            .filter(|id| !criteria.contains(id.as_str()))
            .collect();
        if !unknown.is_empty() {
            findings.push(error(
                "plan/serves-unknown",
                rows(),
                format!(
                    "milestone `{}` serves {}, which `{BRIEF_FILE}` does not number under \
                     `{CRITERIA_SECTION}`",
                    milestone.id,
                    quoted_list(&unknown, "")
                ),
            ));
        }
    }
    findings
}

fn criterion_ids(body: &str) -> BTreeSet<String> {
    let body = strip_comments(body);
    let mut fence = FenceState::default();
    body.lines()
        .filter(|line| !fence.consume(line))
        .filter_map(criterion_id)
        .map(str::to_string)
        .collect()
}

/// The `S<n>` a bullet line opens with, before its colon.
fn criterion_id(line: &str) -> Option<&str> {
    let text = line
        .trim_start()
        .strip_prefix(['-', '*', '+'])?
        .strip_prefix([' ', '\t'])?
        .trim_start();
    let (id, _) = text.split_once(':')?;
    let number = id.strip_prefix('S')?;
    (!number.is_empty() && number.bytes().all(|byte| byte.is_ascii_digit())).then_some(id)
}

#[cfg(test)]
mod tests {
    use super::{criterion_id, criterion_ids};

    #[test]
    fn a_criterion_is_a_bullet_opening_with_its_id() {
        assert_eq!(
            criterion_id("- S3: a run resumes after a restart"),
            Some("S3")
        );
        assert_eq!(criterion_id("* S12: wide"), Some("S12"));
        for line in [
            "S3: no bullet",
            "-S3: no space",
            "- S: no number",
            "- S3 no colon",
            "- s3: lower case",
            "- S3a: not a number",
            "- A retry waits, as S3: says",
        ] {
            assert_eq!(criterion_id(line), None, "{line}");
        }
    }

    #[test]
    fn a_criterion_in_a_comment_or_a_fence_is_not_counted() {
        let body = "- S1: kept\n<!-- - S2: an example\n- S3: another -->\n```\n- S4: code\n```\n\
                    - S5: kept";
        let ids: Vec<String> = criterion_ids(body).into_iter().collect();
        assert_eq!(ids, ["S1", "S5"]);
    }
}
