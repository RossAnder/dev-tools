Status: done — lane-check owns paths through Claims, reads the tree with the narrow flow skip, lists flow-doc edits under `elaborating` during a plan session, and gains `--preflight`

```toml run-note
files_touched = [
  "tomlctl/src/plan/lane.rs",
  "tomlctl/src/cli/types/plan.rs",
  "tomlctl/tests/plan_emit.rs",
  "claude/skills/tomlctl/references/plan-engine.md",
]

[[deviations]]
what = "A flow-doc path goes to `elaborating` only when no row of the store owns it; a flow-doc path some row's files own stays in `out_of_lane` with its rows, even during a plan session"
why = "The detail does not say what happens to an owned flow doc; this matches the existing `other_flows` rule (a path a row names stays out of lane) and keeps a worker's stray edit to a file another row owns visible. Alternative: excuse every docs_dir path during a session, which would hide such an edit. Easy to unwind: drop the `holders.is_empty()` guard in tree_lane."
means = ""

[[deviations]]
what = "The review store's plan-family runs are read as raw TOML (`[[runs]]` with `family`, `started`, `finished`) inside lane.rs, not through the review store module"
why = "review::store is a private module and review/mod.rs is outside this task's files. An unreadable or missing review store yields no sessions, so a flow-doc edit stays out of lane rather than excused."
means = ""

[[deviations]]
what = "The overlap test uses the implement run's `started` and `finished` (now while open); a skipped plan row is never a session, and a review-store run with an unparseable time is ignored"
why = "Design says the session must start before the implement run finished and not finish before it started; `digest_at` was not used as the start, since the design names the run's start."
means = ""

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/plan/lane.rs tomlctl/tests/plan_emit.rs"
result = "pass"

[[checks]]
command = "! grep -q 'uncommitted_files' tomlctl/src/plan/lane.rs"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_emit::lane_(folder|flow_doc|preflight)_/)'"
result = "not-run"

[[checks]]
command = "cargo run -q --manifest-path tomlctl/Cargo.toml -- plan emit lane-check --help | grep -q -- '--preflight'"
result = "not-run"
```

## What changed

- `tomlctl/src/plan/lane.rs`: `lane_paths` now takes the dispatched ids and returns `claims::Claims` (row files plus unapplied grants, each under its row id). The old `out_of_lane` became `tree_lane`, which reads the tree with `worktree::uncommitted` and the skip `[store_dir, run_notes_dir]` from `FlowPaths`, tests membership with `Claims::holds`, exempts `FlowPaths::exempt_stores` plus each finding-link store and sidecar as exact paths, and names an out-of-lane path's rows from a second `Claims` over every row of the store. A new `Session` type and `plan_sessions` collect `elaborate:<id>` and `review` rows of `plan.toml` (skipped rows left out) and plan-family runs of the flow's `review-v2.toml`. With a run, an unowned docs_dir path goes to the new `elaborating` key when a session overlaps the run; under `--preflight` the lane is every started, uncommitted row (no dispatched ids), `elaborating` applies while a session is open, and the output is `{ok, out_of_lane, other_flows, elaborating, clean}`. The drift import is gone. Unit tests now cover the preflight lane and session overlap.
- `tomlctl/src/cli/types/plan.rs`: `--preflight` bool on `PlanEmitLaneCheckArgs`; the `--milestone` help mentions its preflight meaning.
- `tomlctl/tests/plan_emit.rs`: `lane_fixture_rows` helper; the exact-output test now expects `elaborating: []`; new `lane_folder_*`, `lane_flow_doc_*` and `lane_preflight_*` cases as the detail lists (the three overlapping session kinds share one looped test).
- `claude/skills/tomlctl/references/plan-engine.md`: lane-check section documents the folder rule, the flow-docs rule, the `elaborating` key and `--preflight`.

The first clippy runs failed on errors in `tomlctl/src/tasks/dispatch.rs`, `tomlctl/src/tasks/update.rs` and `tomlctl/src/review/resolve.rs`, which belong to sibling tasks. A later run was clean. The two gate-run accept checks build, so they were not run here. The new integration tests have not been run.
