Status: done — plan run gate records a tier-stopped full run and a run with a held command, and neither passes the gate early

```toml run-note
files_touched = [
  "tomlctl/src/plan/gate/record.rs",
  "tomlctl/src/plan/gate/blocks.rs",
  "tomlctl/src/tasks/schema.rs",
  "tomlctl/tests/gate_replay.rs",
  "tomlctl/tests/plan_run_records.rs",
  "claude/skills/tomlctl/references/plan-run.md",
]

[[deviations]]
what = "Did not make the task check call before the first edit; wrote the failing tests first, then confirmed them red with one narrow nextest run before touching record.rs"
why = "The reproducer's accept check selects the plan_run_records and gate_replay modules, which pass on the untouched tree: the failure is shown only by tests the task itself had to write, as its detail asks"
means = "reproducer confirmation before the first edit"

[[deviations]]
what = "blocks.rs gains only a header comment; the `not_run:` line is still parsed as no rows"
why = "Its commands are joined with `; `, which a command can itself hold, so splitting it would guess. The record reads result.json from the run directory instead, as the detail requires"
means = "edit blocks.rs to read the not_run line"

[[deviations]]
what = "A run with a command still unrun, held or left after an earlier tier, records outcome `fail` (or `timeout` when a timeout left it), never a new outcome value"
why = "GateOutcome lives in plan/schema.rs, outside this task, and gate_passed (list.rs) and plan next (next.rs) read only `outcome == pass`; `fail` is the one existing value that keeps both from reading the run as passed"
means = ""

[[tangential]]
kind = "bug"
area = "tomlctl/src/plan/next.rs"
summary = "A full run recorded while a --hold command is still pending now has outcome fail with no failing command; plan next would route that to gate-fix rather than to the held run if a session stopped between the two records"
why = "Re-entry after an interruption between the first record and the held --rerun would open a fix round with nothing to fix"

[[tangential]]
kind = "question"
area = "claude/skills/implement-v2-engine/references/gate.md"
summary = "gate.md says to run the held directory when the first run passes; the record of that first run now prints outcome fail and gate_passed false with the held command not_run, so the engine must judge 'passes' from the runner's result or from every non-held command passing, and the text could say so"
why = "An orchestrator reading the record's outcome alone would send a clean first run to gate-fix.md"

[[tangential]]
kind = "bug"
area = "tomlctl/src/plan/gate/record.rs"
summary = "A held command (--hold) left as a handover can never be settled: the round stays fail with a not_run row, and --accept needs at least one failing command to name. Plan-marked external gates are not owed at all, so they never block the gate the same way"
why = "The two kinds of held command are treated differently, and a held install the user defers leaves the milestone unable to commit"

[[tangential]]
kind = "bug"
area = "claude/skills/implement-v2-engine/references/gate.md"
summary = "When the full list's commands are empty after --hold, gate.md records the held directory with --rerun, which is refused because the round has no run yet"
why = "That edge would stop the gate step"

[[checks]]
command = "tomlctl plan task-check --slug v2-verify-early --task 34"
result = "pass"

[[checks]]
command = "cargo clippy --workspace --locked"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check tomlctl/src/plan/gate/record.rs tomlctl/src/plan/gate/blocks.rs tomlctl/tests/gate_replay.rs tomlctl/tests/plan_run_records.rs"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^plan_run_records::pre_gate_/) | test(/^gate_replay::(tier_stop|held)_/)' (before the fix, to see the new tests fail)"
result = "fail"
```

## What changed

**tomlctl/src/plan/gate/record.rs.** When a record without `--rerun`, full or narrow, reads a list runner's run directory, each owed command the blocks give no row is settled from the directory before the completeness check. `RunDir::unrun` returns a `not_run` row for a command `list.toml` does not hold (held out of the directory, summary `not run: held out of this run`), and for one `result.json` records `not_run` with reason `tier` (stored with its list tier and the summary `not run: tier <t> failed first`). Any other missing command, one left for `lock`, `budget` or `stopped` included, or one `result.json` does not account for, stays owed and the record is refused as before. **I chose to keep refusing the lock, budget and stop cases** rather than record them. A blocks file with no `list.toml` beside it gets no `RunDir` and is checked exactly as today. `round_outcome` now counts a `not_run` row that is not a proof (empty `source`) as not passing. The run is `timeout` when every non-passing command is a timeout or a `not_run` row and at least one is a timeout, and `fail` otherwise. So a held or tier-stopped row keeps `gate_passed` false until a `--rerun` replaces it. `pre_gate` still counts only `fail` and `timeout`, so a cheap-tier stop is `pre_gate` and a held-only run is not. `narrow_list` reads only `fail` and `timeout`, so the next narrow list never names an unrun command, and the full list after the fix round runs it. The printed command now carries `summary` for a `not_run` row too. A unit test covers the new outcome cases.

**tomlctl/src/plan/gate/blocks.rs.** Header comment only: the `not_run:` line yields no row, and the record reads those commands from `result.json`.

**tomlctl/src/tasks/schema.rs.** The `Accept::owner_problem` doc comment now says a worker may own a check that builds, which is what the function accepts.

**tomlctl/tests/gate_replay.rs.** Two real-path tests: `plan emit gate-list --run-dir`, `gate run-list`, then `plan run gate --blocks`.
- `tier_stop_…`: milestone B's cheap tier fails, so the suites are `not_run`. The record is `fail` with `pre_gate` and `gate_passed` false. The suites are stored `not_run` with tier `suite` and no failed ids, and `--narrow 0` does not name them.
- `held_…`: milestone R with `--hold` on the smoke check. The first record is not a pass and holds the smoke check `not_run`. The `--held` directory recorded with `--rerun` passes the gate.

Added the helpers `record_in` and `gate_rounds`.

**tomlctl/tests/plan_run_records.rs.** `stopped_gate` writes a run directory by hand.
- One test checks a tier-stopped run is recorded `fail`, `pre_gate`, with the suite stored `not_run`.
- One checks that `lock`, `budget` and `stopped` still refuse.
- One checks that a directory with no `list.toml`, or with no `result.json`, still refuses.

Before the fix, the three positive tests failed with `the round has no row for …`.

**claude/skills/tomlctl/references/plan-run.md.** These sections now document the new behaviour: the round-outcome rule, the printed `summary`, a new "Commands not run" bullet under Run directories, the ndjson `not_run` note, and the full-round completeness sentence.
