//! `tomlctl review` — the review store over `.claude/flows/<slug>/review.toml`
//! or `.claude/review/<scope>.toml`, one module per substrate or verb.
//!
//! A verb's clap arguments live in its own module beside the code that runs
//! them, and its args type implements [`Verb`]. Registering a verb is its
//! `mod` line, its [`ReviewOp`] variant and its one-line arm in [`dispatch`].

use std::fmt::Display;

use anyhow::Result;
use clap::Subcommand;

use crate::cli::{ItemIds, ReviewStore};
pub(super) use crate::errors::refusal as invalid;

pub(crate) mod catalogue;
mod fields;
mod matching;
mod store;

mod add;
mod anchor;
mod apply;
pub(crate) mod bounds;
mod catalogue_cmd;
mod cells;
mod cover;
mod digest;
mod escalation;
pub(crate) mod facade;
mod query;
mod recheck;
mod reconcile;
mod reproduce;
mod resolve;
mod run_show;
mod runs;
mod schedule;
mod schema_out;
mod select;
mod settle;
mod stats;
mod survey;
mod target;
mod tier;
mod triage;
mod verdict;

// The vocabularies review verbs check their flags against after parsing, for
// `capabilities` to publish.
pub(crate) use cover::SEAL_STATUSES;
pub(crate) use fields::{
    COMMANDS, Depth, FINDING_STATUSES, Family, Kind, ReproduceVerdict, Role, Route, SETTLE_TIERS,
    Severity, VERDICT_BY, VERDICTS,
};
pub(crate) use query::BLOCKED_ON_FILTERS;
pub(crate) use schema_out::TARGETS as SCHEMA_TARGETS;
pub(crate) use stats::AXES as STATS_AXES;
pub(crate) use triage::CONVERT_KINDS;
// The entry points for readers outside the review group, so that no field
// name of the store, and no check a fix row is minted with, is spelled
// outside it.
pub(crate) use schedule::{is_anchor_check, is_gone_check_of, is_reproduce_status};
pub(crate) use store::{
    PlanCover, from_toml, implementer_findings, load as load_review_store, plan_family,
    reproduce_state, resolve as resolve_review_store, to_toml,
};
pub(crate) use tier::Tier;

/// `review` subcommand cluster. Every verb but `catalogue` and `schema`
/// names its store with exactly one of `--slug` or `--scope`; the store
/// stamps its own `last_updated`, so no verb takes `--no-stamp`.
#[derive(Subcommand)]
#[allow(clippy::large_enum_variant)]
pub(crate) enum ReviewOp {
    /// Start, patch, finish, list or show review runs.
    Run {
        #[command(subcommand)]
        op: runs::ReviewRunOp,
    },

    /// Evaluate the vocabulary's stack, diff and health detectors and record
    /// each true signal with the directories it matched.
    Survey(survey::ReviewSurveyArgs),

    /// Propose a coverage map (`--propose`), or append cells from NDJSON.
    Plan(cells::ReviewPlanArgs),

    /// Record a cell's coverage status and note, sealing the cell.
    Cover(cover::ReviewCoverArgs),

    /// Write one cell's full finding set, superseding its earlier unverified rows.
    Add(add::ReviewAddArgs),

    /// Upsert a verdict on (finding, `--by`, `--seat`), or a batch from NDJSON.
    Verdict(verdict::ReviewVerdictArgs),

    /// Resolve every finding whose `same_as` has complete verdicts, after linking each `--same-as` pair.
    Resolve(resolve::ReviewResolveArgs),

    /// Record reproduce verdicts on findings from NDJSON, upserted on
    /// (finding, flow, milestone, round, by). Never changes a finding's status.
    Reproduce(reproduce::ReviewReproduceArgs),

    /// Exit 0 when each named finding's current reproduction has the
    /// `--expect` verdict, 1 otherwise. Writes nothing.
    #[command(name = "reproduce-status")]
    ReproduceStatus(reproduce::ReviewReproduceStatusArgs),

    /// List findings, filtered, through a role projection.
    List(query::ReviewListArgs),

    /// Print findings or cells through a role projection.
    Show(query::ReviewShowArgs),

    /// Exit 0 when a finding's anchor holds in the working tree, 1 when it
    /// does not. Writes nothing.
    Anchor(anchor::ReviewAnchorArgs),

    /// A run's counts, coverage gaps, unverified ids and items awaiting a decision.
    Digest(digest::ReviewDigestArgs),

    /// The sorted distinct plan targets a re-check covers: with `--run`, every
    /// `applied.target` and `addressed` entry of the run's findings; with
    /// `--milestone`, every record that milestone's workers are held to and the
    /// removal of its last surface since a finished plan run. Writes nothing.
    #[command(name = "recheck-targets")]
    RecheckTargets(recheck::ReviewRecheckTargetsArgs),

    /// Write a run's markdown report and print its path and a counts line.
    Report(digest::ReviewReportArgs),

    /// Disposition findings, moving only those still at `--expect-status`.
    Triage(triage::ReviewTriageArgs),

    /// Record what became of a settle proposal for a finding blocked on
    /// evidence: accepted with its tier and fix, refuted, or deferred.
    Settle(settle::ReviewSettleArgs),

    /// Store the escalations a wave's agents raised on their cells, with ids
    /// `<cell>:<n>` triage can name.
    Escalation {
        #[command(subcommand)]
        op: escalation::ReviewEscalationOp,
    },

    /// Write the record edits open plan findings on a flow carry, by tier,
    /// each compare-and-set against its `expect`.
    Apply(apply::ReviewApplyArgs),

    /// Yield, refute, audit and outcome rates per lens, probe or run. Writes nothing.
    Stats(stats::ReviewStatsArgs),

    /// Mint fix tasks in a flow's task store from open defect and cleanup
    /// findings, and mark each finding `scheduled` with its task.
    Schedule(schedule::ReviewScheduleArgs),

    /// Move each finding scheduled into a flow by its task's state: resolved
    /// once the task is committed, open again when the task is gone or deferred.
    Reconcile(reconcile::ReviewReconcileArgs),

    /// Merge the lens catalogue's layers and print its index.
    Catalogue(catalogue_cmd::ReviewCatalogueArgs),

    /// Print a JSON Schema built from the field catalogue.
    Schema(schema_out::ReviewSchemaArgs),
}

/// A review verb's entry point, implemented by its args type in the verb's
/// module. A verb that names a store resolves it with [`store_target`].
trait Verb {
    fn run(self) -> Result<()>;
}

pub(crate) fn dispatch(op: ReviewOp) -> Result<()> {
    match op {
        ReviewOp::Run { op } => op.run(),
        ReviewOp::Survey(args) => args.run(),
        ReviewOp::Plan(args) => args.run(),
        ReviewOp::Cover(args) => args.run(),
        ReviewOp::Add(args) => args.run(),
        ReviewOp::Verdict(args) => args.run(),
        ReviewOp::Resolve(args) => args.run(),
        ReviewOp::Reproduce(args) => args.run(),
        ReviewOp::ReproduceStatus(args) => args.run(),
        ReviewOp::List(args) => args.run(),
        ReviewOp::Show(args) => args.run(),
        ReviewOp::Anchor(args) => args.run(),
        ReviewOp::Digest(args) => args.run(),
        ReviewOp::RecheckTargets(args) => args.run(),
        ReviewOp::Report(args) => args.run(),
        ReviewOp::Triage(args) => args.run(),
        ReviewOp::Settle(args) => args.run(),
        ReviewOp::Escalation { op } => op.run(),
        ReviewOp::Apply(args) => args.run(),
        ReviewOp::Stats(args) => args.run(),
        ReviewOp::Schedule(args) => args.run(),
        ReviewOp::Reconcile(args) => args.run(),
        ReviewOp::Catalogue(args) => args.run(),
        ReviewOp::Schema(args) => args.run(),
    }
}

/// The store `--slug` or `--scope` names.
fn store_target(store: &ReviewStore) -> Result<store::Target> {
    store::resolve(store.slug.as_deref(), store.scope.as_deref())
}

/// The finding ids `verb` is given, trimmed, without blanks or repeats, in
/// the order given. Refuses an empty list.
fn distinct_ids(raw: ItemIds, verb: &str) -> Result<Vec<String>> {
    let ids = crate::convert::distinct(
        raw.into_ids()
            .iter()
            .map(|id| id.trim())
            .filter(|id| !id.is_empty())
            .map(str::to_string),
    );
    if ids.is_empty() {
        return Err(invalid(format!("{verb}: no finding ids given")));
    }
    Ok(ids)
}

/// `head`, then each refused row on a line of its own.
fn refused_rows(head: &str, refused: &[impl Display]) -> String {
    let mut text = head.to_string();
    for row in refused {
        text.push_str(&format!("\n{row}"));
    }
    text
}

/// The refusal of an `--ndjson` batch that landed nothing, worded as
/// [`refused_rows`].
fn refused_batch(head: &str, refused: &[impl Display]) -> anyhow::Error {
    crate::items::batch_err(refused_rows(head, refused))
}

#[cfg(test)]
mod tests {
    use clap::Parser;

    use super::*;
    use crate::errors::TaggedError;
    use crate::test_support::{on_cli_stack, with_root, write};

    #[derive(Parser)]
    struct Cli {
        #[command(subcommand)]
        op: ReviewOp,
    }

    /// A store of one run and two cells, `C2` naming a run it does not hold.
    const STORE: &str = "schema_version = 3\n\n\
        [[runs]]\nid = \"U1\"\nfamily = \"code\"\ndepth = \"standard\"\nbase = \"e23b918\"\n\n\
        [[cells]]\nid = \"C1\"\nrun = \"U1\"\nwave = 1\nslice = [\"src/a.rs\"]\nstatus = \"assigned\"\n\n\
        [[cells]]\nid = \"C2\"\nrun = \"U9\"\nwave = 1\nslice = [\"src/a.rs\"]\nstatus = \"assigned\"\n\n\
        [[cells.escalations]]\nn = 1\nwave = 1\ntext = \"who owns the lock?\"\nstatus = \"open\"\n";

    #[test]
    fn an_unknown_run_is_not_found_from_every_verb() {
        let verbs: &[&[&str]] = &[
            &["add", "--run", "U9", "--cell", "C1", "--ndjson", "ROWS"],
            &["cover", "C2", "--status", "covered", "--note", "read"],
            &["digest", "--run", "U9"],
            &["escalation", "record", "--run", "U9", "--ndjson", "ROWS"],
            &["escalation", "fix", "C2:1", "--ndjson", "ROWS"],
            &["plan", "--run", "U9", "--ndjson", "ROWS"],
            &["plan", "--run", "U9", "--propose"],
            &["recheck-targets", "--run", "U9"],
            &["report", "--run", "U9", "--out", ".claude/report.md"],
            &["resolve", "--run", "U9"],
            &["run", "finish", "U9"],
            &["run", "show", "U9"],
            &["run", "update", "U9", "--set-json", "agents=1"],
        ];
        on_cli_stack(|| {
            with_root(|root| {
                let path = store::resolve(None, Some("demo")).unwrap().path;
                write(root, ".claude/review/demo.toml", STORE.as_bytes());
                write(
                    root,
                    "rows.ndjson",
                    b"{\"cell\": \"C1\", \"text\": \"why\"}\n",
                );
                let rows = root.join("rows.ndjson").to_string_lossy().into_owned();
                for verb in verbs {
                    let args = verb
                        .iter()
                        .map(|arg| if *arg == "ROWS" { rows.as_str() } else { arg });
                    let argv = ["review"]
                        .into_iter()
                        .chain(args)
                        .chain(["--scope", "demo"]);
                    let parsed = Cli::try_parse_from(argv)
                        .unwrap_or_else(|e| panic!("{verb:?} does not parse: {e}"));
                    let err = dispatch(parsed.op).expect_err("the run is unknown");
                    let tag = err.downcast_ref::<TaggedError>().expect("a tagged error");
                    assert_eq!(tag.kind.as_str(), "not_found", "{verb:?}: {err:#}");
                    assert_eq!(tag.file.as_deref(), Some(path.as_path()), "{verb:?}");
                    assert!(
                        err.to_string().ends_with("no run U9 in this store"),
                        "{verb:?}: {err:#}"
                    );
                }
                let after = std::fs::read(root.join(".claude/review/demo.toml")).unwrap();
                assert_eq!(after, STORE.as_bytes(), "nothing was written");
            });
        });
    }

    #[test]
    fn a_refused_batch_lists_each_row_and_names_its_argument() {
        let err = refused_batch("review plan: nothing was written:", &["one", "two"]);
        assert_eq!(
            err.to_string(),
            "review plan: nothing was written:\none\ntwo"
        );
        let tag = err.downcast_ref::<TaggedError>().expect("a tagged error");
        assert_eq!(tag.kind.as_str(), "validation");
        assert!(tag.arg.is_some());
    }
}
