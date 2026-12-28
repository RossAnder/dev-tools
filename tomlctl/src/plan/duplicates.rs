//! `plan duplicates`: what each milestone's duplicate check found, what became
//! of it, what it cost and what later reviews still found, how large the
//! milestone's change is, and the folders a larger cleanup is due for. It reads
//! the stored duplicates, the run rows, the gate rounds, the flow's code reviews
//! and the milestone's commits, and writes nothing.
//!
//! A figure whose source is missing is `None` here, `null` in the digest and
//! said to be missing in the lines, never 0. A missing size has no line, and a
//! missing `own` count is left out of both the lines and the digest.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::Result;
use serde_json::{Value as JsonValue, json};

use super::change_size::{ChangeSize, percent};
use super::checkpoint::{CLEANUP_SUPPORT, first_launch, implement_step, stamps_of};
use super::claims::owns;
use super::emit::load_milestone_store;
use super::origin::Origin;
use super::schema::{PlanStore, Run, RunState};
use super::schema_duplicates::{Counts, DuplicateCheck, DuplicateSource};
use super::stage::{DUPLICATES_PREFIX, SURVEY_PREFIX};
use super::store;
use crate::cli::{PlanDuplicatesArgs, ReadIntegrityArgs};
use crate::errors::refusal as refuse;
use crate::generated::canonical_path;
use crate::io::repo_or_cwd_root;
use crate::output::{print_json_line, print_text};
use crate::review::bounds::{self, DuplicationReview, folder_of};
use crate::review::{load_review_store, resolve_review_store};
use crate::tasks::schema::Store;
use crate::time::instant;

/// The copies of older shipped code one check must name to trip a larger
/// cleanup, wherever they are.
const CHECK_COPIES: usize = 6;
/// How many of those must have a copy directly in one folder.
const CHECK_COPIES_IN_FOLDER: usize = 4;
/// The undecided duplication findings of one code review directly in one folder
/// that trip a larger cleanup.
const REVIEW_FINDINGS_IN_FOLDER: usize = 4;

/// The `--for` vocabulary, shared by validation and the capabilities report.
pub(crate) const DUPLICATES_ROLES: &[&str] = &["human", "digest"];

struct Figures<'a> {
    milestone: &'a str,
    counts: Option<Counts>,
    /// `None` when no check is recorded, or it found no duplicate, or one of its
    /// duplicates lacks `own`.
    own: Option<usize>,
    check_s: Option<i64>,
    /// `Some(0)` when the check called for no fix.
    fix_s: Option<i64>,
    /// Whether a fix run also held rows the check did not mint.
    fix_shared: bool,
    /// Check and fix time as a percentage of the time to the first gate round.
    share: Option<i64>,
    /// `None` when no finished code review covers the milestone.
    later: Option<usize>,
    /// `None` when no row is stamped or git cannot read a stamped commit.
    size: Option<ChangeSize>,
}

enum Cause<'a> {
    Check { milestone: &'a str },
    Review { run: &'a str },
}

struct Due<'a> {
    folder: String,
    count: usize,
    cause: Cause<'a>,
}

pub(super) fn run(args: PlanDuplicatesArgs) -> Result<()> {
    let PlanDuplicatesArgs {
        target,
        milestone,
        for_role,
        integrity,
    } = args;
    if !DUPLICATES_ROLES.contains(&for_role.as_str()) {
        return Err(refuse(format!(
            "unknown `--for` value `{for_role}`: expected one of {}",
            DUPLICATES_ROLES.join(", ")
        )));
    }
    let digest = for_role == "digest";
    let slug = target.slug.as_str();
    let lenient = ReadIntegrityArgs {
        verify_integrity: integrity.verify_integrity,
        strict_read: false,
    };
    let plan = store::load(&store::resolve(slug)?, &lenient)?;
    let tasks = match &milestone {
        Some(id) => load_milestone_store(slug, id, integrity.verify_integrity)?,
        None => store::load_tasks(slug, integrity.verify_integrity)?,
    };
    let root = repo_or_cwd_root()?;
    let review = resolve_review_store(Some(slug), None)?;
    let reviews = if review.path.is_file() {
        bounds::duplication_reviews(
            &root,
            &load_review_store(&review.path, &lenient)?,
            &bounds::flow_stamps(slug)?,
        )?
    } else {
        Vec::new()
    };

    let figures: Vec<Figures> = tasks
        .milestones
        .iter()
        .map(|spec| spec.id.as_str())
        .filter(|id| milestone.as_deref().is_none_or(|wanted| wanted == *id))
        .map(|id| figures(&root, &plan, &tasks, &reviews, id))
        .collect();
    let due = due(&plan, &tasks, &reviews);
    if digest {
        print_json_line(&as_json(&figures, due.as_deref()))
    } else {
        print_text(&as_lines(&figures, due.as_deref()))
    }
}

fn figures<'a>(
    root: &Path,
    plan: &PlanStore,
    tasks: &Store,
    reviews: &[DuplicationReview],
    milestone: &'a str,
) -> Figures<'a> {
    let check = checks(plan).find(|check| check.milestone == milestone);
    let counts = check.map(DuplicateCheck::counts);
    let check_s = check_time(plan, milestone);
    let (fix_s, fix_shared) = fix_time(plan, tasks, milestone, counts.as_ref());
    let share = check_s
        .zip(fix_s)
        .zip(time_to_gate(plan, milestone))
        .and_then(|((check, fix), total)| percent(check + fix, total));
    Figures {
        milestone,
        counts,
        own: check.and_then(DuplicateCheck::own_shipped),
        check_s,
        fix_s,
        fix_shared,
        share,
        later: later_findings(tasks, reviews, milestone),
        size: ChangeSize::of(root, stamps_of(tasks, milestone)),
    }
}

/// The recorded duplicate checks, without the surveys.
fn checks(plan: &PlanStore) -> impl Iterator<Item = &DuplicateCheck> {
    plan.duplicates
        .iter()
        .filter(|row| row.source == DuplicateSource::Check)
}

/// The seconds a run took, `None` while it is open.
fn span(run: &Run) -> Option<i64> {
    let started = instant(&run.started)?;
    let finished = instant(run.finished.as_ref()?)?;
    let seconds = finished.duration_since(started).as_secs();
    (seconds >= 0).then_some(seconds)
}

/// The spans of `runs` together, `None` when there is no run or one has none.
fn total_span(runs: &[&Run]) -> Option<i64> {
    if runs.is_empty() {
        return None;
    }
    runs.iter().map(|run| span(run)).sum()
}

fn check_time(plan: &PlanStore, milestone: &str) -> Option<i64> {
    let step = format!("{DUPLICATES_PREFIX}{milestone}");
    let runs: Vec<&Run> = plan
        .runs
        .iter()
        .filter(|run| run.step == step && run.state() == RunState::Finished)
        .collect();
    total_span(&runs)
}

/// The time of the runs that held a row the check minted, and whether one of
/// them held other rows too. An abandoned run is left out: it carries when it
/// was abandoned, not when its work stopped.
fn fix_time(
    plan: &PlanStore,
    tasks: &Store,
    milestone: &str,
    counts: Option<&Counts>,
) -> (Option<i64>, bool) {
    let minted: Vec<u32> = tasks
        .items
        .iter()
        .filter(|row| row.milestone == milestone && Origin::of(tasks, row) == Origin::Duplicates)
        .map(|row| row.id)
        .collect();
    if minted.is_empty() {
        let none_called_for = counts.is_some_and(|recorded| recorded.fixed == 0);
        return (none_called_for.then_some(0), false);
    }
    let step = implement_step(milestone);
    let runs: Vec<&Run> = plan
        .runs
        .iter()
        .filter(|run| {
            run.step == step
                && matches!(run.state(), RunState::Finished | RunState::Open)
                && run.tasks.iter().any(|id| minted.contains(id))
        })
        .collect();
    let shared = runs
        .iter()
        .any(|run| run.tasks.iter().any(|id| !minted.contains(id)));
    (total_span(&runs), shared)
}

/// The seconds from the milestone's first launch to its first gate round.
fn time_to_gate(plan: &PlanStore, milestone: &str) -> Option<i64> {
    let launched = first_launch(plan, milestone, None)?;
    let gated = plan
        .gate_rounds
        .iter()
        .filter(|round| round.milestone == milestone)
        .filter_map(|round| instant(&round.at))
        .min()?;
    let seconds = gated.duration_since(launched).as_secs();
    (seconds > 0).then_some(seconds)
}

/// The duplication findings on the milestone's files, of the reviews that cover
/// one of its commits.
fn later_findings(tasks: &Store, reviews: &[DuplicationReview], milestone: &str) -> Option<usize> {
    let covering: Vec<&DuplicationReview> = reviews
        .iter()
        .filter(|review| stamps_of(tasks, milestone).any(|stamp| review.covered.contains(stamp)))
        .collect();
    if covering.is_empty() {
        return None;
    }
    let on_its_files = |file: &str| {
        tasks
            .items
            .iter()
            .filter(|row| row.milestone == milestone)
            .flat_map(|row| &row.files)
            .any(|entry| owns(entry, file))
    };
    Some(
        covering
            .iter()
            .flat_map(|review| &review.findings)
            .filter(|finding| on_its_files(&finding.file))
            .count(),
    )
}

/// The folders a larger cleanup is due for, by name, each with its highest
/// count. `None` when neither a check nor a finished code review is recorded.
fn due<'a>(
    plan: &'a PlanStore,
    tasks: &Store,
    reviews: &'a [DuplicationReview],
) -> Option<Vec<Due<'a>>> {
    if checks(plan).next().is_none() && reviews.is_empty() {
        return None;
    }
    let cleanup = |id: &str| {
        tasks
            .milestone(id)
            .is_some_and(|spec| spec.support.trim() == CLEANUP_SUPPORT)
    };
    let mut tripped: Vec<Due> = Vec::new();
    for check in checks(plan).filter(|check| !cleanup(&check.milestone)) {
        let older: Vec<_> = check
            .found
            .iter()
            .filter(|duplicate| duplicate.shipped && duplicate.older)
            .collect();
        if older.len() < CHECK_COPIES {
            continue;
        }
        let folders = older.iter().map(|duplicate| {
            duplicate
                .copies
                .iter()
                .map(|copy| folder_of(copy))
                .collect()
        });
        tripped.extend(
            crowded(folders, CHECK_COPIES_IN_FOLDER).map(|(folder, count)| Due {
                folder,
                count,
                cause: Cause::Check {
                    milestone: &check.milestone,
                },
            }),
        );
    }
    for review in reviews.iter().filter(|review| !review.copies_only) {
        let folders = review
            .findings
            .iter()
            .filter(|finding| finding.undecided)
            .map(|finding| vec![folder_of(&finding.file)]);
        tripped.extend(
            crowded(folders, REVIEW_FINDINGS_IN_FOLDER).map(|(folder, count)| Due {
                folder,
                count,
                cause: Cause::Review { run: &review.run },
            }),
        );
    }

    let mut by_folder: BTreeMap<String, Due> = BTreeMap::new();
    for due in tripped {
        let higher = by_folder
            .get(&due.folder)
            .is_none_or(|held| due.count > held.count);
        if higher && !surveyed(plan, &due.folder) {
            by_folder.insert(due.folder.clone(), due);
        }
    }
    Some(by_folder.into_values().collect())
}

/// The folders at least `least` of `entries` name, with how many do. An entry
/// naming a folder twice counts once there.
fn crowded(
    entries: impl Iterator<Item = Vec<String>>,
    least: usize,
) -> impl Iterator<Item = (String, usize)> {
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for mut folders in entries {
        folders.sort();
        folders.dedup();
        for folder in folders {
            *counts.entry(folder).or_default() += 1;
        }
    }
    counts.into_iter().filter(move |(_, count)| *count >= least)
}

/// Whether the folder has a survey run that was not abandoned.
fn surveyed(plan: &PlanStore, folder: &str) -> bool {
    plan.runs.iter().any(|run| {
        run.state() != RunState::Abandoned
            && run
                .step
                .strip_prefix(SURVEY_PREFIX)
                .is_some_and(|named| canonical_path(named) == canonical_path(folder))
    })
}

fn as_json(figures: &[Figures], due: Option<&[Due]>) -> JsonValue {
    let milestones: Vec<JsonValue> = figures
        .iter()
        .map(|f| {
            let duplicates = f.counts.as_ref().map(|counts| {
                let mut object = counts.to_json();
                if let Some(own) = f.own {
                    object.insert("own".to_string(), own.into());
                }
                object
            });
            json!({
                "id": f.milestone,
                "duplicates": duplicates,
                "check_s": f.check_s,
                "fix_s": f.fix_s,
                "fix_shared": f.fix_shared,
                "share_percent": f.share,
                "later_findings": f.later,
                "size": f.size.as_ref().map(ChangeSize::to_json),
            })
        })
        .collect();
    let due: Option<Vec<JsonValue>> = due.map(|due| {
        due.iter()
            .map(|d| match d.cause {
                Cause::Check { milestone } => json!({
                    "folder": d.folder, "count": d.count, "by": "check", "milestone": milestone,
                }),
                Cause::Review { run } => json!({
                    "folder": d.folder, "count": d.count, "by": "review", "run": run,
                }),
            })
            .collect()
    });
    json!({ "milestones": milestones, "due": due })
}

fn as_lines(figures: &[Figures], due: Option<&[Due]>) -> String {
    let mut out = String::new();
    for f in figures {
        let counts = f.counts.as_ref().map_or_else(
            || "duplicates not recorded".to_string(),
            |c| {
                let left = match c.left {
                    0 => String::new(),
                    left => format!(", {left} left"),
                };
                let own = f
                    .own
                    .map(|own| format!(", {own} its own in shipped code"))
                    .unwrap_or_default();
                format!(
                    "{} found{own}, {} fixed, {} deferred, {} dropped{left}",
                    c.found, c.fixed, c.deferred, c.dropped
                )
            },
        );
        let later = match f.later {
            None => "not reviewed yet".to_string(),
            Some(0) => "no more duplication findings on these files".to_string(),
            Some(1) => "1 more duplication finding on these files".to_string(),
            Some(n) => format!("{n} more duplication findings on these files"),
        };
        let size = f
            .size
            .as_ref()
            .map(|size| format!("{}\n", size.line()))
            .unwrap_or_default();
        out.push_str(&format!(
            "Milestone {}: {counts}\n{}\nLater reviews: {later}\n{size}\n",
            f.milestone,
            cost_line(f)
        ));
    }
    match due {
        None => {
            out.push_str("Heavy duplication: not known, no check or code review is recorded\n");
        }
        Some([]) => out.push_str("Heavy duplication: none\n"),
        Some(due) => {
            for d in due {
                let what = match d.cause {
                    Cause::Check { .. } => "copies of older code",
                    Cause::Review { .. } => "open review findings",
                };
                out.push_str(&format!(
                    "Heavy duplication: {} ({} {what})\n",
                    d.folder, d.count
                ));
            }
        }
    }
    out
}

fn cost_line(f: &Figures) -> String {
    if f.check_s.is_none() && f.fix_s.is_none() {
        return "Check and fix times not recorded".to_string();
    }
    let check = f.check_s.map_or_else(
        || "Check time not recorded".to_string(),
        |seconds| format!("Check {}", minutes(seconds)),
    );
    let fixes = match f.fix_s {
        None => "fix time not recorded".to_string(),
        Some(0) => "no fixes".to_string(),
        Some(seconds) => format!("fixes {}", minutes(seconds)),
    };
    let shared = if f.fix_shared {
        " (shared with other fixes)"
    } else {
        ""
    };
    let share = match f.share {
        None => "share of the time to the first gate not known".to_string(),
        Some(0) => "under 1% of the time to the first gate".to_string(),
        Some(percent) => format!("{percent}% of the time to the first gate"),
    };
    format!("{check}, {fixes}{shared}, {share}")
}

fn minutes(seconds: i64) -> String {
    if seconds < 60 {
        "under 1 min".to_string()
    } else {
        format!("{} min", (seconds + 30) / 60)
    }
}
