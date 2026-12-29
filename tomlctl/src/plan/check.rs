//! `plan check`: the task store's own findings plus the classes only a planned
//! flow can raise, which read `plan.toml`, the task store's side tables, `brief.md`
//! and the `design/` documents.
//!
//! Warnings are `plan/base-link-tracked`, `plan/baseline-gate-unproved`,
//! `plan/criteria-unnumbered`, `plan/design-home-missing`,
//! `plan/extend-outside-files`, `plan/file-case-collision`,
//! `plan/gate-no-files-form`, `plan/gate-stops-early`, `plan/gate-unrecognised`,
//! `plan/generated-output-unheld`, `plan/handover-blocks-done`, `plan/milestone-no-gate`,
//! `plan/milestone-order-unqualified`, `plan/milestone-unserved`,
//! `plan/needs-gate-effect`, `plan/precedent-no-use`, `plan/premise-untracked-path`,
//! `plan/probe-absent`, `plan/proof-unreadable`, `plan/spec-git-index`, `plan/spec-no-precedent`, `plan/surface-many-must-haves`,
//! `plan/surface-part-no-why`, `plan/surface-passage-dead`, `plan/ui-accept-structural`,
//! `plan/ui-capture-missing`, `plan/ui-describe-missing`, `plan/ui-describe-unknown` and
//! `plan/ui-milestone-no-states`, and `plan/file-only-chain` and `plan/milestone-width` are info; every other class
//! raised here, `plan/handover-blocks-unknown` among them, is an error.

use std::collections::BTreeSet;
use std::fs;
use std::path::{Component, Path, PathBuf};

use anyhow::Result;
use serde_json::json;

use super::claims::{FlowPaths, overlaps, owns_folded};
use super::origin;
use super::schema::{Bind, Contract, Decision, Handover, PlanStore, Provenance};
use super::store::{self, BRIEF_FILE, brief_digest};
use crate::cli::{PlanCheckArgs, ReadIntegrityArgs};
use crate::errors::{ErrorKind, tagged_err};
use crate::gate::outside_content_digest;
use crate::gate::runner::{self, Redirect, Token};
use crate::gates_config::{self, CONFIG as GATES_CONFIG, GatesConfig, Tier};
use crate::generated::{PathGlobs, canonical_path};
use crate::git_stdin::git_quiet;
use crate::io::{relativise_under, repo_or_cwd_root};
use crate::output::{Rows, print_report};
use crate::tasks::backlog_refs::linked_backlog_findings;
use crate::tasks::check::{check, exit_code};
use crate::tasks::finding::{
    ERROR, Finding, INFO, NO_TASK, WARNING, finding_json, quoted_list, task_list,
};
use crate::tasks::markdown::FenceState;
use crate::tasks::milestones;
use crate::tasks::precedent::{self, Precedent, Use};
use crate::tasks::schema::{
    Accept, BASELINE_FAIL, BASELINE_NULL_CONTROL, BASELINE_PASS, BINDING_REQUIRED, EFFECT_EXTERNAL,
    MilestoneSpec, PREMISE_AT_BASE, Premise, RUN_BY_COVERED, RUN_BY_GATE, RUN_BY_LOOK, Status,
    Store, TaskRow, TaskSpec, VERDICT_HEALTHY, normal_path, premise_target,
};
use crate::tasks::slug::{dedupe_refs, derive_ref};
use crate::tasks::{load_store, resolve_store_path};
use crate::ui_capture::{self, CONFIG as UI_CAPTURE_CONFIG};

mod case_collision;
mod generated_outputs;
mod git_index;
mod serves;
mod surfaces;

pub(crate) const REQUIRED_SECTIONS: [&str; 4] =
    ["Intent", "Non-goals", "Scope budget", "Success criteria"];
/// The user's own words. Checked only where the heading stands, since an older
/// brief has none.
pub(crate) const REQUEST_SECTION: &str = "Request";

/// An approved brief differs from its stamp exactly when `--amend` is needed.
pub(super) const CLASS_BRIEF_CHANGED: &str = "plan/brief-changed";

pub(super) fn run(args: PlanCheckArgs) -> Result<()> {
    let scope = match &args.milestone {
        Some(milestone) => Some(milestone_scope(
            &args.target.slug,
            milestone,
            &args.integrity,
        )?),
        None => None,
    };
    let mut findings = findings(&args.target.slug, &args.integrity)?;
    if let Some(scope) = &scope {
        findings.retain(|finding| scope.keeps(finding));
    }
    let code = exit_code(&findings);
    let rendered: Vec<_> = findings.iter().map(finding_json).collect();
    print_report(
        json!({ "ok": code == 0, "findings": rendered }),
        Rows::Field("findings"),
    )?;
    if code != 0 {
        return Err(crate::invocation::ExitWith(code).into());
    }
    Ok(())
}

/// The rows `plan check --milestone` reports on: the milestone's own and those of
/// every milestone upstream of it, at any distance, beside every row id the
/// store carries.
struct MilestoneScope {
    rows: BTreeSet<u32>,
    stored: BTreeSet<u32>,
    /// Set when the milestone graph cannot be formed, so no finding is dropped
    /// and the classes reporting why stay in view.
    unscoped: bool,
}

impl MilestoneScope {
    /// A finding naming no task, or a task no row carries, belongs to no other
    /// milestone. A broken graph, a bad cut or an unfinished handover blocks
    /// every milestone, so those classes are kept whatever they name.
    fn keeps(&self, finding: &Finding) -> bool {
        self.unscoped
            || finding.ids.is_empty()
            || finding.class.starts_with("dag/")
            || matches!(
                finding.class,
                "milestone/invalid-cut" | "plan/handover-incomplete" | "plan/handover-task-unknown"
            )
            || finding
                .ids
                .iter()
                .any(|id| self.rows.contains(id) || !self.stored.contains(id))
    }
}

/// Refuses a `--milestone` naming no stored milestone.
fn milestone_scope(
    slug: &str,
    milestone: &str,
    integrity: &ReadIntegrityArgs,
) -> Result<MilestoneScope> {
    let tasks = load_store(&resolve_store_path(Some(slug), None)?, integrity)?;
    if tasks.milestone(milestone).is_none() {
        return Err(tagged_err(
            ErrorKind::Validation,
            None,
            format!("`--milestone {milestone}` names no milestone in the store"),
        ));
    }
    let stored: BTreeSet<u32> = tasks.items.iter().map(|row| row.id).collect();
    let Ok(direct) = milestones::upstream(&tasks) else {
        return Ok(MilestoneScope {
            rows: BTreeSet::new(),
            stored,
            unscoped: true,
        });
    };
    let mut reached: BTreeSet<&str> = BTreeSet::from([milestone]);
    let mut frontier = vec![milestone];
    while let Some(id) = frontier.pop() {
        for up in direct.get(id).into_iter().flatten() {
            if reached.insert(up.as_str()) {
                frontier.push(up.as_str());
            }
        }
    }
    let rows = tasks
        .items
        .iter()
        .filter(|row| reached.contains(row.milestone.as_str()))
        .map(|row| row.id)
        .collect();
    Ok(MilestoneScope {
        rows,
        stored,
        unscoped: false,
    })
}

/// Everything `plan check` reports for `slug`, sorted by class and ids. A store
/// that cannot be read is a refusal rather than a finding.
pub(crate) fn findings(slug: &str, integrity: &ReadIntegrityArgs) -> Result<Vec<Finding>> {
    let plan_path = store::resolve(slug)?;
    let plan = store::load(&plan_path, integrity)?;
    let tasks = load_store(&resolve_store_path(Some(slug), None)?, integrity)?;
    let authored = store::authored_dir(slug)?;

    let mut found = check(&tasks, &[]);
    found.extend(linked_backlog_findings(&tasks, Some(slug))?);
    found.extend(brief_findings(&authored, &plan)?);
    found.extend(
        plan.contracts
            .iter()
            .flat_map(|c| contract_findings(c, &tasks)),
    );
    found.extend(
        plan.handovers
            .iter()
            .flat_map(|h| handover_findings(h, &tasks)),
    );
    found.extend(tasks.specs.iter().flat_map(|spec| {
        spec.premises
            .iter()
            .filter_map(|p| premise_finding(p, &spec.r#ref, &tasks))
    }));
    let root = repo_or_cwd_root()?;
    found.extend(untracked_premise_findings(&tasks, &root));
    found.extend(
        plan.decisions
            .iter()
            .filter_map(|d| decision_finding(d, &tasks, &root)),
    );
    found.extend(
        tasks
            .items
            .iter()
            .filter_map(|row| no_spec_finding(row, &tasks)),
    );
    found.extend(tasks.items.iter().filter_map(no_files_finding));
    let flow = FlowPaths::new(slug);
    found.extend(
        tasks
            .items
            .iter()
            .filter_map(|row| too_wide_finding(row, &flow)),
    );
    found.extend(spec_findings(&tasks, &authored));
    found.extend(milestone_findings(&tasks));
    if let Some(brief) = store::read_brief(&authored)? {
        found.extend(serves::serves_findings(
            &String::from_utf8_lossy(&brief),
            &without_dropped(&tasks),
            !plan.approvals.is_empty(),
        ));
    }
    found.extend(gate_findings(&tasks, &root));
    found.extend(baseline_findings(&tasks, &plan));
    found.extend(needs_gate_effect_findings(&tasks));
    found.extend(ui_findings(
        &tasks,
        ui_capture::load_paths(&root).ok().as_ref(),
    ));
    found.extend(ui_scope_findings(&tasks, &root));
    found.extend(ui_capture_findings(&tasks));
    found.extend(ui_describe_findings(&tasks));
    found.extend(ui_describe_missing_findings(&tasks));
    found.extend(surfaces::surface_findings(&tasks, &plan, &root));
    found.extend(generated_outputs::generated_output_findings(&tasks, &root));
    found.extend(case_collision::case_collision_findings(&tasks, &root));
    found.extend(git_index::git_index_findings(&tasks));
    found.extend(no_precedent_findings(&tasks, &plan));
    found.extend(precedent_use_findings(&tasks, &plan));
    if plan.approvals.is_empty() {
        found.extend(file_chain_findings(&tasks, &plan));
        found.extend(milestone_width_findings(&tasks));
        found.extend(milestone_order_findings(&tasks));
    }
    found.sort_by(|a, b| (a.class, &a.ids).cmp(&(b.class, &b.ids)));
    Ok(found)
}

/// `tasks` less its dropped milestones, which no longer work towards anything.
fn without_dropped(tasks: &Store) -> Store {
    let mut live = tasks.clone();
    live.milestones.retain(|spec| !tasks.finished_by_drop(spec));
    live
}

/// Whether nothing in `milestone` is due to run as it stands: deferred, its
/// detail arrives when it is elaborated; dropped, it never runs.
fn not_planned(tasks: &Store, milestone: &MilestoneSpec) -> bool {
    milestone.is_deferred() || tasks.finished_by_drop(milestone)
}

/// Whether `plan milestone drop` removed row `id`, so a record naming it is
/// settled rather than dangling.
fn dropped_row(tasks: &Store, id: u32) -> bool {
    tasks
        .milestones
        .iter()
        .any(|milestone| milestone.dropped_rows.contains(&id))
}

fn row_known(tasks: &Store, id: u32) -> bool {
    tasks.find(id).is_some() || dropped_row(tasks, id)
}

/// The section a `design/x.md#anchor` citation names, LF-joined with its heading
/// line, up to the next heading no deeper than its own. `root` is the flow's
/// authored directory, `store::authored_dir`. A citation is file-controlled input,
/// so one that leaves `design/` or names no anchor reads as absent.
pub(crate) fn design_section(root: &Path, citation: &str) -> Option<String> {
    let (relative, anchor) = citation.split_once('#')?;
    if anchor.is_empty() {
        return None;
    }
    let path = super::target::design_path(root, relative)?;
    let source = fs::read_to_string(path).ok()?;
    design_section_in(&source, anchor).map(|(_, body)| body)
}

/// The section `anchor` names in `source`, as `design_section` reads it, with
/// the byte offset of its heading line. The text is a slice of `source` at that
/// offset only when `source` has LF line endings.
pub(crate) fn design_section_in(source: &str, anchor: &str) -> Option<(usize, String)> {
    if anchor.is_empty() {
        return None;
    }
    let (first, text) = Outline::of(source).section_text(anchor)?;
    Some((line_start(source, first), text))
}

/// The first section of `brief` headed `title`, as `design_section` reads one.
pub(super) fn brief_section(brief: &str, title: &str) -> Option<String> {
    let (_, text) = Outline::of_brief(brief).section_text(&derive_ref(title))?;
    Some(text)
}

/// Every section of the brief `source` headed `title`, as the byte offset its
/// body starts at and the body itself, up to the next heading no deeper than its
/// own. Titles match by the slug rule, so capitals, punctuation and the heading
/// level do not count. A repeat of the title inside such a section is part of
/// its body.
pub(crate) fn sections_titled<'a>(source: &'a str, title: &str) -> Vec<(usize, &'a str)> {
    let wanted = derive_ref(title);
    let outline = Outline::of_brief(source);
    let mut found = Vec::new();
    let mut open_until = 0;
    for (at, heading) in outline.headings.iter().enumerate() {
        if heading.line < open_until || heading.title != wanted {
            continue;
        }
        open_until = outline.section_end(at);
        let start = line_start(source, heading.line + 1);
        found.push((start, &source[start..line_start(source, open_until)]));
    }
    found
}

/// The byte offset at which the line of index `line` starts, or the length of
/// `source` when it has no such line.
fn line_start(source: &str, line: usize) -> usize {
    source.split_inclusive('\n').take(line).map(str::len).sum()
}

struct Heading {
    line: usize,
    depth: usize,
    /// The slugged title, which repeats of a heading share.
    title: String,
    /// The anchor: the title's slug, numbered when it repeats.
    slug: String,
}

/// A document's headings outside fenced blocks, each slugged by the task-ref
/// rule, with repeats numbered in document order the way refs are.
struct Outline<'a> {
    lines: Vec<&'a str>,
    headings: Vec<Heading>,
}

impl<'a> Outline<'a> {
    fn of(source: &'a str) -> Self {
        let lines: Vec<&str> = source.lines().collect();
        let found = titles(&lines);
        Self::numbered(lines, found)
    }

    /// The outline of a brief. What stands under `Request` is the user's own
    /// words, so a heading in it opens no section. They end at the last `Intent`
    /// no deeper than `Request`, or, with none, at the last of any depth.
    fn of_brief(source: &'a str) -> Self {
        let lines: Vec<&str> = source.lines().collect();
        let mut found = titles(&lines);
        let request = found
            .iter()
            .position(|(_, _, title)| *title == derive_ref(REQUEST_SECTION));
        if let Some(request) = request {
            let last_intent = |deepest: usize| {
                found.iter().rposition(|(_, depth, title)| {
                    *depth <= deepest && *title == derive_ref("Intent")
                })
            };
            let intent = last_intent(found[request].1).or_else(|| last_intent(usize::MAX));
            if let Some(intent) = intent.filter(|intent| request < *intent) {
                found.drain(request + 1..intent);
            }
        }
        Self::numbered(lines, found)
    }

    fn numbered(lines: Vec<&'a str>, found: Vec<(usize, usize, String)>) -> Self {
        let mut slugs: Vec<String> = found.iter().map(|(_, _, slug)| slug.clone()).collect();
        dedupe_refs(&mut slugs);
        let headings = found
            .into_iter()
            .zip(slugs)
            .map(|((line, depth, title), slug)| Heading {
                line,
                depth,
                title,
                slug,
            })
            .collect();
        Self { lines, headings }
    }

    /// The index of the line after the section that heading `at` opens.
    fn section_end(&self, at: usize) -> usize {
        let depth = self.headings[at].depth;
        self.headings[at + 1..]
            .iter()
            .find(|next| next.depth <= depth)
            .map_or(self.lines.len(), |next| next.line)
    }

    /// The section's lines with the index of its heading line.
    fn section(&self, slug: &str) -> Option<(usize, &[&'a str])> {
        let at = self.headings.iter().position(|h| h.slug == slug)?;
        let first = self.headings[at].line;
        Some((first, &self.lines[first..self.section_end(at)]))
    }

    /// The section LF-joined, less its trailing blank lines, with the index of
    /// its heading line.
    fn section_text(&self, slug: &str) -> Option<(usize, String)> {
        let (first, section) = self.section(slug)?;
        let end = section
            .iter()
            .rposition(|line| !line.trim().is_empty())
            .map_or(0, |last| last + 1);
        Some((first, section[..end].join("\n")))
    }
}

/// Each heading of `lines` outside fenced blocks: its line, depth and slugged
/// title.
fn titles(lines: &[&str]) -> Vec<(usize, usize, String)> {
    let mut fence = FenceState::default();
    lines
        .iter()
        .enumerate()
        .filter(|(_, text)| !fence.consume(text))
        .filter_map(|(line, text)| {
            let (depth, title) = atx_heading(text)?;
            Some((line, depth, derive_ref(title)))
        })
        .collect()
}

/// The depth and title of an ATX heading. A closing `#` run needs no stripping,
/// since the slug rule drops it.
pub(super) fn atx_heading(line: &str) -> Option<(usize, &str)> {
    let rest = line.trim_start_matches(' ');
    if line.len() - rest.len() > 3 {
        return None;
    }
    let depth = rest.bytes().take_while(|byte| *byte == b'#').count();
    if !(1..=6).contains(&depth) {
        return None;
    }
    let title = &rest[depth..];
    (title.is_empty() || title.starts_with([' ', '\t'])).then_some((depth, title))
}

/// The heading level is not part of the contract, only the title.
fn section_has_content(outline: &Outline<'_>, title: &str) -> bool {
    let Some((_, section)) = outline.section(&derive_ref(title)) else {
        return false;
    };
    body_is_filled(&section[1..].join("\n"))
}

/// A section body counts as filled by anything but blank lines, sub-headings and
/// HTML comments.
pub(super) fn body_is_filled(body: &str) -> bool {
    strip_comments(body)
        .lines()
        .any(|line| !line.trim().is_empty() && atx_heading(line).is_none())
}

fn strip_comments(text: &str) -> String {
    let mut kept = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find("<!--") {
        kept.push_str(&rest[..open]);
        rest = match rest[open..].find("-->") {
            Some(close) => &rest[open + close + 3..],
            None => "",
        };
    }
    kept.push_str(rest);
    kept
}

/// The brief sections that stand empty: a required one that is absent or
/// unfilled, and `Request` only when its heading is there.
pub(super) fn empty_sections(brief: &str) -> Vec<&'static str> {
    let outline = Outline::of_brief(brief);
    std::iter::once(REQUEST_SECTION)
        .filter(|title| outline.section(&derive_ref(title)).is_some())
        .chain(REQUIRED_SECTIONS)
        .filter(|title| !section_has_content(&outline, title))
        .collect()
}

fn brief_findings(authored: &Path, plan: &PlanStore) -> Result<Vec<Finding>> {
    let Some(bytes) = store::read_brief(authored)? else {
        return Ok(vec![error(
            "plan/brief-missing",
            Vec::new(),
            format!("`{BRIEF_FILE}` does not exist in `{}`", authored.display()),
        )]);
    };

    let text = String::from_utf8_lossy(&bytes);
    let mut findings: Vec<Finding> = empty_sections(&text)
        .into_iter()
        .map(|title| {
            error(
                "plan/brief-section-empty",
                Vec::new(),
                format!("`{BRIEF_FILE}` has no content under `{title}`"),
            )
        })
        .collect();
    // `--amend` appends, so the newest stamp is the one in force.
    if let Some(approval) = plan.approvals.last()
        && brief_digest(&bytes) != approval.brief_sha256
    {
        // The finding-class gate reads a literal here; keep it equal to `CLASS_BRIEF_CHANGED`.
        findings.push(error(
            "plan/brief-changed",
            Vec::new(),
            format!(
                "`{BRIEF_FILE}` differs from the brief approved at `{}`",
                approval.commit
            ),
        ));
    }
    Ok(findings)
}

/// A contract whose every task was dropped binds nothing any more. One that
/// still binds a row reports only the tasks it has left, since a finding naming
/// a row no store carries is kept in every milestone's scope.
fn contract_findings(contract: &Contract, tasks: &Store) -> Vec<Finding> {
    let mut findings = Vec::new();
    let left: Vec<u32> = contract
        .tasks
        .iter()
        .copied()
        .filter(|id| !dropped_row(tasks, *id))
        .collect();
    if left.is_empty() && !contract.tasks.is_empty() {
        return findings;
    }
    if contract.check.trim().is_empty() {
        findings.push(error(
            "plan/contract-no-check",
            left.clone(),
            format!("contract {} has no `check`", contract.id),
        ));
    }
    let unknown: Vec<u32> = left
        .into_iter()
        .filter(|id| tasks.find(*id).is_none())
        .collect();
    if !unknown.is_empty() {
        findings.push(error(
            "plan/contract-task-unknown",
            unknown.clone(),
            format!(
                "contract {} names {}, which no row carries",
                contract.id,
                task_list(&unknown, NO_TASK)
            ),
        ));
    }
    findings
}

/// A done handover has nothing left to run, so the task it came from no longer
/// matters and must not block `plan approve --amend`.
fn handover_findings(handover: &Handover, tasks: &Store) -> Vec<Finding> {
    let mut findings = Vec::new();
    if handover.done {
        return findings;
    }
    let empty: Vec<&str> = [
        ("reason", handover.reason.is_none()),
        ("action", handover.action.trim().is_empty()),
        ("when", handover.when.trim().is_empty()),
        ("done_when", handover.done_when.trim().is_empty()),
    ]
    .into_iter()
    .filter_map(|(key, missing)| missing.then_some(key))
    .collect();
    if !empty.is_empty() {
        findings.push(error(
            "plan/handover-incomplete",
            vec![handover.source_task],
            format!("handover {} has no {}", handover.id, empty.join(", ")),
        ));
    }
    if !row_known(tasks, handover.source_task) {
        findings.push(error(
            "plan/handover-task-unknown",
            vec![handover.source_task],
            format!(
                "handover {} names task {}, which no row carries",
                handover.id, handover.source_task
            ),
        ));
    }
    let blocked = |keep: fn(Option<&TaskRow>) -> bool| -> Vec<u32> {
        let ids: BTreeSet<u32> = handover
            .blocks
            .iter()
            .copied()
            .filter(|id| !dropped_row(tasks, *id) && keep(tasks.find(*id)))
            .collect();
        ids.into_iter().collect()
    };
    let unknown = blocked(|row| row.is_none());
    let done = blocked(|row| row.is_some_and(|row| row.status == Status::Done));
    if !unknown.is_empty() {
        findings.push(error(
            "plan/handover-blocks-unknown",
            unknown.clone(),
            format!(
                "handover {} blocks {}, which no row carries",
                handover.id,
                task_list(&unknown, NO_TASK)
            ),
        ));
    }
    if !done.is_empty() {
        findings.push(Finding {
            class: "plan/handover-blocks-done",
            severity: WARNING,
            ids: done.clone(),
            detail: format!(
                "handover {} is not done and blocks {}, already done, so it held nothing back",
                handover.id,
                task_list(&done, NO_TASK)
            ),
        });
    }
    findings
}

/// A premise at `after:<id>` waits on that row, so one naming no row can never be
/// scheduled. A non-canonical id such as `after:007` names none, as at write time.
fn premise_finding(premise: &Premise, spec_ref: &str, tasks: &Store) -> Option<Finding> {
    if !premise.at.starts_with("after:") {
        return None;
    }
    let id = premise_target(&premise.at);
    if id.is_some_and(|id| tasks.find(id).is_some()) {
        return None;
    }
    Some(error(
        "plan/premise-task-unknown",
        id.into_iter().collect(),
        format!(
            "a premise of `{spec_ref}` is at `{}`, which no row carries",
            premise.at
        ),
    ))
}

/// A verdict stands while the tree's content digest does, which no change to an
/// ignored file, a flow store or a file outside the repository moves.
fn untracked_premise_findings(tasks: &Store, root: &Path) -> Vec<Finding> {
    let mut named: Vec<(u32, usize, Vec<NamedPath>)> = Vec::new();
    for row in &tasks.items {
        let spec = tasks.spec_for(&row.r#ref);
        if let Some(spec) = spec.filter(|_| row.status == Status::Pending) {
            let premises = spec.premises.iter().enumerate();
            named.extend(premises.map(|(at, p)| (row.id, at, named_paths(&p.check, root))));
        }
    }
    let inside: Vec<String> = named
        .iter()
        .flat_map(|(_, _, paths)| paths)
        .filter_map(|path| path.inside.clone())
        .collect();
    let outside = outside_content_digest(root, &inside);
    let left_out = |path: &NamedPath| match &path.inside {
        Some(inside) => outside.contains(inside),
        None => true,
    };
    named
        .into_iter()
        .filter_map(|(id, index, paths)| {
            let paths: BTreeSet<&str> = paths
                .iter()
                .filter(|path| left_out(path))
                .map(|path| path.word.as_str())
                .collect();
            let paths: Vec<&str> = paths.into_iter().collect();
            (!paths.is_empty()).then(|| Finding {
                class: "plan/premise-untracked-path",
                severity: WARNING,
                ids: vec![id],
                detail: format!(
                    "task {id}'s `premises[{index}]` names {}, which the content digest leaves \
                     out: its verdict stands when that changes, so record it again by hand then",
                    quoted_list(&paths, "no path")
                ),
            })
        })
        .collect()
}

/// A word of a check that reads as a path.
struct NamedPath {
    word: String,
    /// The path relative to the repository root, none when it lies outside.
    inside: Option<String>,
}

/// The paths `check` names: each word that is no option or comment and that no
/// redirection but one reading a file names, and the value after a word's `=`.
fn named_paths(check: &str, root: &Path) -> Vec<NamedPath> {
    let mut found = Vec::new();
    let (mut comment, mut redirect) = (false, None);
    for token in runner::lex(check) {
        match token {
            Token::Break { .. } => (comment, redirect) = (false, None),
            Token::Op { text, .. } => {
                comment |= text == "#";
                redirect = Redirect::of(&text);
            }
            Token::Word { text, .. } => {
                if redirect.take() == Some(Redirect::Other) || comment {
                    continue;
                }
                let whole = (!text.starts_with('-')).then_some(text.as_str());
                let value = text.split_once('=').map(|(_, value)| value);
                let words = whole.into_iter().chain(value);
                found.extend(words.filter_map(|word| named_path(word, root)));
            }
        }
    }
    found
}

/// `word` read as a path. A word holding a `\`, as a pattern does, or a `..`, or
/// opening with the `:` of a git pathspec reads as none, nor does an absolute one
/// whose first folder is not on this machine, such as the address `/^fn a/,/^}/p`.
fn named_path(word: &str, root: &Path) -> Option<NamedPath> {
    if word.starts_with(':') || word.contains('\\') || word.split('/').any(|part| part == "..") {
        return None;
    }
    let path = match word.strip_prefix("~/") {
        Some(rest) => std::env::home_dir()?.join(rest),
        None => PathBuf::from(word),
    };
    let inside = if path.is_absolute() {
        let above: Vec<&Path> = path.ancestors().collect();
        let first = above.iter().rev().nth(1)?;
        if !first.exists() || path.starts_with("/dev") {
            return None;
        }
        relativise_under(root, &path)
    } else {
        Some(word.to_string())
    };
    let inside = match inside.map(|inside| canonical_path(&inside)) {
        // The root itself, or a path git would refuse as outside it.
        Some(inside) if inside.is_empty() || inside.starts_with('/') => return None,
        inside => inside,
    };
    Some(NamedPath {
        word: word.to_string(),
        inside,
    })
}

fn decision_finding(decision: &Decision, tasks: &Store, root: &Path) -> Option<Finding> {
    let claimed: BTreeSet<String> = tasks
        .items
        .iter()
        .flat_map(|row| row.files.iter())
        .map(|file| normal_path(file))
        .chain(
            tasks
                .milestones
                .iter()
                .flat_map(|milestone| milestone.dropped_files.iter().cloned()),
        )
        .collect();
    let unknown: Vec<&str> = decision
        .binds
        .iter()
        .map(String::as_str)
        .filter(|entry| !bind_known(entry, tasks, &claimed, root))
        .collect();
    if unknown.is_empty() {
        return None;
    }
    let ids: BTreeSet<u32> = unknown
        .iter()
        .filter_map(|entry| match Bind::parse(entry) {
            Some(Bind::Task(id)) => Some(id),
            _ => None,
        })
        .collect();
    Some(error(
        "plan/decision-bind-unknown",
        ids.into_iter().collect(),
        format!(
            "decision {} binds {}, each neither a task row nor a path on a row's `files` or \
             under the repo root",
            decision.id,
            quoted_list(&unknown, "nothing")
        ),
    ))
}

/// A path must be claimed or sit under the repo root, which a `..` or an absolute
/// path does not.
fn bind_known(entry: &str, tasks: &Store, claimed: &BTreeSet<String>, root: &Path) -> bool {
    match Bind::parse(entry) {
        None => false,
        Some(Bind::Task(id)) => row_known(tasks, id),
        Some(Bind::Path(normal)) => {
            if claimed.contains(&normal) {
                return true;
            }
            let relative = Path::new(&normal);
            relative
                .components()
                .all(|part| matches!(part, Component::Normal(_)))
                && root.join(relative).exists()
        }
    }
}

fn no_spec_finding(row: &TaskRow, tasks: &Store) -> Option<Finding> {
    if tasks.spec_for(&row.r#ref).is_some() {
        return None;
    }
    Some(error(
        "plan/task-no-spec",
        vec![row.id],
        format!("task {} (`{}`) has no spec", row.id, row.r#ref),
    ))
}

/// `plan emit launch-args` drops a row with no files, so it would never run. A
/// committed row is history and is left alone.
fn no_files_finding(row: &TaskRow) -> Option<Finding> {
    if !row.files.is_empty() || row.is_committed() {
        return None;
    }
    Some(error(
        "plan/task-no-files",
        vec![row.id],
        format!(
            "task {} (`{}`) has no files: a git or external step is a handover or a gate, \
             not a task",
            row.id, row.r#ref
        ),
    ))
}

/// An entry owns every path beneath it, so one that is empty or owns `.claude/`
/// or the flow's `docs/flows/<slug>/` would claim the flow's own stores and
/// notes. Case is folded, since a case-insensitive file system resolves a
/// variant to the same directory. A committed row is history and is left alone.
fn too_wide_finding(row: &TaskRow, flow: &FlowPaths) -> Option<Finding> {
    if row.is_committed() {
        return None;
    }
    let wide: Vec<&str> = row
        .files
        .iter()
        .filter(|entry| {
            canonical_path(entry).is_empty()
                || owns_folded(entry, ".claude")
                || owns_folded(entry, &flow.docs_dir)
        })
        .map(String::as_str)
        .collect();
    if wide.is_empty() {
        return None;
    }
    Some(error(
        "plan/files-entry-too-wide",
        vec![row.id],
        format!(
            "task {} (`{}`) holds {}, which owns the repo root, `.claude/` or `{}`",
            row.id,
            row.r#ref,
            quoted_list(&wide, "no entry"),
            flow.docs_dir
        ),
    ))
}

fn spec_findings(tasks: &Store, authored: &Path) -> Vec<Finding> {
    let mut findings = Vec::new();
    for spec in &tasks.specs {
        match tasks.find_ref(&spec.r#ref) {
            Some(row) => {
                let elaborated = !tasks.in_deferred_milestone(row);
                let gates: Vec<&str> = tasks
                    .milestone(&row.milestone)
                    .into_iter()
                    .flat_map(|milestone| milestone.gates.iter().map(String::as_str))
                    .collect();
                findings.extend(row_spec_findings(
                    spec,
                    row,
                    elaborated,
                    &gates,
                    authored,
                    added_after_approval(tasks, &row.r#ref),
                ));
            }
            None => findings.push(error(
                "plan/spec-orphan",
                Vec::new(),
                format!("a spec is keyed on `{}`, which no row carries", spec.r#ref),
            )),
        }
    }
    findings
}

/// Approval turns `audit` on, and from then on every added row leaves a `*`
/// change with an empty `old`, so that trail entry marks a row the plan's Prove
/// step never saw.
fn added_after_approval(tasks: &Store, r#ref: &str) -> bool {
    tasks.audit && origin::add_entries(tasks).any(|change| change.r#ref == r#ref)
}

/// Whether `accept` is `review anchor <finding> --gone` on a row whose base
/// premises hold the same command without `--gone`, as `review schedule`
/// mints a removal. That premise passes only while the check fails, so it is
/// the check's negative control and a probe would repeat it.
fn premise_is_negative_control(spec: &TaskSpec, accept: &Accept) -> bool {
    accept
        .check
        .trim()
        .strip_suffix(" --gone")
        .is_some_and(|holds| {
            holds.starts_with("tomlctl review anchor ")
                && spec
                    .premises
                    .iter()
                    .any(|premise| premise.at == PREMISE_AT_BASE && premise.check.trim() == holds)
        })
}

/// `elaborated` is false for a task in a deferred milestone, whose `check`
/// arrives when that milestone is elaborated. An unrecognised `elaboration`
/// counts as elaborated, which is the stricter reading. `plan/probe-absent` needs
/// a pending row because `plan probes` covers no other, so no verb could clear it,
/// and one written before approval, since probes run only at the plan's Prove step.
/// `gates` are the gates of the row's own milestone, which a `covered_by` must name.
fn row_spec_findings(
    spec: &TaskSpec,
    row: &TaskRow,
    elaborated: bool,
    gates: &[&str],
    authored: &Path,
    added_after_approval: bool,
) -> Vec<Finding> {
    let id = row.id;
    let mut findings = Vec::new();
    if spec.outcome.trim().is_empty() {
        findings.push(error(
            "plan/spec-no-outcome",
            vec![id],
            format!("task {id}'s spec has no `outcome`"),
        ));
    }
    if spec.accept.is_empty() {
        findings.push(error(
            "plan/spec-no-accept",
            vec![id],
            format!("task {id}'s spec has no `accept` entry"),
        ));
    }
    for (index, accept) in spec.accept.iter().enumerate() {
        // A `look` entry is judged by an inspector, so its empty check is its shape.
        let has_check = !accept.check.trim().is_empty() || accept.run_by == RUN_BY_LOOK;
        if !has_check && elaborated {
            findings.push(error(
                "plan/accept-no-check",
                vec![id],
                format!("task {id}'s `accept[{index}]` has no `check`"),
            ));
        }
        if let Some(problem) = accept.owner_problem() {
            findings.push(error(
                "plan/accept-owner-invalid",
                vec![id],
                format!("task {id}'s `accept[{index}]`: {problem}"),
            ));
        }
        if !accept.covered_by.is_empty() && !gates.contains(&accept.covered_by.as_str()) {
            findings.push(error(
                "plan/accept-cover-unknown",
                vec![id],
                format!(
                    "task {id}'s `accept[{index}]` is covered by `{}`, which is no gate of \
                     milestone `{}`",
                    accept.covered_by, row.milestone
                ),
            ));
        }
        let probeable = super::probes::skip_reason(accept).is_none()
            && row.status == Status::Pending
            && !added_after_approval
            && !premise_is_negative_control(spec, accept);
        match &accept.probe {
            Some(probe) if probe.verdict != VERDICT_HEALTHY => findings.push(error(
                "plan/probe-unhealthy",
                vec![id],
                format!(
                    "task {id}'s `accept[{index}]` probed `{}` at `{}`",
                    probe.verdict, probe.at
                ),
            )),
            None if probeable => findings.push(Finding {
                class: "plan/probe-absent",
                severity: WARNING,
                ids: vec![id],
                detail: format!(
                    "task {id}'s `accept[{index}]` is the worker's, marked `writes_build = \
                     false`, and has no probe"
                ),
            }),
            _ => {}
        }
    }
    for (index, means) in spec.means.iter().enumerate() {
        if means.binding == BINDING_REQUIRED && means.detail.trim().is_empty() {
            findings.push(error(
                "plan/means-required-no-reason",
                vec![id],
                format!("task {id}'s `means[{index}]` is required and has no `detail`"),
            ));
        }
    }
    for citation in &spec.design {
        if design_section(authored, citation).is_none() {
            findings.push(error(
                "plan/design-anchor-dead",
                vec![id],
                format!("task {id} cites `{citation}`, which resolves to no design section"),
            ));
        }
    }
    findings
}

/// The rows whose specs are being written, each with its spec. Once the plan is
/// approved those are the rows of the milestones being elaborated, and the rows
/// added since that no worker has started, in a milestone that is not deferred.
/// Editing any other approved row would mark it changed.
fn rows_being_authored<'a>(
    tasks: &'a Store,
    plan: &PlanStore,
) -> impl Iterator<Item = (&'a TaskRow, &'a TaskSpec)> {
    let approved = !plan.approvals.is_empty();
    let elaborating = super::stage::elaborating(plan);
    tasks
        .items
        .iter()
        .filter(move |row| {
            if !approved {
                return !tasks.in_deferred_milestone(row);
            }
            elaborating.contains(&row.milestone)
                || (row.status == Status::Pending
                    && row.agent.is_empty()
                    && !tasks.in_deferred_milestone(row)
                    && added_after_approval(tasks, &row.r#ref))
        })
        .filter_map(|row| Some((row, tasks.spec_for(&row.r#ref)?)))
}

fn no_precedent_findings(tasks: &Store, plan: &PlanStore) -> Vec<Finding> {
    rows_being_authored(tasks, plan)
        .filter(|(_, spec)| {
            super::emit::EXECUTORS.contains(&spec.executor.as_str())
                && spec.precedent.iter().all(|entry| entry.trim().is_empty())
        })
        .map(|(row, _)| Finding {
            class: "plan/spec-no-precedent",
            severity: WARNING,
            ids: vec![row.id],
            detail: format!(
                "task {}'s spec names no `precedent`; name the code it calls, extends or \
                 follows, or say what search found none",
                row.id
            ),
        })
        .collect()
}

fn precedent_use_findings(tasks: &Store, plan: &PlanStore) -> Vec<Finding> {
    let mut findings = Vec::new();
    for (row, spec) in rows_being_authored(tasks, plan) {
        let mut untyped = Vec::new();
        for entry in &spec.precedent {
            let precedent = precedent::parse(entry);
            match precedent.usage {
                Use::Untyped if !entry.trim().is_empty() => untyped.push(entry),
                Use::Extend => findings.extend(extend_outside_finding(row, &precedent)),
                _ => {}
            }
        }
        if !untyped.is_empty() {
            findings.push(Finding {
                class: "plan/precedent-no-use",
                severity: WARNING,
                ids: vec![row.id],
                detail: format!(
                    "task {}'s `precedent` holds {} with no use word; open each entry with \
                     `call`, `extend` or `follow`, or with `none found: <search>`",
                    row.id,
                    quoted_list(&untyped, "nothing")
                ),
            });
        }
    }
    findings
}

/// `precedent` is an `extend` entry of `row`.
fn extend_outside_finding(row: &TaskRow, precedent: &Precedent<'_>) -> Option<Finding> {
    let id = row.id;
    let detail = match precedent.path {
        Some(path) if row.files.iter().any(|entry| owns_folded(entry, path)) => return None,
        Some(path) => {
            let symbol = precedent
                .symbol
                .map_or(String::new(), |symbol| format!("`{symbol}` in "));
            format!(
                "task {id} is to extend {symbol}`{path}`, which no entry of its `files` owns; \
                 add the file, or make the entry `call` or `follow`"
            )
        }
        None => format!("task {id} has an `extend` entry in its `precedent` that names no path"),
    };
    Some(Finding {
        class: "plan/extend-outside-files",
        severity: WARNING,
        ids: vec![id],
        detail,
    })
}

fn milestone_findings(tasks: &Store) -> Vec<Finding> {
    let members = |id: &str| -> Vec<u32> {
        let ids: BTreeSet<u32> = tasks
            .items
            .iter()
            .filter(|row| row.milestone == id)
            .map(|row| row.id)
            .collect();
        ids.into_iter().collect()
    };

    let mut findings = Vec::new();
    let declared: BTreeSet<&str> = tasks
        .milestones
        .iter()
        .filter(|milestone| !tasks.finished_by_drop(milestone))
        .map(|milestone| milestone.id.as_str())
        .collect();
    let stored = milestone_order(tasks);
    for id in declared {
        let gated = tasks
            .milestone(id)
            .is_some_and(|milestone| milestone.gates.iter().any(|gate| !gate.trim().is_empty()));
        if !gated {
            findings.push(Finding {
                class: "plan/milestone-no-gate",
                severity: WARNING,
                ids: members(id),
                detail: format!("milestone `{id}` has no gate"),
            });
        }
    }
    for milestone in tasks
        .milestones
        .iter()
        .filter(|milestone| !tasks.finished_by_drop(milestone))
    {
        if milestone.is_deferred() && milestone.defer_reason.trim().is_empty() {
            findings.push(error(
                "plan/deferred-no-reason",
                members(&milestone.id),
                format!("milestone `{}` is deferred with no reason", milestone.id),
            ));
        }
        let own = stored.iter().position(|id| *id == milestone.id);
        for named in &milestone.after {
            match stored.iter().position(|id| *id == named.as_str()) {
                None => findings.push(error(
                    "plan/milestone-after-unknown",
                    members(&milestone.id),
                    format!(
                        "milestone `{}` is after `{named}`, which names no milestone",
                        milestone.id
                    ),
                )),
                Some(at) if *named == milestone.id || own.is_some_and(|own| at >= own) => {
                    findings.push(error(
                        "plan/milestone-after-forward",
                        members(&milestone.id),
                        format!(
                            "milestone `{}` is after `{named}`, which is not stored before it in \
                             `[[milestones]]`",
                            milestone.id
                        ),
                    ));
                }
                Some(_) => {}
            }
        }
        for (index, probe) in milestone.gate_probes.iter().enumerate() {
            if !milestone.gates.contains(&probe.gate) {
                findings.push(error(
                    "plan/gate-probe-unknown",
                    members(&milestone.id),
                    format!(
                        "milestone `{}`'s `gate_probes[{index}]` probes `{}`, which is no gate of \
                         the milestone",
                        milestone.id, probe.gate
                    ),
                ));
            }
        }
        let metadata = milestone
            .gate_reruns
            .iter()
            .enumerate()
            .map(|(index, meta)| ("gate_reruns", index, &meta.gate))
            .chain(
                milestone
                    .gate_locks
                    .iter()
                    .enumerate()
                    .map(|(index, meta)| ("gate_locks", index, &meta.gate)),
            );
        for (field, index, gate) in metadata {
            if !milestone.gates.contains(gate) {
                findings.push(Finding {
                    class: "plan/gate-meta-unknown",
                    severity: ERROR,
                    ids: members(&milestone.id),
                    detail: format!(
                        "milestone `{}`'s `{field}[{index}]` names `{gate}`, which is no gate of \
                         the milestone",
                        milestone.id
                    ),
                });
            }
        }
        for (index, external) in milestone.external_gates.iter().enumerate() {
            if !milestone.gates.contains(external) {
                findings.push(error(
                    "plan/external-gate-unknown",
                    members(&milestone.id),
                    format!(
                        "milestone `{}`'s `external_gates[{index}]` marks `{external}`, which is \
                         no gate of the milestone",
                        milestone.id
                    ),
                ));
            }
        }
    }
    findings
}

/// The warnings a milestone's gates raise against the runner module and the
/// project's gates config, read from the working tree. A malformed config reads
/// as empty, and each `plan/gate-unrecognised` names why. A milestone
/// [`not_planned`] is skipped, since no gate of it is due.
fn gate_findings(tasks: &Store, root: &Path) -> Vec<Finding> {
    let (config, malformed) = match gates_config::load(root) {
        Ok(config) => (config, String::new()),
        Err(problem) => (
            GatesConfig::default(),
            format!("; `{GATES_CONFIG}` is malformed and was read as empty: {problem}"),
        ),
    };
    let mut findings = Vec::new();
    for milestone in tasks.milestones.iter().filter(|m| !not_planned(tasks, m)) {
        let members = milestone_members(tasks, &milestone.id);
        for gate in milestone
            .gates
            .iter()
            .filter(|gate| !gate.trim().is_empty())
        {
            match runner::recognise(gate, &config) {
                Some(recognised) if recognised.tier == Tier::Suite && recognised.stops_early => {
                    let fix = match &recognised.run_all {
                        Some(args) => format!("add `{args}` to it"),
                        None => "drop the argument that stops it".to_string(),
                    };
                    findings.push(Finding {
                        class: "plan/gate-stops-early",
                        severity: WARNING,
                        ids: members.clone(),
                        detail: format!(
                            "milestone `{}`'s gate `{gate}` is a suite that stops at its first \
                             failure as written, so it hides every later failure behind that \
                             one; {fix}",
                            milestone.id
                        ),
                    });
                }
                Some(recognised)
                    if recognised.tier == Tier::Cheap
                        && config
                            .lookup(gate)
                            .is_none_or(|entry| entry.files.is_none()) =>
                {
                    findings.push(Finding {
                        class: "plan/gate-no-files-form",
                        severity: WARNING,
                        ids: members.clone(),
                        detail: format!(
                            "milestone `{}`'s gate `{gate}` is a cheap check the runner tiers \
                             before the suites, and no `[[gate]]` entry of `{GATES_CONFIG}` gives \
                             it a `files` form, so `plan task-check` cannot run it over a task's \
                             files and a worker's slip waits for the gate: declare its `files` \
                             form, with `paths`, there{malformed}",
                            milestone.id
                        ),
                    });
                }
                Some(_) => {}
                // An external gate reaches outside the working tree and is no
                // test runner or tool the module could know.
                None if milestone.external_gates.contains(gate) => {}
                None => findings.push(Finding {
                    class: "plan/gate-unrecognised",
                    severity: WARNING,
                    ids: members.clone(),
                    detail: format!(
                        "milestone `{}`'s gate `{gate}` is no test runner or tool the runner \
                         module recognises, and no `[[gate]]` entry of `{GATES_CONFIG}` names \
                         it: declare a wrapped command or a tool the module does not know \
                         there, with its `runner` or `tier`{malformed}",
                        milestone.id
                    ),
                }),
            }
        }
        for link in &milestone.base_links {
            if tracked_under(root, link) {
                findings.push(Finding {
                    class: "plan/base-link-tracked",
                    severity: WARNING,
                    ids: members.clone(),
                    detail: format!(
                        "milestone `{}`'s `base_links` holds `{link}`, which has tracked files \
                         under it, so a base tree's checkout already holds it and the link can \
                         never be made: store it in `base_overlays` instead \
                         (`--base-overlay {link}`)",
                        milestone.id
                    ),
                });
            }
        }
    }
    findings.extend(proof_unreadable_findings(tasks, &config));
    findings
}

/// Per `covered` accept check whose `covered_by` is a suite gate of its row's
/// milestone and which is not that gate's own command, one the runner module
/// cannot translate into a pattern over the gate's test ids: the gate cannot
/// prove the test it names exists, so the check is trusted unproved.
fn proof_unreadable_findings(tasks: &Store, config: &GatesConfig) -> Vec<Finding> {
    let mut findings = Vec::new();
    for spec in &tasks.specs {
        let Some(row) = tasks.find_ref(&spec.r#ref) else {
            continue;
        };
        let Some(milestone) = tasks.milestone(&row.milestone) else {
            continue;
        };
        if milestone.is_deferred() {
            continue;
        }
        for (index, accept) in spec.accept.iter().enumerate() {
            let gate = accept.covered_by.as_str();
            let check = accept.check.trim();
            if accept.run_by != RUN_BY_COVERED
                || check.is_empty()
                || !milestone.gates.iter().any(|g| g == gate)
                || check == gate.trim()
            {
                continue;
            }
            let suite = runner::recognise(gate, config).is_some_and(|r| r.tier == Tier::Suite);
            if !suite || runner::narrows(check, gate, config).is_some() {
                continue;
            }
            findings.push(Finding {
                class: "plan/proof-unreadable",
                severity: WARNING,
                ids: vec![row.id],
                detail: format!(
                    "task {}'s `accept[{index}]` `{check}` is covered by the suite gate `{gate}`, \
                     and the runner module cannot read it as a selection of that gate's tests, \
                     so it is trusted unproved: add a `[[gate]]` entry for its runner to \
                     `{GATES_CONFIG}`, or make the check gate-owned",
                    row.id
                ),
            });
        }
    }
    findings
}

/// Whether `git ls-files` shows a file under `path` in the repository at
/// `root`. Outside a git work tree, or when git cannot run, nothing is tracked.
pub(super) fn tracked_under(root: &Path, path: &str) -> bool {
    let path = path.trim();
    if path.is_empty() {
        return false;
    }
    let args = ["--literal-pathspecs", "ls-files", "-z", "--", path];
    git_quiet(root, &args).is_some_and(|listed| !listed.is_empty())
}

/// Per milestone neither deferred nor dropped, the baseline gates with no standing proof.
/// A `fail` proof stands only once a decision records the user accepting it, and
/// a `null-control` proof only while its task is a row of the milestone with an
/// accept entry, since that accept is what runs the base against itself.
fn baseline_findings(tasks: &Store, plan: &PlanStore) -> Vec<Finding> {
    let mut findings = Vec::new();
    for milestone in &tasks.milestones {
        if not_planned(tasks, milestone) {
            continue;
        }
        for gate in &milestone.baseline_gates {
            let proof = milestone
                .baseline_proofs
                .iter()
                .rev()
                .find(|proof| proof.gate == *gate);
            let why = match proof {
                None => "has no baseline proof".to_string(),
                Some(proof) if proof.verdict == BASELINE_PASS => continue,
                Some(proof) if proof.verdict == BASELINE_FAIL => {
                    if baseline_failure_accepted(plan, gate) {
                        continue;
                    }
                    "failed on the unchanged tree and no user decision accepts it".to_string()
                }
                Some(proof) if proof.verdict == BASELINE_NULL_CONTROL => {
                    match null_control_gap(tasks, &milestone.id, proof.task) {
                        None => continue,
                        Some(gap) => format!("has a null-control proof whose {gap}"),
                    }
                }
                Some(proof) => format!("has a proof of unknown verdict `{}`", proof.verdict),
            };
            findings.push(Finding {
                class: "plan/baseline-gate-unproved",
                severity: WARNING,
                ids: milestone_members(tasks, &milestone.id),
                detail: format!(
                    "milestone `{}`'s baseline gate `{gate}` {why}",
                    milestone.id
                ),
            });
        }
    }
    findings
}

/// A decision the user stated or confirmed, not vetoed, whose text names the
/// gate's exact command.
fn baseline_failure_accepted(plan: &PlanStore, gate: &str) -> bool {
    plan.decisions.iter().any(|decision| {
        decision.provenance != Provenance::AgentAssumed
            && !decision.vetoed
            && decision.decision.contains(gate)
    })
}

fn null_control_gap(tasks: &Store, milestone: &str, task: Option<u32>) -> Option<String> {
    let Some(id) = task else {
        return Some("names no task".to_string());
    };
    let Some(row) = tasks.find(id).filter(|row| row.milestone == milestone) else {
        return Some(format!("task {id} is no task of the milestone"));
    };
    if tasks
        .spec_for(&row.r#ref)
        .is_none_or(|spec| spec.accept.is_empty())
    {
        return Some(format!("task {id} holds no accept entry"));
    }
    None
}

/// Per milestone neither deferred nor dropped, recorded as adding or reshaping a UI
/// surface and declaring neither `ui_states` nor surfaces: there is nothing to judge.
fn ui_capture_findings(tasks: &Store) -> Vec<Finding> {
    tasks
        .milestones
        .iter()
        .filter(|m| m.ui == Some(true) && !not_planned(tasks, m))
        .filter(|m| m.ui_states.is_empty() && m.surfaces.is_empty())
        .map(|milestone| Finding {
            class: "plan/ui-capture-missing",
            severity: WARNING,
            ids: milestone_members(tasks, &milestone.id),
            detail: format!(
                "milestone `{}` is recorded as UI work and declares no `ui_states`, so its \
                 visual pass captures nothing",
                milestone.id
            ),
        })
        .collect()
}

/// Per milestone not dropped and holding no surface, one finding naming each
/// `ui_describe` key that is in neither `ui_states` nor `ui_controls`: the visual
/// pass never shows that description to an inspector.
fn ui_describe_findings(tasks: &Store) -> Vec<Finding> {
    tasks
        .milestones
        .iter()
        .filter(|m| m.surfaces.is_empty() && !tasks.finished_by_drop(m))
        .filter_map(|milestone| {
            let unknown: Vec<String> = milestone
                .ui_describe
                .keys()
                .filter(|name| {
                    !milestone.ui_states.contains(name) && !milestone.ui_controls.contains(name)
                })
                .map(|name| format!("`{name}`"))
                .collect();
            (!unknown.is_empty()).then(|| Finding {
                class: "plan/ui-describe-unknown",
                severity: WARNING,
                ids: milestone_members(tasks, &milestone.id),
                detail: format!(
                    "milestone `{}` describes {}, in neither its `ui_states` nor its \
                     `ui_controls`, so no inspector is shown that description",
                    milestone.id,
                    unknown.join(", ")
                ),
            })
        })
        .collect()
}

/// Per milestone not dropped and not yet committed that declares `ui_states` and
/// holds no surface, one finding naming each state or control with no
/// `ui_describe` entry: the visual pass shows a milestone's descriptions only
/// when every name has one, so a single gap leaves every inspector without them.
fn ui_describe_missing_findings(tasks: &Store) -> Vec<Finding> {
    tasks
        .milestones
        .iter()
        .filter(|m| !m.ui_states.is_empty() && m.surfaces.is_empty())
        .filter(|m| !tasks.finished_by_drop(m))
        .filter(|m| !tasks.milestone_committed(&m.id))
        .filter_map(|milestone| {
            let missing: Vec<String> = milestone
                .ui_states
                .iter()
                .chain(&milestone.ui_controls)
                .filter(|name| !milestone.ui_describe.contains_key(name.as_str()))
                .map(|name| format!("`{name}`"))
                .collect();
            (!missing.is_empty()).then(|| Finding {
                class: "plan/ui-describe-missing",
                severity: WARNING,
                ids: milestone_members(tasks, &milestone.id),
                detail: format!(
                    "milestone `{}` gives no description for {}, so its visual pass shows \
                     no inspector any of its descriptions",
                    milestone.id,
                    missing.join(", ")
                ),
            })
        })
        .collect()
}

/// Per pending row, the first row its `needs` reach in its own milestone that
/// holds a gate-run `effect = "external"` accept. That effect exists only once
/// the milestone's gate has run, after every row of the milestone is done.
fn needs_gate_effect_findings(tasks: &Store) -> Vec<Finding> {
    let mut findings = Vec::new();
    for row in &tasks.items {
        if row.status != Status::Pending || row.milestone.is_empty() {
            continue;
        }
        let mut visited: BTreeSet<u32> = BTreeSet::new();
        let mut frontier: Vec<u32> = row.needs.clone();
        let mut hit: Option<(u32, &str)> = None;
        while let Some(id) = frontier.pop() {
            if !visited.insert(id) {
                continue;
            }
            let Some(reached) = tasks.find(id) else {
                continue;
            };
            frontier.extend(reached.needs.iter().copied());
            if reached.id == row.id || reached.milestone != row.milestone {
                continue;
            }
            let external = tasks.spec_for(&reached.r#ref).and_then(|spec| {
                spec.accept.iter().find(|accept| {
                    accept.effect == EFFECT_EXTERNAL && accept.owner() == RUN_BY_GATE
                })
            });
            if let Some(accept) = external
                && hit.is_none_or(|(at, _)| reached.id < at)
            {
                hit = Some((reached.id, accept.check.as_str()));
            }
        }
        if let Some((effect_row, check)) = hit {
            findings.push(Finding {
                class: "plan/needs-gate-effect",
                severity: WARNING,
                ids: vec![row.id],
                detail: format!(
                    "task {} needs task {effect_row}, whose gate-run accept `{check}` has an \
                     external effect; that effect exists only after milestone `{}`'s gate, so \
                     task {} cannot observe it while it runs",
                    row.id, row.milestone, row.id
                ),
            });
        }
    }
    findings
}

fn milestone_members(tasks: &Store, id: &str) -> Vec<u32> {
    let ids: BTreeSet<u32> = tasks
        .items
        .iter()
        .filter(|row| row.milestone == id)
        .map(|row| row.id)
        .collect();
    ids.into_iter().collect()
}

/// The classes a milestone's declared capture states raise. A `look` entry is
/// judged on the milestone's `ui_states` only: a control state is one the
/// inspector must fail, so no behaviour is accepted on it.
fn ui_findings(tasks: &Store, capture_paths: Option<&PathGlobs>) -> Vec<Finding> {
    let capture_paths = capture_paths.filter(|globs| !globs.is_empty());
    let mut findings = Vec::new();
    for milestone in &tasks.milestones {
        if !milestone.ui_states.is_empty()
            && milestone.ui_controls.is_empty()
            && milestone.surfaces.is_empty()
            && !tasks.finished_by_drop(milestone)
        {
            findings.push(error(
                "plan/ui-controls-missing",
                milestone_members(tasks, &milestone.id),
                format!(
                    "milestone `{}` declares `ui_states` and no `ui_controls`, so nothing shows \
                     its inspector fails a planted defect",
                    milestone.id
                ),
            ));
        }
    }
    for spec in &tasks.specs {
        let Some(row) = tasks.find_ref(&spec.r#ref) else {
            continue;
        };
        let id = row.id;
        let milestone = tasks.milestone(&row.milestone);
        let states: &[String] = milestone.map_or(&[], |m| m.ui_states.as_slice());
        let controls: &[String] = milestone.map_or(&[], |m| m.ui_controls.as_slice());
        let mut looked = false;
        for (index, accept) in spec.accept.iter().enumerate() {
            if accept.run_by != RUN_BY_LOOK {
                continue;
            }
            looked = true;
            if states.is_empty() {
                findings.push(error(
                    "plan/look-without-states",
                    vec![id],
                    format!(
                        "task {id}'s `accept[{index}]` is a `look` entry, and milestone `{}` \
                         declares no `ui_states`",
                        row.milestone
                    ),
                ));
                continue;
            }
            let unknown: Vec<&str> = accept
                .states
                .iter()
                .filter(|state| !states.contains(state))
                .map(String::as_str)
                .collect();
            if unknown.is_empty() {
                continue;
            }
            let control = if unknown
                .iter()
                .any(|state| controls.iter().any(|c| c == state))
            {
                "; a control state is the inspector's to fail, never a `look` entry's"
            } else {
                ""
            };
            findings.push(error(
                "plan/look-state-unknown",
                vec![id],
                format!(
                    "task {id}'s `accept[{index}]` names {}, which milestone `{}` does not list \
                     in `ui_states`{control}",
                    quoted_list(&unknown, "no state"),
                    row.milestone
                ),
            ));
        }
        let structural =
            !spec.accept.is_empty() && spec.accept.iter().all(|accept| !accept.writes_build);
        if !states.is_empty()
            && !milestone.is_some_and(|m| m.is_deferred() || !m.surfaces.is_empty())
            && row.status == Status::Pending
            && !looked
            && structural
            && capture_paths
                .is_none_or(|globs| row.files.iter().any(|file| globs.touches_unguessed(file)))
        {
            findings.push(Finding {
                class: "plan/ui-accept-structural",
                severity: WARNING,
                ids: vec![id],
                detail: format!(
                    "task {id} sits in milestone `{}`, which declares `ui_states`, and every \
                     `accept` entry is `writes_build = false` with no `look` entry, so its \
                     behaviour is accepted on reads alone",
                    row.milestone
                ),
            });
        }
    }
    findings
}

/// Per milestone that is not deferred and declares no `ui_states` and no
/// surfaces, the rows whose files touch a `paths` glob of the project's capture
/// config. The config belongs to the project, not the plan, so a malformed one
/// is one warning.
fn ui_scope_findings(tasks: &Store, root: &Path) -> Vec<Finding> {
    let globs = match ui_capture::load_paths(root) {
        Ok(globs) => globs,
        Err(problem) => {
            return vec![Finding {
                class: "plan/ui-milestone-no-states",
                severity: WARNING,
                ids: Vec::new(),
                detail: format!("`{UI_CAPTURE_CONFIG}` is malformed: {problem}"),
            }];
        }
    };
    if globs.is_empty() {
        return Vec::new();
    }
    let declared: BTreeSet<&str> = tasks.milestones.iter().map(|m| m.id.as_str()).collect();
    let mut findings = Vec::new();
    for id in declared {
        if tasks
            .milestone(id)
            .is_some_and(|m| m.is_deferred() || !m.ui_states.is_empty() || !m.surfaces.is_empty())
        {
            continue;
        }
        let mut rows: BTreeSet<u32> = BTreeSet::new();
        let mut files: BTreeSet<String> = BTreeSet::new();
        for row in tasks.items.iter().filter(|row| row.milestone == id) {
            for file in &row.files {
                if globs.touches_unguessed(file) {
                    rows.insert(row.id);
                    files.insert(normal_path(file));
                }
            }
        }
        if rows.is_empty() {
            continue;
        }
        let files: Vec<&str> = files.iter().map(String::as_str).collect();
        findings.push(Finding {
            class: "plan/ui-milestone-no-states",
            severity: WARNING,
            ids: rows.into_iter().collect(),
            detail: format!(
                "milestone `{id}` declares no `ui_states`, yet its rows edit {}, under the \
                 `paths` of `{UI_CAPTURE_CONFIG}`",
                quoted_list(&files, "no file")
            ),
        });
    }
    findings
}

/// Per milestone, the `needs` links inside it whose two rows share a file and
/// nothing else: no contract naming both, and no premise of the later row at
/// `after:<earlier>`. Such a link serialises the milestone only because one
/// file holds both edits, which splitting the file before approval would undo.
fn file_chain_findings(tasks: &Store, plan: &PlanStore) -> Vec<Finding> {
    let declared: BTreeSet<&str> = tasks
        .milestones
        .iter()
        .map(|milestone| milestone.id.as_str())
        .collect();
    let mut findings = Vec::new();
    for milestone in declared {
        let rows: Vec<&TaskRow> = tasks
            .items
            .iter()
            .filter(|row| row.milestone == milestone)
            .collect();
        let member = |id: u32| rows.iter().find(|row| row.id == id).copied();
        let mut links: Vec<(u32, u32, Vec<&str>)> = Vec::new();
        for row in &rows {
            for &need in &row.needs {
                let Some(earlier) = member(need) else {
                    continue;
                };
                let shared: Vec<&str> = row
                    .files
                    .iter()
                    .filter(|file| earlier.files.iter().any(|theirs| overlaps(theirs, file)))
                    .map(String::as_str)
                    .collect();
                if !shared.is_empty() && !link_has_reason(tasks, plan, earlier, row) {
                    links.push((earlier.id, row.id, shared));
                }
            }
        }
        if links.is_empty() {
            continue;
        }
        links.sort();
        let ids: BTreeSet<u32> = links.iter().flat_map(|(a, b, _)| [*a, *b]).collect();
        let described: Vec<String> = links
            .iter()
            .map(|(a, b, shared)| format!("{a} -> {b} over {}", quoted_list(shared, "no file")))
            .collect();
        findings.push(Finding {
            class: "plan/file-only-chain",
            severity: INFO,
            ids: ids.into_iter().collect(),
            detail: format!(
                "milestone `{milestone}`: {} share a file and no contract or premise; its \
                 longest needs chain is {} of {} rows",
                described.join(", "),
                longest_chain(&rows),
                rows.len()
            ),
        });
    }
    findings
}

/// Per milestone after the first, in `[[milestones]]` order, the rows that
/// could join an earlier one: the milestone after the latest one holding a
/// direct need, whose gate the row may wait on, or the first when it has no
/// needs. A deferred milestone is a boundary its plan chose and a dropped one
/// never runs, so neither raises anything or is a target: the row is offered
/// the next milestone that is planned instead. A row with a need in no listed milestone is left out.
fn milestone_width_findings(tasks: &Store) -> Vec<Finding> {
    let order = milestone_order(tasks);
    let index_of = |milestone: &str| order.iter().position(|id| *id == milestone);
    let row_index = |id: u32| {
        tasks
            .items
            .iter()
            .find(|row| row.id == id)
            .and_then(|row| index_of(&row.milestone))
    };

    let skipped = |id: &str| {
        tasks
            .milestone(id)
            .is_some_and(|milestone| not_planned(tasks, milestone))
    };

    let mut findings = Vec::new();
    for (index, milestone) in order.iter().enumerate().skip(1) {
        if skipped(milestone) {
            continue;
        }
        let rows: Vec<&TaskRow> = tasks
            .items
            .iter()
            .filter(|row| row.milestone == *milestone)
            .collect();
        let mut waiting: Vec<(u32, usize)> = Vec::new();
        for row in &rows {
            let Some(placed) = row
                .needs
                .iter()
                .map(|&need| row_index(need))
                .collect::<Option<Vec<usize>>>()
            else {
                continue;
            };
            let earliest = placed.iter().copied().max().map_or(0, |latest| latest + 1);
            if let Some(target) = (earliest..index).find(|&at| !skipped(order[at])) {
                waiting.push((row.id, target));
            }
        }
        if waiting.is_empty() {
            continue;
        }
        waiting.sort();
        let described: Vec<String> = waiting
            .iter()
            .map(|(id, target)| format!("{id} could join `{}`", order[*target]))
            .collect();
        findings.push(Finding {
            class: "plan/milestone-width",
            severity: INFO,
            ids: waiting.iter().map(|(id, _)| *id).collect(),
            detail: format!(
                "milestone `{milestone}`: {}; {} of {} rows could start with an earlier \
                 milestone",
                described.join(", "),
                waiting.len(),
                rows.len()
            ),
        });
    }
    findings
}

/// Per milestone after the first, the earlier milestones it does not depend on
/// through `needs`, `coupling` or `after`, at any distance: the dependency pick
/// may run it before them. A dropped milestone is in neither list. A store whose milestone graph cannot be formed is
/// left to the classes that report why.
fn milestone_order_findings(tasks: &Store) -> Vec<Finding> {
    let Ok(direct) = milestones::upstream(tasks) else {
        return Vec::new();
    };
    let reach = |start: &str| -> BTreeSet<&str> {
        let mut seen: BTreeSet<&str> = BTreeSet::new();
        let mut frontier = vec![start];
        while let Some(id) = frontier.pop() {
            for up in direct.get(id).into_iter().flatten() {
                if seen.insert(up.as_str()) {
                    frontier.push(up.as_str());
                }
            }
        }
        seen
    };

    let live = without_dropped(tasks);
    let order = milestone_order(&live);
    let mut findings = Vec::new();
    for (index, milestone) in order.iter().enumerate().skip(1) {
        let ups = reach(milestone);
        let unordered: Vec<&str> = order[..index]
            .iter()
            .copied()
            .filter(|earlier| !ups.contains(earlier))
            .collect();
        if unordered.is_empty() {
            continue;
        }
        findings.push(Finding {
            class: "plan/milestone-order-unqualified",
            severity: WARNING,
            ids: Vec::new(),
            detail: format!(
                "milestone `{milestone}` does not depend on {}, so /implement may run it \
                 first; add `--after <id>` to `{milestone}` where the earlier one must go first",
                quoted_list(&unordered, "no milestone")
            ),
        });
    }
    findings
}

/// `[[milestones]]` ids in store order, each once.
fn milestone_order(tasks: &Store) -> Vec<&str> {
    let mut order: Vec<&str> = Vec::new();
    for milestone in &tasks.milestones {
        if !order.contains(&milestone.id.as_str()) {
            order.push(milestone.id.as_str());
        }
    }
    order
}

/// A contract naming both rows, or a premise of `later` waiting on `earlier`,
/// is a reason for the edge beyond the file the two rows share.
fn link_has_reason(tasks: &Store, plan: &PlanStore, earlier: &TaskRow, later: &TaskRow) -> bool {
    let contracted = plan
        .contracts
        .iter()
        .any(|contract| contract.tasks.contains(&earlier.id) && contract.tasks.contains(&later.id));
    let waited = format!("after:{}", earlier.id);
    let premised = tasks
        .spec_for(&later.r#ref)
        .is_some_and(|spec| spec.premises.iter().any(|premise| premise.at == waited));
    contracted || premised
}

/// The most rows on one `needs` path inside `rows`. A cycle, which `dag/cycle`
/// reports, is cut where the walk re-enters it.
fn longest_chain(rows: &[&TaskRow]) -> usize {
    fn depth(
        id: u32,
        rows: &[&TaskRow],
        memo: &mut std::collections::BTreeMap<u32, usize>,
        walking: &mut BTreeSet<u32>,
    ) -> usize {
        if let Some(known) = memo.get(&id) {
            return *known;
        }
        if !walking.insert(id) {
            return 0;
        }
        let needs = rows
            .iter()
            .find(|row| row.id == id)
            .map(|row| row.needs.clone())
            .unwrap_or_default();
        let deepest = needs
            .into_iter()
            .filter(|need| rows.iter().any(|row| row.id == *need))
            .map(|need| depth(need, rows, memo, walking))
            .max()
            .unwrap_or(0);
        walking.remove(&id);
        memo.insert(id, deepest + 1);
        deepest + 1
    }
    let mut memo = std::collections::BTreeMap::new();
    let mut walking = BTreeSet::new();
    rows.iter()
        .map(|row| depth(row.id, rows, &mut memo, &mut walking))
        .max()
        .unwrap_or(0)
}

fn error(class: &'static str, ids: Vec<u32>, detail: String) -> Finding {
    Finding {
        class,
        severity: ERROR,
        ids,
        detail,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn flow_with(document: &str) -> tempfile::TempDir {
        let dir = tempfile::tempdir().expect("tempdir");
        fs::create_dir_all(dir.path().join("design")).expect("design dir");
        fs::write(dir.path().join("design/store.md"), document).expect("document");
        dir
    }

    #[test]
    fn a_description_of_an_unknown_state_is_reported() {
        let mut milestone = MilestoneSpec::new("A", "the cart");
        milestone.ui_states = vec!["empty-cart".to_string()];
        milestone.ui_controls = vec!["clipped-total".to_string()];
        for (name, text) in [
            ("empty-cart", "the cart with no items, at /cart"),
            ("clipped-total", "the cart with three items, at /cart"),
        ] {
            milestone
                .ui_describe
                .insert(name.to_string(), text.to_string());
        }
        let mut tasks = Store::default();
        tasks.milestones.push(milestone);
        assert!(
            ui_describe_findings(&tasks).is_empty(),
            "a state and a control described are both known"
        );

        tasks.milestones[0]
            .ui_describe
            .insert("full-cart".to_string(), "the cart, full".to_string());
        let findings = ui_describe_findings(&tasks);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert_eq!(findings[0].class, "plan/ui-describe-unknown");
        assert_eq!(findings[0].severity, WARNING);
        assert!(
            findings[0].detail.contains("`full-cart`")
                && !findings[0].detail.contains("`empty-cart`"),
            "{}",
            findings[0].detail
        );
    }

    #[test]
    fn a_state_or_control_with_no_description_is_reported_until_committed() {
        let mut milestone = MilestoneSpec::new("A", "the cart");
        milestone.ui_states = vec!["empty-cart".to_string(), "full-cart".to_string()];
        milestone.ui_controls = vec!["clipped-total".to_string()];
        milestone.ui_describe.insert(
            "empty-cart".to_string(),
            "the cart with no items, at /cart".to_string(),
        );
        let mut tasks = Store::default();
        tasks.milestones.push(milestone);

        let findings = ui_describe_missing_findings(&tasks);
        assert_eq!(findings.len(), 1, "{findings:?}");
        assert_eq!(findings[0].class, "plan/ui-describe-missing");
        assert_eq!(findings[0].severity, WARNING);
        let detail = &findings[0].detail;
        assert!(
            detail.contains("`full-cart`")
                && detail.contains("`clipped-total`")
                && !detail.contains("`empty-cart`"),
            "{detail}"
        );

        tasks.items.push(TaskRow {
            id: 1,
            r#ref: "task-1".to_string(),
            title: "Task 1".to_string(),
            effort: crate::tasks::schema::Effort::S,
            status: Status::Done,
            milestone: "A".to_string(),
            files: vec!["t1.rs".to_string()],
            needs: Vec::new(),
            coupling: Vec::new(),
            action: String::new(),
            detail: String::new(),
            agent: String::new(),
            commit: "abc1234".to_string(),
        });
        assert!(
            ui_describe_missing_findings(&tasks).is_empty(),
            "a committed milestone is history"
        );

        tasks.items.clear();
        for name in ["full-cart", "clipped-total"] {
            tasks.milestones[0]
                .ui_describe
                .insert(name.to_string(), "the cart, full".to_string());
        }
        assert!(
            ui_describe_missing_findings(&tasks).is_empty(),
            "every state and control described"
        );
    }

    #[test]
    fn a_section_runs_to_the_next_heading_no_deeper_than_its_own() {
        let flow = flow_with(
            "# Store\n\n## Locking\nTake it.\n\n### Order\nOuter first.\n\n## Sidecars\nLater.\n",
        );
        assert_eq!(
            design_section(flow.path(), "design/store.md#locking").as_deref(),
            Some("## Locking\nTake it.\n\n### Order\nOuter first.")
        );
        assert_eq!(
            design_section(flow.path(), "design/store.md#order").as_deref(),
            Some("### Order\nOuter first.")
        );
    }

    #[test]
    fn crlf_reads_as_lf_and_a_heading_alone_is_a_live_anchor() {
        let flow = flow_with("## Locking\r\nTake it.\r\n\r\n## Empty\r\n");
        assert_eq!(
            design_section(flow.path(), "design/store.md#locking").as_deref(),
            Some("## Locking\nTake it.")
        );
        assert_eq!(
            design_section(flow.path(), "design/store.md#empty").as_deref(),
            Some("## Empty")
        );
    }

    #[test]
    fn a_heading_in_a_fence_is_no_anchor_and_ends_no_section() {
        let flow = flow_with("## Locking\n```\n## Fenced\n```\nAfter.\n");
        assert!(design_section(flow.path(), "design/store.md#fenced").is_none());
        assert_eq!(
            design_section(flow.path(), "design/store.md#locking").as_deref(),
            Some("## Locking\n```\n## Fenced\n```\nAfter.")
        );
    }

    #[test]
    fn headings_slug_by_the_ref_rule_and_repeats_are_numbered() {
        let flow = flow_with("## Setup & `Config`\nOne.\n\n## Notes\nTwo.\n\n## Notes\nThree.\n");
        assert!(design_section(flow.path(), "design/store.md#setup-config").is_some());
        assert_eq!(
            design_section(flow.path(), "design/store.md#notes-2").as_deref(),
            Some("## Notes\nThree.")
        );
    }

    #[test]
    fn a_citation_that_leaves_design_or_names_no_anchor_reads_as_absent() {
        let flow = flow_with("## Locking\nTake it.\n");
        fs::write(flow.path().join("brief.md"), "## Locking\nOutside.\n").expect("brief");
        for citation in [
            "design/store.md",
            "design/store.md#",
            "design/missing.md#locking",
            "design/store.md#unlocking",
            "brief.md#locking",
            "design/../brief.md#locking",
            "../brief.md#locking",
        ] {
            assert!(
                design_section(flow.path(), citation).is_none(),
                "`{citation}` must not resolve"
            );
        }
    }

    #[test]
    fn sections_are_found_by_title_whatever_the_capitals_level_or_fence() {
        let source = "# x\n\n### Success Criteria\n\nOne.\n````md\n```\n### Unknowns\n```\n````\n\
                      #### Success criteria\nTwo.\n\n### Unknowns\nNone.";
        let found = sections_titled(source, "Success criteria");
        let [(at, body)] = found.as_slice() else {
            panic!("one section, its nested repeat included: {found:?}");
        };
        assert!(source[*at..].starts_with(body));
        assert!(body.starts_with("\nOne.\n"), "{body}");
        assert!(body.ends_with("Two.\n\n"), "{body}");
        assert_eq!(
            sections_titled(source, "Unknowns"),
            [(source.len() - "None.".len(), "None.")]
        );
        assert!(sections_titled(source, "Intent").is_empty());
    }

    #[test]
    fn a_heading_under_request_is_no_section_of_the_brief() {
        for request in ["## Request", "# Request"] {
            let source = format!("{request}\n## Intent\nTheirs.\n\n## Intent\nOurs.\n");
            assert_eq!(
                sections_titled(&source, "Intent"),
                [(source.len() - "Ours.\n".len(), "Ours.\n")]
            );
            let found = sections_titled(&source, "Request");
            let [(_, body)] = found.as_slice() else {
                panic!("one section: {found:?}");
            };
            assert!(body.starts_with("## Intent\nTheirs."), "{body}");
        }
    }

    #[test]
    fn a_title_held_twice_gives_both_sections_at_their_offsets() {
        let source = "## Intent\r\nOne.\r\n## INTENT\r\nTwo.\r\n## Intent";
        let found = sections_titled(source, "Intent");
        let bodies: Vec<&str> = found.iter().map(|(_, body)| *body).collect();
        assert_eq!(bodies, ["One.\r\n", "Two.\r\n", ""]);
        for (at, body) in found {
            assert!(source[at..].starts_with(body));
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_word_reads_as_a_path_inside_or_outside_the_root() {
        let dir = tempfile::tempdir().expect("tempdir");
        let root = dir.path().canonicalize().expect("canonical root");
        let absolute = root.join("web/index.ts");
        let absolute = absolute.to_str().expect("UTF-8");
        let inside = |word: &str| named_path(word, &root).map(|path| path.inside);
        assert_eq!(inside(absolute), Some(Some("web/index.ts".to_string())));
        assert_eq!(inside("~/x"), Some(None));
        for word in [root.to_str().expect("UTF-8"), "a\\.b", ":/web"] {
            assert_eq!(inside(word), None, "{word}");
        }
    }

    #[test]
    fn a_comment_or_a_bare_sub_heading_does_not_fill_a_section() {
        let source = "## Intent\n<!-- what\nmust hold -->\n\n### Later\n\n## Non-goals\nNone.\n";
        let outline = Outline::of(source);
        assert!(!section_has_content(&outline, "Intent"));
        assert!(section_has_content(&outline, "Non-goals"));
        assert!(!section_has_content(&outline, "Scope budget"));
    }

    fn gated_store(gates: &str) -> Store {
        let text = format!(
            r#"
schema_version = {SCHEMA_VERSION}

[[milestones]]
id = "A"
rationale = "first"
gates = [{gates}]

[[items]]
id = 1
ref = "one"
title = "One"
effort = "S"
status = "pending"
milestone = "A"
files = ["src/one.rs"]
"#,
            SCHEMA_VERSION = crate::tasks::schema::SCHEMA_VERSION
        );
        let doc: toml::Value = toml::from_str(&text).expect("fixture parses");
        crate::tasks::schema::from_toml(&doc).expect("fixture is a task store")
    }

    fn no_files_form(tasks: &Store, root: &Path) -> Vec<Finding> {
        gate_findings(tasks, root)
            .into_iter()
            .filter(|finding| finding.class == "plan/gate-no-files-form")
            .collect()
    }

    #[test]
    fn gate_no_files_form_warns_on_a_cheap_gate_until_its_files_form_is_declared() {
        let root = tempfile::tempdir().expect("tempdir");
        let tasks = gated_store(
            r#""cargo nextest run --no-fail-fast", "cargo clippy --all-targets", "cargo fmt -- --check""#,
        );
        let found = no_files_form(&tasks, root.path());
        assert_eq!(found.len(), 2, "{found:?}");
        assert!(found.iter().all(|f| f.severity == WARNING && f.ids == [1]));
        assert!(found[0].detail.contains("`cargo clippy --all-targets`"));
        assert!(found[0].detail.contains(GATES_CONFIG));
        assert!(found[1].detail.contains("`cargo fmt -- --check`"));

        fs::create_dir_all(root.path().join(".claude")).expect("config dir");
        fs::write(
            root.path().join(GATES_CONFIG),
            "[[gate]]\nmatch = '^cargo clippy'\ntier = \"cheap\"\n\
             files = \"cargo clippy --all-targets\"\npaths = [\"src/**/*.rs\"]\n\n\
             [[gate]]\nmatch = '^cargo fmt'\ntier = \"cheap\"\n",
        )
        .expect("gates config");
        let found = no_files_form(&tasks, root.path());
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].detail.contains("`cargo fmt -- --check`"));
    }

    #[test]
    fn gate_no_files_form_is_quiet_for_a_suite() {
        let root = tempfile::tempdir().expect("tempdir");
        let suite = gated_store(r#""cargo nextest run --no-fail-fast""#);
        assert!(no_files_form(&suite, root.path()).is_empty());
    }
}
