//! `cargo xtask migrate <folder> [--apply] [--abandon-open-runs]` brings every
//! flow-using repository under `folder` to the layout the installed tomlctl
//! reads. Without `--apply` it writes nothing and prints, per repository, what
//! it would discard, rename and rewrite and what blocks it.
//!
//! This module and its children are the one place the harness's old names
//! live: tomlctl knows only the current layout, through `tomlctl::layout`, and
//! the map from each old name to its current one is the constants below.

pub(crate) mod apply;
mod classify;
mod discard;
pub(crate) mod discover;
mod report;
mod rewrite;

use std::path::PathBuf;

use tomlctl::layout;

/// The per-flow review store's old basename, renamed to
/// [`layout::REVIEW_STORE_FILE`].
pub(crate) const OLD_REVIEW_STORE_FILE: &str = "review-v2.toml";
/// The flow-less review stores' old directory under `.claude/`, renamed to
/// [`layout::REVIEW_SCOPE_DIR`].
pub(crate) const OLD_REVIEW_SCOPE_DIR: &str = "review-v2";
/// Each old repo-root run directory with its current name.
pub(crate) const RUN_DIR_RENAMES: [(&str, &str); 2] = [
    (".review-v2-runs", layout::REVIEW_RUNS_DIR),
    (".implement-v2-runs", layout::IMPLEMENT_RUNS_DIR),
];
/// Each old `[[runs]].command` value of a review store with its current one.
pub(crate) const COMMAND_RENAMES: [(&str, &str); 3] = [
    ("review-v2", layout::REVIEW_COMMANDS[0]),
    ("optimise-v2", layout::REVIEW_COMMANDS[1]),
    ("review-plan-v2", layout::REVIEW_COMMANDS[2]),
];
/// The repo-level v1 ledger directories and files under `.claude/`.
pub(crate) const V1_LEDGER_DIRS: [&str; 3] =
    ["reviews", "optimise-findings", "plan-review-findings"];
pub(crate) const V1_LEDGER_FILES: [&str; 2] = ["review-ledger.toml", "optimise-findings.toml"];
/// The `ledger` values of `inputs.toml` records that target a v1 ledger.
pub(crate) const V1_INPUT_LEDGERS: [&str; 3] = ["review", "optimise", "plan-review"];
/// Per-flow files the v1 executor wrote, discarded from every v2 flow.
pub(crate) const V1_FLOW_FILES: [&str; 3] = [
    "execution-record.toml",
    "execution-record.toml.sha256",
    "PROGRESS-LOG.md",
];
/// Root keys of a tasks store the current schema no longer holds.
pub(crate) const STRIPPED_TASKS_KEYS: [&str; 5] = [
    "plan_path",
    "last_import_refs",
    "minted_refs",
    "import_overrides",
    "policy",
];
/// Task row fields the current schema no longer holds.
pub(crate) const STRIPPED_ROW_FIELDS: [&str; 5] = [
    "phase",
    "phase_depth",
    "heading_depth",
    "deps_note",
    "acceptance",
];
/// The tasks store's old milestone array and row key, merged into
/// `[[milestones]]` and renamed to `milestone`.
pub(crate) const OLD_CHECKPOINTS: &str = "checkpoints";
pub(crate) const OLD_ROW_CHECKPOINT: &str = "checkpoint";
/// The version a rewritten tasks store is written at, the one tomlctl reads.
pub(crate) const TASKS_VERSION: i64 = 8;
/// The version a rewritten review store is written at, the one tomlctl reads.
pub(crate) const REVIEW_VERSION: i64 = 3;
/// Review finding fields of the v1 export, settled and dropped.
pub(crate) const EXPORT_FIELDS: [&str; 3] = ["exported", "exported_as", "export_ledger"];
/// The marker opening tomlctl's local-mode block in `info/exclude`.
pub(crate) const EXCLUDE_BLOCK_START: &str = "# >>> tomlctl flow stores (local)";
pub(crate) const EXCLUDE_BLOCK_END: &str = "# <<< tomlctl flow stores (local)";
/// The lines between the markers of the local-mode block in `text`.
pub(crate) fn block_patterns(text: &str) -> impl Iterator<Item = &str> {
    text.lines()
        .map(str::trim_end)
        .skip_while(|line| *line != EXCLUDE_BLOCK_START)
        .skip(1)
        .take_while(|line| *line != EXCLUDE_BLOCK_END)
}
/// The project's settings file, relative to the repository root.
pub(crate) const SETTINGS: &str = ".claude/settings.json";
/// The [`SETTINGS`] key paths naming v1 plan directories, each matched as
/// one literal dotted key or nested.
pub(crate) const PLANS_DIRECTORY_KEYS: [&str; 2] = ["plansDirectory", "tomlctl.plansDirectories"];

pub(crate) const USAGE: &str = "usage: cargo xtask migrate <folder> [--apply] [--abandon-open-runs]\n\
    reports, per flow-using git repository under <folder>, what the migration would discard, \
    rename and rewrite and what blocks it; --apply migrates each unblocked repository, and \
    --abandon-open-runs lets it abandon an open plan run first";

#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Options {
    pub folder: PathBuf,
    pub apply: bool,
    pub abandon_open_runs: bool,
}

pub(crate) fn parse_args(args: &[String]) -> Result<Options, String> {
    let mut folder = None;
    let mut apply = false;
    let mut abandon_open_runs = false;
    for arg in args {
        match arg.as_str() {
            "--apply" => apply = true,
            "--abandon-open-runs" => abandon_open_runs = true,
            flag if flag.starts_with("--") => return Err(format!("unknown flag `{flag}`")),
            path if folder.is_none() => folder = Some(PathBuf::from(path)),
            extra => return Err(format!("unexpected argument `{extra}`")),
        }
    }
    let folder = folder.ok_or_else(|| "no folder named".to_string())?;
    if abandon_open_runs && !apply {
        return Err("--abandon-open-runs needs --apply".to_string());
    }
    Ok(Options {
        folder,
        apply,
        abandon_open_runs,
    })
}

pub(crate) fn run(args: &[String]) -> Result<(), String> {
    let options = parse_args(args).map_err(|e| format!("{e}\n{USAGE}"))?;
    let folder = std::path::absolute(&options.folder)
        .map_err(|e| format!("cannot resolve {}: {e}", options.folder.display()))?;
    if !folder.is_dir() {
        return Err(format!("{} is not a directory", folder.display()));
    }
    let found =
        discover::repos(&folder).map_err(|e| format!("cannot walk {}: {e}", folder.display()))?;
    let plans: Vec<classify::RepoPlan> = found
        .repos
        .iter()
        .map(|root| classify::classify(root))
        .collect();
    print!(
        "{}",
        report::render(&folder, &plans, &found.linked_worktrees, &options)
    );
    if !options.apply {
        return Ok(());
    }
    let stamp = apply::utc_stamp();
    let mut out = String::from("\napplied:\n");
    let mut failed = 0;
    for plan in &plans {
        let outcome = apply::apply(plan, options.abandon_open_runs, &stamp);
        if matches!(outcome, apply::Outcome::Failed { .. }) {
            failed += 1;
        }
        apply::summary(&mut out, plan, &outcome);
    }
    print!("{out}");
    if failed > 0 {
        return Err(format!(
            "{failed} repositories failed part way and carry no layout stamp; each names its backup"
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn args(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn the_arguments_parse_and_refuse_what_they_should() {
        let parsed = parse_args(&args(&["dir", "--apply", "--abandon-open-runs"])).unwrap();
        assert_eq!(parsed.folder, PathBuf::from("dir"));
        assert!(parsed.apply && parsed.abandon_open_runs);
        assert!(!parse_args(&args(&["dir"])).unwrap().apply);
        assert!(parse_args(&args(&[])).is_err());
        assert!(parse_args(&args(&["a", "b"])).is_err());
        assert!(parse_args(&args(&["dir", "--force"])).is_err());
        assert!(parse_args(&args(&["dir", "--abandon-open-runs"])).is_err());
    }

    #[test]
    fn every_old_name_maps_to_a_different_current_name() {
        assert_ne!(OLD_REVIEW_STORE_FILE, layout::REVIEW_STORE_FILE);
        assert_ne!(OLD_REVIEW_SCOPE_DIR, layout::REVIEW_SCOPE_DIR);
        for (old, new) in RUN_DIR_RENAMES.iter().chain(COMMAND_RENAMES.iter()) {
            assert_ne!(old, new);
        }
    }
}
