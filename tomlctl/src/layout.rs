//! The one place the harness's store, run-dir, command and lens-dir names live.
//! Every other module reads them from here, so a rename edits this file alone.

/// Basename of the per-flow review store under `.claude/flows/<slug>/`.
pub const REVIEW_STORE_FILE: &str = "review-v2.toml";
/// Directory under `.claude/` holding the flow-less `<scope>.toml` review stores.
pub const REVIEW_SCOPE_DIR: &str = "review-v2";
/// Repo-root directory holding each review store's run artifacts.
pub const REVIEW_RUNS_DIR: &str = ".review-v2-runs";
/// Repo-root directory holding implement run artifacts.
pub const IMPLEMENT_RUNS_DIR: &str = ".implement-v2-runs";
/// The `[[runs]].command` values a review store records.
pub const REVIEW_COMMANDS: [&str; 3] = ["review-v2", "optimise-v2", "review-plan-v2"];
/// Directory name of the lens catalogue skill.
pub const LENS_SKILL_DIR: &str = "review-v2-lenses";
