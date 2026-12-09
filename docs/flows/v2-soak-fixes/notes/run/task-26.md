Status: done — a base failure with no ids leaves the command unchecked, and a command whose target paths are all new reads base skip

```toml run-note
files_touched = ["tomlctl/src/plan/gate/record.rs"]

[[deviations]]
what = "The target paths resolve against the command's own run directory (its cd, else its --cwd), computed in record.rs from runner::recognise's scope and runner::join_rel, not against runner::path_scope's dir"
why = "path_scope's dir is the cargo workspace root of the member, so joining a manifest path such as ../old/Cargo.toml under it would misplace it; PathScope exposes no base field and gate/runner/mod.rs is a sibling's file"
means = "target paths resolved through runner::path_scope"

[[deviations]]
what = "The base summary kept for an unchecked no-ids base failure is returned as base_summary on that command's row of the --base call's output, not stored on the gate row"
why = "GateCommand has no base summary field and plan/schema.rs is outside this task's files; the output row is where the orchestrator reads the base verdict"
means = "detail: the base summary is kept"

[[deviations]]
what = "The target rule fires only when git resolves HEAD; with no commit, or no git, it never marks skip"
why = "at_head reads false when git cannot answer, so without the guard every existing target would read new in a repo with no commit"
means = ""

[[deviations]]
what = "The target rule and the log rule are combined with or: a command whose targets are not all new still gets today's log-path rule"
why = "the design's base-attribution section states the rule as an or, and it keeps today's behaviour for a new test file inside an old project; the action's wording reads narrower, and the two differ only in that corner"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 26"
result = "pass"
```

## What changed

`tomlctl/src/plan/gate/record.rs`:

- `apply_base`: a base `fail` with no ids, where the milestone run failed with ids, leaves `base_checked` false with no `base_failed_ids`, and returns the base row's summary. `record_base` prints that summary as `base_summary` on the command's output row. `base_whole_failed` is now set only when the milestone run also failed with no ids, and the base ids are no longer copied from the milestone run's ids.
- `RunDir::mark`: on a failing command, the new `target_paths` lists the recognised command's `cd` directory, its manifest path and its scope paths, resolved against its run directory. When there is at least one and every one exists in the working tree but not at `HEAD` (`new_at`), the command gets `base = "skip"` whether or not it has a log. Otherwise today's log-path rule applies as before. `at_head` now goes through a shared `at_head_spec`, which `has_head` also uses.
- Unit tests: `base_no_ids_where_the_run_had_ids_leaves_the_command_unchecked`, `base_no_ids_where_the_run_had_none_is_a_whole_failure`, and `base_new_target_paths_decide_the_base_skip`. The last builds a git fixture and covers four cases: a new manifest (skip), one new `cd` with an old manifest (no skip), no target path (no skip) and a manifest missing from the tree (no skip).

The existing integration tests in `tests/plan_run_records.rs` that cover base and skip use whole-failing milestone runs or `x/Cargo.toml` targets that are absent from the tree, so the new rules leave them as they were. They were not run here; the gate runs them.
