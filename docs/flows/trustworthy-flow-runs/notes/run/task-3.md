Status: done — a proof its passing gate could not judge is recorded not_run with unjudged = true, owed by the standing and rerun whole through the held directory

```toml run-note
files_touched = [
  "tomlctl/src/plan/schema.rs",
  "tomlctl/src/plan/gate/record.rs",
  "tomlctl/src/plan/gate/verdict.rs",
  "tomlctl/src/plan/gate/list.rs",
  "tomlctl/src/plan/emit.rs",
  "claude/skills/tomlctl/references/plan-run.md",
  "claude/skills/tomlctl/references/plan-store.md",
  "claude/skills/tomlctl/references/plan-engine.md",
]

[[deviations]]
what = "A passing or flaky gate that left no ids at all (no .log.passed, so ids() is None with no inner runner), or a proof whose pattern cannot be parsed, also marks the proof unjudged, with its own summary ('left no report of its tests' / 'its pattern could not be read') rather than 'did not run'"
why = "the outcome says a gate never stands while a check it owed was neither run nor proved; these two cases are a finished passing gate that could not judge the proof just like the enumerated ones, and the old summary 'did not run' was false for them"
means = "detail: the cases are the (None, Some(_)) arm with finished and inner set, and judge's unproved returns"

[[deviations]]
what = "The row a held run merges over an unjudged proof keeps the proof's source (accept:<task>:<n>), and the merge prefers an unjudged row with the same command text over any other row"
why = "keeping the source lets a later --rerun of the covering gate find and replace that row by (command, source) instead of pushing a duplicate proof row, and prints the row as the accept check it settles"
means = ""

[[deviations]]
what = "Standing::Owes carries unjudged as Vec<OwedProof { command, source }>, not Vec<String>; plan run gate prints each under `owes` as {command, source, unjudged: true} after the held entries"
why = "the source names which accept entry is owed, which the held directory and the engine need; one `owes` array keeps a single place for the engine to read"
means = "design/verdict.md Standing enum (unjudged: Vec<String>)"

[[deviations]]
what = "An accept of the round never settles an unjudged proof: run_standing gives Accepted only when the run also holds no unjudged row"
why = "check_accept refuses naming a not_run row that is not held, and D8 says the proof is settled by a passing rerun; making accept settle it would be an unrequested widening"
means = ""

[[deviations]]
what = "The held directory's proof entries are added in the full (non --narrow) gate-list path, which is where `--held` after a full run is written; the detail's emit.rs:343-360 pointer is the --narrow branch"
why = "unjudged rows exist only in full runs (proofs are evaluated only for full scope), and the owing run's held run after a full run uses the full-path `--held`"
means = ""

[[deviations]]
what = "The accept-check tests are unit tests in record.rs that drive evaluate_proofs, list::owed_proof_entries and a new `place` merge helper directly, not end-to-end CLI tests"
why = "tomlctl/tests/* is outside this task's files; the merge logic was split into `place` so the --rerun replacement is testable without the CLI"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 3"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_run_records::proof_/) | test(/^gate_replay::/) | test(/an_unjudged_mark_round_trips|each_proof_shape_round_trips|the_round_outcome_follows_its_commands|closing_run_tests::/)'"
result = "pass"
```

## What changed

- `tomlctl/src/plan/schema.rs`: `GateCommand.unjudged: bool`, read with `bool_or_false` and written only when true. `holds_held_shapes` now also counts an unjudged row, so the mark rides stamp 10 alongside `held`. Test `an_unjudged_mark_round_trips_and_stamps_the_held_tier`; `unjudged` joins the omitted-key loop of the proof-shape test.
- `tomlctl/src/plan/gate/record.rs`:
  - `evaluate_proofs` marks a `not_run` proof `unjudged` when its covering gate's row is pass or flaky. That covers the no-fresh-inner-report arm, judge's unproved returns, and the two extra cases listed in the deviations. A gate that timed out, was not run or failed leaves the proof unmarked.
  - New `place` helper picks the row a staged command replaces, preferring an unjudged row with the same command and keeping its `source`.
  - `printed_command` prints `unjudged: true`. `owes` gains one `{command, source, unjudged: true}` per unjudged proof.
  - Tests: `an_unjudged_proof_under_a_passing_gate_is_owed`, `an_owed_proof_reruns_through_the_held_directory` and `a_proof_under_an_unfinished_gate_stays_not_run`.
- `tomlctl/src/plan/gate/verdict.rs`:
  - New `OwedProof`, plus `unjudged(run)`. `Owed.proofs` holds the unjudged proofs of the latest run up to the round.
  - `Standing::Owes { held, unjudged }`. `run_standing` owes the run's unjudged proofs, including after an accept. `round_outcome` is unchanged in code, since an unjudged row is a proof row and exempt; its doc and test gain the unjudged case.
- `tomlctl/src/plan/gate/list.rs`: `owed_proof_entries` builds one entry per unjudged proof of the milestone's latest run. Each entry holds `command` (the check as it stands, run whole), `source`, `unjudged: true`, the accept's `expected_s` and the runner facts from `annotate`.
- `tomlctl/src/plan/emit.rs`: the full gate-list path appends those entries to `held`, deduplicated by command. `--held` writes them to the held directory, and they are printed under `held`.
- Docs:
  - `plan-run.md`: the Proofs paragraph lists the remaining `not_run` reasons and the unjudged ones, says the proof is owed, sends it to step `gate`, and says it reruns through the held directory merged with `--rerun`, never through a narrow run. The printed `unjudged` and `owes` keys, the standing paragraph and stamp 10 are updated too.
  - `plan-store.md`: the `unjudged` key row, and the stamp-10 sentence.
  - `plan-engine.md`: the `gate` and `gate-fix` rows of `plan next`, the stands-passed sentence, and the gate-list `held` row. Edits were in place, and the file stays at 598 lines.

`plan next` needed no edit: `Standing::Owes { .. }` already routes to `gate` through `owes_a_run`.
