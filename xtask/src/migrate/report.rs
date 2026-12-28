//! The per-repository report `cargo xtask migrate` prints.

use std::fmt::Write as _;
use std::path::Path;

use tomlctl::layout::{INPUTS_STORE, REGISTRY_STORE, SETTINGS_FILE};

use super::Options;
use super::classify::{Blocker, Discard, RepoPlan};

pub(crate) fn render(
    folder: &Path,
    plans: &[RepoPlan],
    linked_worktrees: &[std::path::PathBuf],
    options: &Options,
) -> String {
    let abandon = options.abandon_open_runs;
    let mut out = String::new();
    let mode = if options.apply {
        "--apply: what each repository gets, then what was done"
    } else {
        "report only, nothing written"
    };
    let _ = writeln!(out, "cargo xtask migrate {}: {mode}", folder.display());
    let (mut ready, mut blocked, mut migrated) = (0, 0, 0);
    for plan in plans {
        out.push('\n');
        repo(&mut out, plan, abandon);
        if plan.migrated {
            migrated += 1;
        } else if plan.blocked(abandon) {
            blocked += 1;
        } else {
            ready += 1;
        }
    }
    if !linked_worktrees.is_empty() {
        out.push_str("\nskipped, linked worktrees (migrated with their main work tree):\n");
        for path in linked_worktrees {
            let _ = writeln!(out, "  {}", path.display());
        }
    }
    let _ = writeln!(
        out,
        "\n{} flow-using repositories: {ready} ready, {blocked} blocked, {migrated} already migrated",
        plans.len()
    );
    if !options.apply && (ready > 0 || blocked > 0) {
        out.push_str(
            "run again with --apply to migrate the ready ones; a repository blocked only by open \
             plan runs migrates with --apply --abandon-open-runs\n",
        );
    }
    out
}

fn repo(out: &mut String, plan: &RepoPlan, abandon: bool) {
    let state = if plan.migrated {
        "already migrated, left alone"
    } else if plan.blocked(abandon) {
        "blocked"
    } else {
        "ready"
    };
    let _ = writeln!(out, "== {}: {state}", plan.root.display());
    if plan.migrated {
        for dir in &plan.stranded {
            let _ = writeln!(
                out,
                "  stranded: {dir} is the old flow-less review store directory; no tomlctl \
                 reads its stores, and this migration, finding the layout stamp, leaves them \
                 alone"
            );
        }
        return;
    }
    let _ = writeln!(
        out,
        "  flows: {} v2{}, {} v1",
        plan.v2_flows.len(),
        listed(&plan.v2_flows),
        plan.v1_flows.len()
    );

    if !plan.blockers.is_empty() {
        out.push_str("  blocked by:\n");
        for blocker in &plan.blockers {
            let _ = writeln!(out, "    {}", blocker_line(blocker, abandon));
        }
    }
    section(out, "discard", plan.discard.iter().map(discard_line));
    section(
        out,
        "keep (docs/plans/ files no v1 flow names)",
        plan.kept_plan_docs.iter().cloned(),
    );
    section(
        out,
        "rename",
        plan.renames.iter().map(|r| {
            let merge = if r.merge { " (merged into it)" } else { "" };
            format!("{} -> {}{merge}", r.from, r.to)
        }),
    );
    section(
        out,
        "rewrite",
        plan.rewrites
            .iter()
            .map(|r| format!("{}: {}", r.path, r.changes.join("; "))),
    );
    section(out, "drops authored values", plan.losses.iter().cloned());
}

fn listed(names: &[String]) -> String {
    if names.is_empty() {
        String::new()
    } else {
        format!(" ({})", names.join(", "))
    }
}

fn section(out: &mut String, title: &str, lines: impl Iterator<Item = String>) {
    let lines: Vec<String> = lines.collect();
    if lines.is_empty() {
        return;
    }
    let _ = writeln!(out, "  {title}:");
    for line in lines {
        let _ = writeln!(out, "    {line}");
    }
}

fn discard_line(discard: &Discard) -> String {
    match discard {
        Discard::Path { path, why } => format!("{path} ({why})"),
        Discard::RegistryEntry { slug } => {
            format!("{REGISTRY_STORE} entry `{slug}` (names no v2 flow)")
        }
        Discard::Setting { key } => format!("{SETTINGS_FILE} `{key}` (v1 plan directory)"),
        Discard::InputRecord { id, ledger } => {
            format!("{INPUTS_STORE} record {id} (targets the v1 `{ledger}` ledger)")
        }
    }
}

fn blocker_line(blocker: &Blocker, abandon: bool) -> String {
    match blocker {
        Blocker::OpenRun {
            slug,
            step,
            started,
        } => {
            let fix = if abandon {
                "abandoned first under --abandon-open-runs"
            } else {
                "--apply --abandon-open-runs abandons it"
            };
            format!("open plan run: flow {slug}, step {step}, started {started} ({fix})")
        }
        Blocker::UnfinishedReviewRun { store, run } => {
            format!("unfinished review run {run} in {store}")
        }
        Blocker::Dirty { paths } => format!(
            "uncommitted changes to paths it would touch: {}",
            paths.join(", ")
        ),
        Blocker::Integrity { path, error } => format!("integrity failure: {path}: {error}"),
        Blocker::Unreadable { path, error } => format!("unreadable store: {path}: {error}"),
        Blocker::RenameClash { from, to } => {
            format!("rename target exists: {from} -> {to}")
        }
        Blocker::UnmatchedCheckpoints { store, ids } => format!(
            "{store}: checkpoints with no milestone row to merge into: {}",
            ids.join(", ")
        ),
        Blocker::Stamp { found } => {
            format!("layout stamp this tomlctl does not read: {found}")
        }
        Blocker::Git { error } => format!("cannot read git status: {error}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn options(abandon: bool) -> Options {
        Options {
            folder: PathBuf::from("dir"),
            apply: abandon,
            abandon_open_runs: abandon,
        }
    }

    #[test]
    fn the_report_names_each_repo_state_and_counts_them() {
        let blocked = RepoPlan {
            root: PathBuf::from("b"),
            v2_flows: vec!["f".into()],
            blockers: vec![Blocker::OpenRun {
                slug: "f".into(),
                step: "implement:A".into(),
                started: "2026-01-01T00:00:00Z".into(),
            }],
            ..RepoPlan::default()
        };
        let migrated = RepoPlan {
            root: PathBuf::from("m"),
            migrated: true,
            ..RepoPlan::default()
        };
        let plans = [blocked, migrated];
        let text = render(Path::new("dir"), &plans, &[], &options(false));
        assert!(text.contains("== b: blocked"), "{text}");
        assert!(text.contains("== m: already migrated"), "{text}");
        assert!(
            text.contains("0 ready, 1 blocked, 1 already migrated"),
            "{text}"
        );
        let text = render(Path::new("dir"), &plans, &[], &options(true));
        assert!(text.contains("== b: ready"), "{text}");
    }
}
