//! Store path resolution and locked load/mutate over a flow's `plan.toml`,
//! and the digest that decides whether a brief has changed.
//!
//! `mutate` converts through `schema::from_toml` / `schema::to_toml` inside
//! the `io::mutate_doc` closure, so the exclusive lock and the sidecar write
//! apply unchanged. Every mutation restamps `last_updated`; nothing else writes
//! it.
//!
//! `mutate` never creates `plan.toml`: seeding it would silently open a flow
//! that `plan open` never did. Only `plan open` bootstraps it.

use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde_json::Value as JsonValue;
use toml::Value as TomlValue;

use super::schema::{self, Door, PlanStore, Provenance, Run, RunState};
use super::target::{plan_digest, review_delta};
use crate::cli::{
    ReadIntegrityArgs, WriteIntegrityArgs, read_integrity_opts, write_integrity_opts,
};
use crate::errors::{ErrorKind, tagged_err};
use crate::integrity::sha256_hex_crlf_folded;
use crate::io::{OnMissing, mutate_doc, read_doc, repo_or_cwd_root, strict_read_check};
use crate::layout;
use crate::review::{PlanCover, Tier, plan_family};
use crate::tasks::schema::{Accept, Store};
use crate::tasks::{load_store, resolve_store_path};

pub(crate) use crate::layout::BRIEF_FILE;
use crate::layout::PLAN_FILE;
pub(super) use crate::layout::REVIEW_STORE_FILE;
pub(super) const REVIEW_STEP: &str = "review";

/// `<root>/.claude/flows/<slug>/plan.toml`. The flow-init slug rule admits
/// neither a separator nor a `..`, which is the only thing keeping `--slug`
/// from reaching outside `.claude/flows/`.
pub(crate) fn resolve(slug: &str) -> Result<PathBuf> {
    crate::flow::validate_slug(slug)?;
    Ok(layout::flow_dir(&repo_or_cwd_root()?, slug).join(PLAN_FILE))
}

/// `<root>/docs/flows/<slug>`, holding the files agents author with Write and
/// Edit: `brief.md`, `design/` and `notes/`. Writes under `.claude/` are protected
/// paths that no allow rule can pre-approve, so these live outside it. The slug
/// rule keeps `--slug` from reaching outside `docs/flows/`.
pub(crate) fn authored_dir(slug: &str) -> Result<PathBuf> {
    crate::flow::validate_slug(slug)?;
    Ok(layout::flow_docs_dir(&repo_or_cwd_root()?, slug))
}

/// The containment anchor for authored files: the root's real path joined with
/// `authored`'s spelling, so a symlink at any directory below the root cannot move
/// the anchor along with the files it contains. A path outside the root, which only
/// a unit test builds, anchors on its own real path.
pub(super) fn authored_anchor(authored: &Path) -> Result<PathBuf> {
    let root = repo_or_cwd_root()?;
    match authored.strip_prefix(&root) {
        Ok(relative) => Ok(root
            .canonicalize()
            .with_context(|| format!("resolving {}", root.display()))?
            .join(relative)),
        Err(_) => authored
            .canonicalize()
            .with_context(|| format!("resolving {}", authored.display())),
    }
}

/// Where a flow's brief resolves.
pub(crate) enum BriefPath {
    Absent,
    /// The brief, or a directory above it, links outside the authored anchor.
    Outside,
    At(PathBuf),
}

/// The brief's real path, held inside [`authored_anchor`] so that a symlink at
/// the brief or at any directory between it and the root cannot move it out.
pub(crate) fn locate_brief(authored: &Path) -> Result<BriefPath> {
    let path = authored.join(BRIEF_FILE);
    let resolved = match path.canonicalize() {
        Ok(resolved) => resolved,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Ok(BriefPath::Absent),
        Err(err) => return Err(err).with_context(|| format!("resolving {}", path.display())),
    };
    if resolved.starts_with(authored_anchor(authored)?) {
        Ok(BriefPath::At(resolved))
    } else {
        Ok(BriefPath::Outside)
    }
}

/// The brief's bytes, `None` when it is absent or resolves outside `authored`, so a
/// symlink cannot inline another file into a `plan view` prompt.
pub(super) fn read_brief(authored: &Path) -> Result<Option<Vec<u8>>> {
    let BriefPath::At(resolved) = locate_brief(authored)? else {
        return Ok(None);
    };
    fs::read(&resolved)
        .map(Some)
        .with_context(|| format!("reading {}", resolved.display()))
}

/// The flow directory holding a store path `resolve` built.
pub(super) fn flow_dir(plan_path: &Path) -> &Path {
    plan_path
        .parent()
        .expect("a resolved store path sits in its flow directory")
}

/// The plan-family part of a flow's `review.toml`, which `plan gate`, `plan approve`
/// and `plan stage` all read so that none of them can disagree with another.
#[derive(Debug, Default, Clone, PartialEq)]
pub(super) struct PlanReviewState {
    /// The finished runs that count as a review of the plan, so none that
    /// covered one milestone.
    pub(super) finished_runs: Vec<String>,
    pub(super) unfinished_runs: Vec<String>,
    pub(super) applied: Vec<AppliedEdit>,
    pub(super) open: Vec<OpenReviewRow>,
    /// The review delta: targets changed since the latest finished run that
    /// digested them, by `target::review_delta`.
    pub(super) delta: Vec<String>,
}

/// A plan finding whose edit `review apply` wrote, with `old` and `new` decoded.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct AppliedEdit {
    pub(super) id: String,
    pub(super) target: String,
    pub(super) tier: String,
    pub(super) by: String,
    pub(super) summary: String,
    pub(super) old: JsonValue,
    pub(super) new: JsonValue,
}

/// An open plan finding. `recheck` marks one minted by a run that re-checks
/// another; empty strings stand for absent fields.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct OpenReviewRow {
    pub(super) id: String,
    pub(super) kind: String,
    pub(super) severity: String,
    pub(super) tier: String,
    pub(super) target: String,
    pub(super) summary: String,
    pub(super) recheck: bool,
}

impl PlanReviewState {
    /// Open findings of a tier only the user settles, `user` or `question`,
    /// which `--review ran` refuses.
    pub(super) fn open_user_owned(&self) -> impl Iterator<Item = &OpenReviewRow> {
        self.open
            .iter()
            .filter(|f| Tier::parse(&f.tier).is_some_and(Tier::is_users))
    }

    /// Applied findings that wrote a `spec.accept` entry still stored without a
    /// probe. An entry since changed again or removed is no longer theirs to name,
    /// and one `plan probes` never runs can never gain a probe, so it is not named.
    pub(super) fn unprobed_accept_edits(&self, tasks: &Store) -> Vec<&str> {
        self.applied
            .iter()
            .filter(|finding| {
                let Some(r#ref) = accept_target_ref(&finding.target) else {
                    return false;
                };
                let Some(spec) = tasks.spec_for(r#ref) else {
                    return false;
                };
                written_entries(&finding.new).any(|entry| {
                    spec.accept.iter().any(|stored| {
                        stored.probe.is_none()
                            && super::probes::skip_reason(stored).is_none()
                            && entry_matches(entry, stored)
                    })
                })
            })
            .map(|finding| finding.id.as_str())
            .collect()
    }

    /// Why review cannot count as run, empty when it is settled. `NoFinishedRun`
    /// comes alone; the rest come in declaration order.
    pub(super) fn unsettled(&self, tasks: &Store) -> Vec<Unsettled<'_>> {
        if self.finished_runs.is_empty() {
            return vec![Unsettled::NoFinishedRun];
        }
        let mut reasons = Vec::new();
        if !self.unfinished_runs.is_empty() {
            reasons.push(Unsettled::UnfinishedRuns(
                self.unfinished_runs.iter().map(String::as_str).collect(),
            ));
        }
        let user: Vec<&str> = self.open_user_owned().map(|f| f.id.as_str()).collect();
        if !user.is_empty() {
            reasons.push(Unsettled::OpenUserOwned(user));
        }
        let unprobed = self.unprobed_accept_edits(tasks);
        if !unprobed.is_empty() {
            reasons.push(Unsettled::UnprobedAcceptEdits(unprobed));
        }
        reasons
    }
}

/// One reason a plan review cannot count as run, each carrying the ids it names.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Unsettled<'a> {
    NoFinishedRun,
    UnfinishedRuns(Vec<&'a str>),
    OpenUserOwned(Vec<&'a str>),
    UnprobedAcceptEdits(Vec<&'a str>),
}

impl std::fmt::Display for Unsettled<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::NoFinishedRun => {
                write!(
                    f,
                    "no finished plan-family run in `{REVIEW_STORE_FILE}`; a run on one \
                     milestone does not count"
                )
            }
            Self::UnfinishedRuns(ids) => {
                write!(f, "unfinished plan-family runs: {}", ids.join(", "))
            }
            Self::OpenUserOwned(ids) => write!(
                f,
                "open user-tier or question-tier findings, to accept, veto or answer: {}",
                ids.join(", ")
            ),
            Self::UnprobedAcceptEdits(ids) => write!(
                f,
                "applied findings left a `spec.accept` entry unprobed, so run `plan probes`: {}",
                ids.join(", ")
            ),
        }
    }
}

/// The row ref of a `task:<ref>.spec.accept` target, with or without an `[n]` or
/// `[+]` selector.
fn accept_target_ref(target: &str) -> Option<&str> {
    let rest = target.strip_prefix("task:")?;
    let (r#ref, tail) = rest.split_once(".spec.accept")?;
    (tail.is_empty() || tail.starts_with('[')).then_some(r#ref)
}

/// The accept entries a `new` value wrote: one entry, every entry of a whole-list
/// replacement, or none for a removal.
fn written_entries(new: &JsonValue) -> impl Iterator<Item = &JsonValue> {
    let entries = match new {
        JsonValue::Array(entries) => entries.as_slice(),
        JsonValue::Object(_) => std::slice::from_ref(new),
        _ => &[],
    };
    entries.iter().filter(|entry| entry.is_object())
}

/// Whether a written entry describes `stored`: every field it carries agrees, and
/// it carries at least one.
fn entry_matches(entry: &JsonValue, stored: &Accept) -> bool {
    let strings = [
        ("behaviour", &stored.behaviour),
        ("check", &stored.check),
        ("kind", &stored.kind),
        ("positive", &stored.positive),
        ("run_by", &stored.run_by),
        ("covered_by", &stored.covered_by),
        ("effect", &stored.effect),
    ];
    let mut compared = false;
    for (key, value) in strings {
        if let Some(given) = entry.get(key) {
            compared = true;
            if given.as_str() != Some(value.as_str()) {
                return false;
            }
        }
    }
    if let Some(given) = entry.get("writes_build") {
        compared = true;
        if given.as_bool() != Some(stored.writes_build) {
            return false;
        }
    }
    if let Some(given) = entry.get("states") {
        compared = true;
        let matches = given.as_array().is_some_and(|given| {
            given.len() == stored.states.len()
                && given
                    .iter()
                    .zip(&stored.states)
                    .all(|(given, stored)| given.as_str() == Some(stored.as_str()))
        });
        if !matches {
            return false;
        }
    }
    compared
}

impl OpenReviewRow {
    /// A critical or major defect, or anything a re-check run raised.
    pub(super) fn is_gate_risk(&self) -> bool {
        self.recheck
            || (self.kind == KIND_DEFECT && matches!(self.severity.as_str(), "critical" | "major"))
    }
}

const KIND_DEFECT: &str = "defect";

/// A flow without `review.toml` has an empty state. Only plan-family runs
/// and findings count.
pub(super) fn plan_review_state(flow_dir: &Path) -> Result<PlanReviewState> {
    let path = flow_dir.join(REVIEW_STORE_FILE);
    if !path.exists() {
        return Ok(PlanReviewState::default());
    }
    let family = plan_family(&path)?;
    let mut state = PlanReviewState::default();
    for run in family.runs {
        if !run.finished {
            state.unfinished_runs.push(run.id);
            continue;
        }
        if run.cover != PlanCover::Milestone {
            state.finished_runs.push(run.id);
        }
    }
    if !family.digested.is_empty() {
        let slug = flow_dir
            .file_name()
            .and_then(|name| name.to_str())
            .context("the flow directory has no UTF-8 name")?;
        state.delta = review_delta(&plan_digest(slug)?, &family.digested);
    }
    for finding in family.findings {
        if let Some(applied) = finding.applied {
            state.applied.push(AppliedEdit {
                id: finding.id.clone(),
                target: applied.target,
                tier: applied.tier,
                by: applied.by,
                summary: finding.summary.clone(),
                old: applied.old,
                new: applied.new,
            });
        }
        if finding.open {
            state.open.push(OpenReviewRow {
                id: finding.id,
                kind: finding.kind,
                severity: finding.severity,
                tier: finding.tier,
                target: finding.target,
                summary: finding.summary,
                recheck: finding.recheck,
            });
        }
    }
    Ok(state)
}

/// The review step's runs recorded as skipped, in store order.
pub(super) fn skipped_reviews(plan: &PlanStore) -> impl Iterator<Item = &Run> {
    plan.runs
        .iter()
        .filter(|run| run.step == REVIEW_STEP && run.state() == RunState::Skipped)
}

/// Why `plan approve` would refuse the plan's surfaced decisions, `None` when every
/// one is answered.
pub(super) fn unanswered_decisions(plan: &PlanStore) -> Option<String> {
    let unanswered: Vec<&str> = plan
        .decisions
        .iter()
        .filter(|d| d.is_unanswered())
        .map(|d| d.id.as_str())
        .collect();
    (!unanswered.is_empty()).then(|| {
        format!(
            "surfaced decisions still agent-assumed, so unanswered: {}",
            unanswered.join(", ")
        )
    })
}

/// Why `plan approve` would refuse the plan's one-way doors the agent assumed and never
/// put to the user, `None` when there is none. One the user stated or confirmed, or
/// one surfaced, is never named here: a surfaced one still agent-assumed is
/// [`unanswered_decisions`]'s.
pub(super) fn silent_one_way_decisions(plan: &PlanStore) -> Option<String> {
    let silent: Vec<&str> = plan
        .decisions
        .iter()
        .filter(|d| {
            d.door == Door::OneWay && d.provenance == Provenance::AgentAssumed && !d.surfaced
        })
        .map(|d| d.id.as_str())
        .collect();
    (!silent.is_empty()).then(|| {
        format!(
            "one-way decisions agent-assumed and never surfaced: {}; surface each to the user \
             with plan decide",
            silent.join(", ")
        )
    })
}

/// The plan's open runs in store order, so the oldest row comes first.
pub(super) fn open_runs(plan: &PlanStore) -> Vec<&Run> {
    plan.runs.iter().filter(|run| run.is_open()).collect()
}

/// An open run may be alive or dead, and only the caller can tell, so the choice is
/// the caller's.
pub(super) fn relaunch_or_abandon(step: &str) -> String {
    format!("relaunch step {step} or plan run abandon --step {step} --reason <why>")
}

/// Read the store at `path`. Under `--verify-integrity` the sidecar check
/// runs first, under a shared lock, so a write mid-swap cannot be read as a
/// mismatch.
pub(crate) fn load(path: &Path, integrity: &ReadIntegrityArgs) -> Result<PlanStore> {
    require_plan_store(path)?;
    strict_read_check(path, integrity.strict_read)?;
    read_doc(path, read_integrity_opts(integrity), |doc| {
        parse_store(path, doc)
    })
}

/// The store at `path` for a caller that only consults it: `None` when it is
/// missing or does not read. No sidecar check runs.
pub(crate) fn load_readable(path: &Path) -> Option<PlanStore> {
    load(path, &ReadIntegrityArgs::unverified()).ok()
}

/// The flow's task store, read strictly for a plan verb: a missing store is an
/// error, and a flow with no plan either is refused as [`require_plan_store`] does.
pub(super) fn load_tasks(slug: &str, verify_integrity: bool) -> Result<Store> {
    let path = resolve_store_path(Some(slug), None)?;
    if !path.exists() {
        require_plan_store(&resolve(slug)?)?;
    }
    load_store(
        &path,
        &ReadIntegrityArgs {
            verify_integrity,
            strict_read: true,
        },
    )
}

/// `schema::from_toml` with its failure tagged `kind=parse` and carrying the path,
/// so a store that parses but fails validation reports like one that does not parse.
fn parse_store(path: &Path, doc: &TomlValue) -> Result<PlanStore> {
    schema::from_toml(doc).map_err(|err| {
        tagged_err(
            ErrorKind::Parse,
            Some(path.to_path_buf()),
            format!("parsing {}: {err:#}", path.display()),
        )
    })
}

/// Refuses a flow with no `plan.toml`, for readers and writers alike. Nothing here
/// can tell a mistyped slug from a flow not yet opened, so the message covers both.
/// Runs ahead of the write pipeline, so a mistyped slug leaves no directory behind.
pub(crate) fn require_plan_store(path: &Path) -> Result<()> {
    if path.is_file() {
        return Ok(());
    }
    let slug = path
        .parent()
        .and_then(Path::file_name)
        .map(|name| name.to_string_lossy())
        .unwrap_or_default();
    Err(tagged_err(
        ErrorKind::NotFound,
        Some(path.to_path_buf()),
        format!(
            "flow `{slug}` has no plan.toml; run `tomlctl plan open --slug {slug}` first, the \
             only verb that gives a flow its plan store. If the slug is mistyped, correct it"
        ),
    ))
}

/// Run `f` over the parsed store inside the write pipeline's exclusive lock
/// and write the result back with `last_updated` restamped. `f` returning
/// `Err` persists nothing, and a missing store is refused (`require_plan_store`).
pub(crate) fn mutate<T>(
    path: &Path,
    integrity: &WriteIntegrityArgs,
    f: impl FnOnce(&mut PlanStore) -> Result<T>,
) -> Result<T> {
    require_plan_store(path)?;
    let today = crate::time::today_toml_date()?;
    let mut outcome = None;
    mutate_doc(
        path,
        integrity.allow_outside,
        write_integrity_opts(integrity),
        OnMissing::Error,
        |doc| {
            let mut store = parse_store(path, doc)?;
            outcome = Some(f(&mut store)?);
            store.last_updated = Some(today);
            *doc = schema::to_toml(&store);
            Ok(())
        },
    )?;
    Ok(outcome.expect("mutate_doc reports success only after running the closure"))
}

/// SHA-256 of a brief with CRLF folded to LF, so that a checkout's line endings
/// never read as a change to intent. Lone CRs are content and stay.
pub(crate) fn brief_digest(bytes: &[u8]) -> String {
    sha256_hex_crlf_folded(bytes)
}

#[cfg(test)]
mod tests {
    use super::super::schema::tests::fixture;
    use super::*;
    use crate::errors::TaggedError;
    use crate::integrity::{hex_lower, sidecar_path, verify_integrity};
    use crate::test_support::with_root;
    use sha2::{Digest, Sha256};

    const SLUG: &str = "whimsical-hugging-puppy";

    fn read_args(verify: bool) -> ReadIntegrityArgs {
        ReadIntegrityArgs {
            verify_integrity: verify,
            strict_read: false,
        }
    }

    fn write_args() -> WriteIntegrityArgs {
        WriteIntegrityArgs {
            allow_outside: false,
            no_write_integrity: false,
            verify_integrity: false,
            strict_integrity: false,
            no_create: false,
        }
    }

    fn store_path(root: &Path) -> PathBuf {
        root.join(".claude")
            .join("flows")
            .join(SLUG)
            .join(PLAN_FILE)
    }

    fn seed_store(path: &Path) {
        std::fs::create_dir_all(path.parent().expect("a flow dir")).unwrap();
        std::fs::write(path, "schema_version = 1\n").unwrap();
    }

    #[test]
    fn load_reads_back_every_record_mutate_wrote() {
        with_root(|root| {
            let path = store_path(root);
            seed_store(&path);
            let written = fixture();
            mutate(&path, &write_args(), |store| {
                *store = written.clone();
                Ok(())
            })
            .expect("the existing store is written");

            assert!(
                sidecar_path(&path).exists(),
                "the same write must leave a .sha256 sidecar"
            );
            verify_integrity(&path).expect("the sidecar matches the written bytes");

            let read = load(&path, &read_args(true)).expect("the store loads");
            let stamped = read.last_updated;
            assert_ne!(
                stamped, written.last_updated,
                "every mutation restamps last_updated"
            );
            assert_eq!(
                read,
                schema::PlanStore {
                    last_updated: stamped,
                    ..written
                }
            );
        });
    }

    #[test]
    fn a_failing_closure_leaves_the_store_untouched() {
        with_root(|root| {
            let path = store_path(root);
            seed_store(&path);
            let before = std::fs::read(&path).unwrap();
            let err = mutate(&path, &write_args(), |_store| {
                Err::<(), _>(anyhow::anyhow!("refused"))
            })
            .expect_err("the closure's error propagates");
            assert!(err.to_string().contains("refused"), "{err}");
            assert_eq!(
                std::fs::read(&path).unwrap(),
                before,
                "a refused mutation must persist nothing"
            );
        });
    }

    #[test]
    fn a_missing_store_is_refused_naming_plan_open_and_creates_nothing() {
        with_root(|root| {
            let path = store_path(root);
            let err = mutate(&path, &write_args(), |_store| Ok(()))
                .expect_err("only `plan open` creates the store");
            let message = format!("{err:#}");
            assert!(
                message.contains(&format!("tomlctl plan open --slug {SLUG}")),
                "{message}"
            );
            assert!(
                !path.parent().expect("a flow dir").exists(),
                "the refusal must not create the flow directory"
            );
        });
    }

    #[test]
    fn a_newer_store_is_left_untouched_by_a_mutation() {
        with_root(|root| {
            let path = store_path(root);
            std::fs::create_dir_all(path.parent().expect("a flow dir")).unwrap();
            let body = format!(
                "schema_version = {}\nfuture = true\n",
                schema::SCHEMA_VERSION + 1
            );
            std::fs::write(&path, &body).unwrap();

            let err = mutate(&path, &write_args(), |_store| Ok(()))
                .expect_err("a newer store is refused");
            assert!(format!("{err:#}").contains("upgrade tomlctl"), "{err:#}");
            assert_eq!(std::fs::read_to_string(&path).unwrap(), body);
        });
    }

    fn assert_tagged_parse(err: &anyhow::Error, path: &Path) {
        let tagged = err
            .downcast_ref::<TaggedError>()
            .unwrap_or_else(|| panic!("a tagged error, got: {err:#}"));
        assert!(matches!(tagged.kind, ErrorKind::Parse), "{tagged:?}");
        assert_eq!(tagged.file.as_deref(), Some(path));
    }

    /// Syntactically valid TOML whose root fails the schema: a newer version.
    #[test]
    fn a_store_failing_schema_validation_reports_kind_parse_with_its_path() {
        with_root(|root| {
            let path = store_path(root);
            std::fs::create_dir_all(path.parent().expect("a flow dir")).unwrap();
            let body = format!("schema_version = {}\n", schema::SCHEMA_VERSION + 1);
            std::fs::write(&path, &body).unwrap();

            let err = load(&path, &read_args(false)).expect_err("load validates");
            assert_tagged_parse(&err, &path);
            assert!(format!("{err:#}").contains("upgrade tomlctl"), "{err:#}");

            let err = mutate(&path, &write_args(), |_store| Ok(())).expect_err("mutate validates");
            assert_tagged_parse(&err, &path);
            assert_eq!(std::fs::read_to_string(&path).unwrap(), body);
        });
    }

    #[test]
    fn a_closure_error_keeps_its_own_kind() {
        with_root(|root| {
            let path = store_path(root);
            seed_store(&path);
            let err = mutate(&path, &write_args(), |_store| {
                Err::<(), _>(anyhow::anyhow!("refused"))
            })
            .expect_err("the closure's error propagates");
            assert!(err.downcast_ref::<TaggedError>().is_none(), "{err:#}");
        });
    }

    #[test]
    fn resolve_joins_the_flow_dir_and_refuses_traversal() {
        with_root(|root| {
            assert_eq!(resolve(SLUG).expect("slug resolves"), store_path(root));
            for bad in ["..", "../escape", "a/b", "a\\b", "", "Upper", "-lead"] {
                assert!(resolve(bad).is_err(), "slug `{bad}` must be refused");
            }
        });
    }

    #[test]
    fn authored_dir_sits_under_docs_and_refuses_traversal() {
        with_root(|root| {
            assert_eq!(
                authored_dir(SLUG).expect("slug resolves"),
                root.join("docs").join("flows").join(SLUG)
            );
            for bad in ["..", "../escape", "a/b", "a\\b", "", "Upper", "-lead"] {
                assert!(authored_dir(bad).is_err(), "slug `{bad}` must be refused");
            }
        });
    }

    const REVIEW_STORE: &str = r#"
schema_version = 3

[[runs]]
id = "U1"
family = "plan"
depth = "standard"
finished = "2026-11-09T10:00:00Z"

[[runs]]
id = "U2"
family = "plan"
depth = "quick"
rechecks = "U1"

[[runs]]
id = "U3"
family = "code"
depth = "standard"

[[findings]]
id = "F1"
run = "U1"
family = "plan"
kind = "defect"
severity = "major"
status = "resolved"
summary = "Accept check tests nothing."
applied = { at = "2026-11-09T10:05:00Z", tier = "mechanical", target = "task:t1.spec.accept[0]", old = '{"behaviour":"b","check":"old"}', new = '{"behaviour":"b","check":"new"}', by = "tool" }

[[findings]]
id = "F2"
run = "U1"
family = "plan"
kind = "defect"
severity = "minor"
status = "open"
tier = "user"
target = "decision:D1.why"
summary = "Why is thin."

[[findings]]
id = "F3"
run = "U2"
family = "plan"
kind = "cleanup"
status = "open"
tier = "cited"
target = "task:t1.files"
summary = "Re-check raised this."

[[findings]]
id = "F4"
run = "U3"
family = "code"
kind = "defect"
severity = "critical"
status = "open"
summary = "Not a plan finding."
"#;

    fn review_state(body: &str) -> PlanReviewState {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join(REVIEW_STORE_FILE), body).unwrap();
        plan_review_state(dir.path()).expect("the review store reads")
    }

    fn accept(check: &str, probed: bool) -> Accept {
        Accept {
            behaviour: "b".to_string(),
            check: check.to_string(),
            kind: String::new(),
            positive: String::new(),
            writes_build: false,
            run_by: String::new(),
            covered_by: String::new(),
            states: Vec::new(),
            effect: String::new(),
            expected_s: None,
            probe: probed.then(schema_probe),
        }
    }

    fn schema_probe() -> crate::tasks::schema::Probe {
        crate::tasks::schema::Probe {
            at: "2026-11-09T10:10:00Z".to_string(),
            neg_rc: Some(1),
            pos_rc: None,
            verdict: "healthy".to_string(),
            tree: None,
        }
    }

    #[test]
    fn an_entry_naming_states_matches_only_the_same_states_in_order() {
        let mut stored = accept("", false);
        stored.run_by = "look".to_string();
        stored.states = vec!["wide".to_string(), "narrow".to_string()];
        let entry = |value| serde_json::json!({"behaviour": "b", "states": value});
        assert!(entry_matches(
            &entry(serde_json::json!(["wide", "narrow"])),
            &stored
        ));
        assert!(!entry_matches(&entry(serde_json::json!(["wide"])), &stored));
        assert!(!entry_matches(
            &entry(serde_json::json!(["narrow", "wide"])),
            &stored
        ));
        assert!(!entry_matches(&entry(serde_json::json!("wide")), &stored));
        assert!(entry_matches(
            &serde_json::json!({"behaviour": "b"}),
            &stored
        ));
    }

    fn tasks_with_accept(entry: Accept) -> Store {
        let mut tasks = Store::default();
        tasks.specs.push(crate::tasks::schema::TaskSpec {
            r#ref: "t1".to_string(),
            outcome: String::new(),
            constraints: Vec::new(),
            accept: vec![entry],
            premises: Vec::new(),
            means: Vec::new(),
            design: Vec::new(),
            precedent: Vec::new(),
            executor: String::new(),
            surface: String::new(),
        });
        tasks
    }

    #[test]
    fn review_state_reads_only_plan_family_runs_and_findings() {
        let state = review_state(REVIEW_STORE);
        assert_eq!(state.finished_runs, ["U1"]);
        assert_eq!(state.unfinished_runs, ["U2"]);
        assert_eq!(state.applied.len(), 1);
        let applied = &state.applied[0];
        assert_eq!(applied.target, "task:t1.spec.accept[0]");
        assert_eq!(applied.tier, "mechanical");
        assert_eq!(
            applied.new,
            serde_json::json!({"behaviour": "b", "check": "new"})
        );
        let open: Vec<(&str, bool)> = state
            .open
            .iter()
            .map(|f| (f.id.as_str(), f.recheck))
            .collect();
        assert_eq!(open, [("F2", false), ("F3", true)]);
        assert!(
            !state.open[0].is_gate_risk(),
            "a minor defect is no gate risk"
        );
        assert!(state.open[1].is_gate_risk(), "a re-check finding always is");
    }

    #[test]
    fn a_missing_review_store_is_an_empty_state() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            plan_review_state(dir.path()).unwrap(),
            PlanReviewState::default()
        );
    }

    #[test]
    fn an_applied_accept_edit_without_a_probe_is_named() {
        let state = review_state(REVIEW_STORE);
        assert_eq!(
            state.unprobed_accept_edits(&tasks_with_accept(accept("new", false))),
            ["F1"]
        );
        assert!(
            state
                .unprobed_accept_edits(&tasks_with_accept(accept("new", true)))
                .is_empty(),
            "a re-probed entry is settled"
        );
        assert!(
            state
                .unprobed_accept_edits(&tasks_with_accept(accept("other", false)))
                .is_empty(),
            "an entry changed since is no longer the finding's"
        );
    }

    #[test]
    fn an_applied_edit_to_an_entry_probes_never_runs_is_not_named() {
        let state = review_state(REVIEW_STORE);
        let mut build = accept("new", false);
        build.writes_build = true;
        assert!(
            state
                .unprobed_accept_edits(&tasks_with_accept(build))
                .is_empty(),
            "a writes_build entry can never gain a probe"
        );
    }

    #[test]
    fn unsettled_names_every_reason_and_its_ids() {
        let state = review_state(REVIEW_STORE);
        assert_eq!(
            state.unsettled(&tasks_with_accept(accept("new", false))),
            [
                Unsettled::UnfinishedRuns(vec!["U2"]),
                Unsettled::OpenUserOwned(vec!["F2"]),
                Unsettled::UnprobedAcceptEdits(vec!["F1"]),
            ]
        );
        assert_eq!(
            review_state("schema_version = 3\n").unsettled(&Store::default()),
            [Unsettled::NoFinishedRun]
        );
        assert_eq!(
            Unsettled::NoFinishedRun.to_string(),
            format!(
                "no finished plan-family run in `{REVIEW_STORE_FILE}`; a run on one milestone \
                 does not count"
            )
        );
    }

    /// A never reviewed flow of milestones `A` and `B`, whose store holds one
    /// finished run on `B` with the digests of the plan as it stood then.
    #[test]
    fn a_finished_run_on_one_milestone_leaves_the_plan_unreviewed() {
        with_root(|root| {
            let path = store_path(root);
            seed_store(&path);
            let flow = path.parent().expect("a flow dir");
            let tasks = |action: &str| {
                format!(
                    "schema_version = 8\n\n\
                     [[milestones]]\nid = \"A\"\nrationale = \"first\"\n\n\
                     [[milestones]]\nid = \"B\"\nrationale = \"second\"\n\n\
                     [[items]]\nid = 1\nref = \"first\"\ntitle = \"First\"\neffort = \"S\"\n\
                     status = \"done\"\nmilestone = \"A\"\naction = \"{action}\"\n\n\
                     [[items]]\nid = 2\nref = \"second\"\ntitle = \"Second\"\neffort = \"S\"\n\
                     status = \"pending\"\nmilestone = \"B\"\naction = \"{action}\"\n"
                )
            };
            let tasks_path = resolve_store_path(Some(SLUG), None).expect("the slug resolves");
            std::fs::write(&tasks_path, tasks("as reviewed")).unwrap();
            let digest: Vec<String> =
                super::super::target::milestone_digest(SLUG, "B", &read_args(false))
                    .expect("the milestone digests")
                    .iter()
                    .map(|(key, sha)| format!("\"{key}\" = \"{sha}\""))
                    .collect();
            assert!(!digest.is_empty());
            let run = format!(
                "schema_version = 3\n\n[[runs]]\nid = \"U1\"\nfamily = \"plan\"\n\
                 depth = \"quick\"\nfinished = \"2026-11-09T10:00:00Z\"\n\
                 recheck_milestone = \"B\"\nplan_digest = {{ {} }}\n",
                digest.join(", ")
            );
            std::fs::write(flow.join(REVIEW_STORE_FILE), &run).unwrap();

            let state = plan_review_state(flow).expect("the review store reads");
            assert!(state.finished_runs.is_empty(), "{state:?}");
            assert_eq!(
                state.unsettled(&Store::default()),
                [Unsettled::NoFinishedRun]
            );
            assert!(state.delta.is_empty(), "{:?}", state.delta);

            std::fs::write(&tasks_path, tasks("edited since")).unwrap();
            let state = plan_review_state(flow).expect("the review store reads");
            assert_eq!(state.delta, ["task:second.action"]);

            let open = run.replace("finished = \"2026-11-09T10:00:00Z\"\n", "");
            std::fs::write(flow.join(REVIEW_STORE_FILE), open).unwrap();
            let state = plan_review_state(flow).expect("the review store reads");
            assert_eq!(state.unfinished_runs, ["U1"]);
        });
    }

    #[test]
    fn line_endings_alone_do_not_change_a_brief_digest() {
        let lf = b"# Intent\n\nStop the retry storm.\n";
        let crlf = b"# Intent\r\n\r\nStop the retry storm.\r\n";
        assert_eq!(brief_digest(lf), brief_digest(crlf));
        assert_eq!(brief_digest(lf), hex_lower(&Sha256::digest(lf)));
    }

    #[test]
    fn a_changed_word_changes_a_brief_digest() {
        assert_ne!(
            brief_digest(b"# Intent\r\nStop the retry storm.\r\n"),
            brief_digest(b"# Intent\r\nStart the retry storm.\r\n")
        );
        assert_ne!(brief_digest(b"a\rb"), brief_digest(b"a\nb"));
    }
}
