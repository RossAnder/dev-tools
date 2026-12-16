Status: done — held commands, by plan or by judgement, are owed by the gate standing and never by the run's outcome

```toml run-note
files_touched = [
  "tomlctl/src/plan/gate/verdict.rs",
  "tomlctl/src/plan/gate/record.rs",
  "tomlctl/src/plan/schema.rs",
  "tomlctl/src/plan/next.rs",
  "tomlctl/src/plan/checkpoint.rs",
  "tomlctl/tests/gate_replay.rs",
  "claude/skills/tomlctl/references/plan-run.md",
  "claude/skills/tomlctl/references/plan-store.md",
  "claude/skills/tomlctl/references/plan-engine.md",
]

[[deviations]]
what = "Standing has a sixth variant, Unclosed, for a narrow run that passed (or failed only on waived base failures) but does not close the round for a reason other than an owed held command"
why = "the design's five variants have no place for that case. plan next sent it to `gate` before, and it is neither Failed nor Owes. Folding it into Owes with an empty held list would make Owes mean two things"
means = "design/verdict.md Standing enum"

[[deviations]]
what = "Owed carries commands and held only, and Standing::Owes carries held only; the proofs/unjudged halves are left for task 3"
why = "task 3 (needs 2) adds the unjudged mark and says it extends Owed.proofs and Standing::Owes. Adding fields that nothing fills yet would be dead code under clippy"
means = "design/verdict.md Owed and Standing"

[[deviations]]
what = "plan run gate prints a new `owes` array ({command, held: plan|judgement}) when the standing is Owes"
why = "this gives HeldBy a reader and tells the engine which held run to write. It is documented in plan-run.md"
means = ""

[[deviations]]
what = "checkpoint counts a round failed when run_standing of its last run is Failed. A round an accept settled, or a full run that failed only on waived base failures with nothing unrun, is no longer counted"
why = "the detail says it counts Failed runs only, and reading that from the standing keeps the rule stated once in verdict.rs. The old count was outcome != pass"
means = ""

[[deviations]]
what = "check_accept takes an accept of a narrow run that names only held commands when covers holds, even if the run passed"
why = "otherwise a judgement hold left in F, still owed after a narrow close, could be settled only by a run, never by the accept the outcome allows"
means = ""

[[deviations]]
what = "evaluate_proofs gained one line, `held: String::new()`, in its GateCommand literal"
why = "the new struct field must be initialised for the code to compile. Its behaviour is unchanged, as the constraint requires"
means = ""

[[deviations]]
what = "the accept-check tests are unit tests in verdict.rs, next.rs and checkpoint.rs, not integration tests"
why = "tests/plan_next.rs and tests/plan_checkpoint.rs are outside this task's files. The unit tests reach step() and failed_gate_rounds directly, and the names match the accept filters"
means = ""

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/plan-engine.md"
summary = "plan-engine.md is at 598 of the 600-line ceiling that skill_references_under_line_ceiling enforces"
why = "task 16 and others also edit it; a few added lines will fail the dispatch tests"
proposal = "split plan next / plan checkpoint sections into a further references/*.md linked from plan-engine.md"

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 2"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/a_judgement_hold_left_in_a_failed_full_run_is_owed_by_the_narrow_close$|a_failed_or_unclosed_run_names_what_comes_next$|accept_names_a_held_row_or_a_held_command_with_no_row$|a_held_mark_round_trips_and_stamps_its_tier$|the_round_outcome_follows_its_commands$|held_a_full_run_with_a_held_command|closing_run_|accept_narrow_run|each_proof_shape_round_trips/) | test(/^plan_next::|^plan_checkpoint::/)'"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_run_records::|^tasks_snapshot::/)'"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --lib -E 'test(/^plan::/)'"
result = "pass"
```

## What changed

- `tomlctl/src/plan/schema.rs`: `GateCommand.held`, plus `HELD_JUDGEMENT = "judgement"`. The key is omitted while empty. `HELD_SCHEMA_VERSION = 10` sits above `PROOF_SCHEMA_VERSION` and is now `SCHEMA_VERSION`, with the `holds_held_shapes` arm first in `write_version`. The module doc names the new stamp. Added the test `a_held_mark_round_trips_and_stamps_its_tier`, and `held` joins the omitted-key loop of the proof-shape test. Fixed the stale `list::closing_run` doc pointer that task 1 noted.
- `tomlctl/src/plan/gate/verdict.rs`:
  - New types: `HeldBy { Plan, Judgement }`, `Held` and `Owed { commands, held }`. `owed()` replaces `owed_commands`.
  - `held_of` lists each plan-marked external from `gate_sets(...).held`. It then adds each command that a row of the latest full run up to the round, or of a later run, marks `held = "judgement"`.
  - One `unrun()` predicate, used by both `round_outcome` and `none_unrun`, exempts proofs and held rows.
  - `held_passed` became `unpassed`, which returns the held commands that no pass settled. Closing coverage skips held rows, and `Closing.external` now covers both kinds.
  - `Standing { Passed, Accepted, Owes { held }, Unclosed, Failed { round, routed_base_only }, NotGated }` gains `stands()` and `owes_a_run()`.
  - `run_standing` and `standing`: an accept of the run's round gives `Accepted` only when it names every unsettled held command, and `Owes` for the rest otherwise. `gate_passed` is now `standing(...).stands()`.
  - Tests: `a_held_row_does_not_fail_the_round`, `an_external_left_unrun_keeps_the_gate_from_standing`, `an_accept_settles_a_held_command`, `an_accept_not_naming_a_held_command_leaves_it_owed`, plus two more standing tests. The round-outcome test gains the held cases.
- `tomlctl/src/plan/gate/record.rs`:
  - `RunDir::unrun` stamps `held = "judgement"` only on a row that `list.toml` does not hold (the `--hold` case).
  - The full record owes `verdict::owed(...).commands`, and the printed `gate_passed` comes from the standing, plus `owes` when the standing is Owes.
  - `check_accept` takes the milestone's held commands: an `accept` may name a held `not_run` row, or a held command with no row, with no failed ids. The no-commands message now says "failing or held".
  - Added the test `accept_names_a_held_row_or_a_held_command_with_no_row`. The existing check_accept tests now pass `&[]`.
- `tomlctl/src/plan/next.rs`:
  - The gate rules now come from `verdict::standing`. `owes_a_run()` (Owes, Unclosed, routed-only Failed) gives `gate`, and `Failed { routed_base_only: false }` gives `gate-fix`. The `passed` flag is now `standing.stands()`. The no-full-run, added-row and next-round-row triggers are kept as they were.
  - Added the unit tests `plan_next_routes_an_owing_run_to_gate`, `a_merged_external_pass_lets_the_full_gate_stand` and `a_judgement_hold_stays_owed_after_a_narrow_close`.
- `tomlctl/src/plan/checkpoint.rs`: `failed_gate_rounds` counts the rounds whose last run's `run_standing` is `Failed`. `rough` now returns a Result. Added the test `a_held_run_is_not_a_failed_round`.
- `tomlctl/tests/gate_replay.rs`: the held replay now asserts `outcome == "pass"` and `gate_passed == false`, with `owes` naming SMOKE as judgement.
- Docs:
  - `plan-run.md` covers the outcome rule, the `owes` print, the held row's mark and the stamp 10. It also covers the standing paragraph, including that a plan-marked external now keeps a passing full run from standing (D2), coverage (c), (g) renamed to "Held commands run", and accept naming held commands.
  - `plan-store.md` covers the outcome, the `held` key row, stamp 10 and the gate_accept `commands` entry.
  - `plan-engine.md` covers the `gate` and `gate-fix` rows of `plan next`, the stands-passed paragraph and `rough.failed_gate_rounds`.

The task check passed: all 8 accept checks, the format and clippy checks, and the dispatch tests. Its first call failed `skill_references_under_line_ceiling` (plan-engine.md had reached 604 lines). I rewrapped the paragraph, and the file is now at 598.
