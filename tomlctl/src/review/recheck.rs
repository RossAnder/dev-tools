//! `review recheck-targets` — the plan targets a re-check covers. Of one run:
//! each `applied.target` a tool or user edit wrote and each `addressed` entry
//! an author's hand edit recorded, over the findings the run minted. Of one
//! milestone: the records its workers are held to, and its `surfaces` when the
//! last surface a finished plan run digested was removed since.

use std::collections::BTreeSet;

use anyhow::Result;
use clap::Args;
use serde_json::json;
use toml::Value as TomlValue;

use super::store::{self, PlanCover, Store, Target};
use crate::cli::{ReadIntegrityArgs, ReviewStore};
use crate::output::print_json_line;
use crate::plan::target::{PlanDigest, milestone_digest, removed_surfaces};

#[derive(Args)]
pub(crate) struct ReviewRecheckTargetsArgs {
    #[command(flatten)]
    pub(crate) store: ReviewStore,
    #[arg(
        long = "run",
        value_name = "RUN",
        required_unless_present = "milestone",
        conflicts_with = "milestone",
        help = "The plan run re-checked"
    )]
    pub(crate) run: Option<String>,
    #[arg(
        long = "milestone",
        value_name = "ID",
        conflicts_with = "scope",
        help = "The milestone of the --slug flow a small review covers; the flow needs no review store"
    )]
    pub(crate) milestone: Option<String>,
    #[command(flatten)]
    pub(crate) integrity: ReadIntegrityArgs,
}

impl super::Verb for ReviewRecheckTargetsArgs {
    fn run(self) -> Result<()> {
        let target = super::store_target(&self.store)?;
        match &self.milestone {
            // `--scope` is refused beside `--milestone`, so the key is the flow's slug.
            Some(id) => {
                let finished = if target.path.is_file() {
                    store::load(&target.path, &self.integrity)?.digested_plan_runs()
                } else {
                    Vec::new()
                };
                let digest = milestone_targets(&target.key, id, &self.integrity, &finished)?;
                let targets: Vec<&String> = digest.keys().collect();
                print_json_line(&json!({"milestone": id, "targets": targets}))
            }
            None => {
                let run = self
                    .run
                    .as_deref()
                    .expect("clap requires --run without --milestone");
                print_run_targets(&target, run, &self.integrity)
            }
        }
    }
}

const VERB: &str = "review recheck-targets";

/// The targets a review of milestone `id` alone covers: the milestone's own
/// records and its last surface where one a run in `finished` digested was
/// removed. `review run start` records what `recheck-targets` prints.
pub(super) fn milestone_targets(
    slug: &str,
    id: &str,
    integrity: &ReadIntegrityArgs,
    finished: &[(PlanCover, PlanDigest)],
) -> Result<PlanDigest> {
    let mut digest = milestone_digest(slug, id, integrity)?;
    digest.extend(removed_surfaces(&digest, finished));
    Ok(digest)
}

fn print_run_targets(target: &Target, run: &str, integrity: &ReadIntegrityArgs) -> Result<()> {
    let stored = store::load(&target.path, integrity)?;
    store::find_run(&stored, run, &target.path, VERB)?;
    let targets: BTreeSet<&str> = recheck_targets(&stored, run).collect();
    print_json_line(&json!({"run": run, "targets": targets}))
}

/// Each non-empty `applied.target` and `addressed` entry on the findings run
/// `run` minted, unsorted and possibly repeated. `review run start` digests
/// the same set for a re-check, so the two cannot drift.
pub(super) fn recheck_targets<'a>(store: &'a Store, run: &'a str) -> impl Iterator<Item = &'a str> {
    store
        .findings
        .iter()
        .filter(move |finding| finding.run == run)
        .flat_map(|finding| {
            let applied = finding
                .rest
                .get("applied")
                .and_then(TomlValue::as_table)
                .and_then(|applied| applied.get("target"))
                .and_then(TomlValue::as_str);
            applied.into_iter().chain(finding.list("addressed"))
        })
        .filter(|target| !target.is_empty())
}
