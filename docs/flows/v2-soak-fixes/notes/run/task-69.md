Status: done — a waived base failure no longer passes a run that left commands unrun, a narrowed timeout no longer counts as covered, and replacing a milestone's gates drops the removed gates' probes

```toml run-note
files_touched = [
  "tomlctl/src/plan/gate/list.rs",
  "tomlctl/src/plan/milestone.rs",
  "tomlctl/tests/plan_milestone.rs",
  "claude/skills/implement-v2-engine/references/gate-fix.md",
  "claude/skills/tomlctl/references/plan-run.md",
]

[[deviations]]
what = "Rewrote the tail of the existing test gate_probe_must_name_a_gate, which asserted the old behaviour (a gate-list update leaving a stale probe that plan check reports); it now plants the stale probe by a direct store edit so plan/gate-probe-unknown keeps its only test coverage"
why = "the fix makes the CLI path that test used drop the probe, so the old assertion would fail"
means = "add a plan_milestone test that replacing the gate list drops the removed gate's probe"

[[deviations]]
what = "gate-fix.md Re-scope step 3's example command no longer passes --gate-rerun"
why = "the update now keeps the kept gates' reruns, locks and probes by itself, so restating one is only for changing it; the old example implied it was required"
means = "in step 3 say the update drops reruns, locks and probes of removed gates by itself"

[[tangential]]
kind = "bug"
area = "tomlctl/src/plan/next.rs"
summary = "plan next computes only_routed from only_routed_base alone; for a full run with a waived base failure and a tier left not_run, gate_passed is now false but next.rs skips gate-fix (only_routed is true) and does not name gate, so it can fall through to commit"
why = "the milestone could be offered for commit though its gate does not stand passed; next.rs probably wants to name gate (rerun the full list) when the latest full run left non-proof commands not_run"

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 69"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/closing_run_tests::/) | test(/plan_milestone::(replacing_the_gate_list|gate_probe_must_name)/)'"
result = "pass"
```

## What changed

- `tomlctl/src/plan/gate/list.rs`: new helper `none_unrun` (no command `not_run` but a proof, the rule `round_outcome` in `plan/gate/record.rs` applies). `gate_passed`'s full branch and `closing_run`'s `outcome` now AND it with `only_routed_base`. `closing_run`'s coverage counts a command F recorded as `timeout` as covered only by an R command whose text equals it; `fail` commands keep the `narrows` mapping. Doc comments on `gate_passed` and `Closing` updated. New unit tests: `gate_passed_needs_every_command_run_beside_waived_base_failures` (waived base failure plus `pass` suite passes; plus `not_run` suite does not) and `closing_run_timeout_is_covered_only_by_a_whole_rerun` (a milestone rerun template; a `fail` F narrowed to the filled text closes, a `timeout` F narrowed the same way does not and `gate_passed` is false, a `timeout` F rerun whole closes).
- `tomlctl/src/plan/milestone.rs`: update apply, when `--gate` replaces the list and no `--gate-probe` is given, filters `gate_probes` to the kept gates and records a `gate_probes` change, as the rerun and lock branches already do.
- `tomlctl/tests/plan_milestone.rs`: new `replacing_the_gate_list_drops_the_probe_of_a_removed_gate`; `gate_probe_must_name_a_gate`'s stale-probe tail now plants the stale probe by editing the store directly (see deviations).
- `gate-fix.md`: Re-scope step 2 carries `--gate-probe` with a moved gate; step 3 says the update drops removed gates' reruns, locks and probes itself; the passing-narrow-run paragraph says a timed-out command is covered only by a whole rerun.
- `plan-run.md`: the gate-stands paragraph and closing-run (b) name the `not_run` condition; (c) says a timed-out command is covered only when rerun whole.
