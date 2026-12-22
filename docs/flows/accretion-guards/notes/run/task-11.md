Status: done — plan next names `duplicates` once before the first gate run of a milestone of more than one task

```toml run-note
files_touched = [
  "tomlctl/src/plan/next.rs",
  "tomlctl/tests/plan_next.rs",
  "claude/skills/tomlctl/references/plan-next.md",
  "tomlctl/src/cli/types/mod.rs",
  "tomlctl/tests/capabilities.rs",
  "tomlctl/README.md",
  "claude/skills/tomlctl/references/capabilities.md",
]

[[deviations]]
what = "A one-task milestone that gained a `reproduce <id> round` fix row counts as two rows, so it now gets the duplicates step; the last assertion of a_done_reproduce_fix_round_gives_reproduce_until_a_check_runs_after_it changed from gate to duplicates"
why = "The detail leaves out only rows whose reason opens 'gate ' or 'duplicates '. Leaving reproduce rows out too would keep that milestone unchanged, but goes against the detail's explicit list"
means = ""

[[tangential]]
kind = "debt"
area = "claude/skills/implement-engine/references/run-milestone.md"
summary = "Lists of the open runs that belong to /implement name implement:, reproduce: and visual: but not duplicates:"
why = "With a duplicates:<id> run open, run-milestone.md's done-stage, open-run and stale in-progress paragraphs, and plan-engine's never-abandon rule (claude/skills/plan-engine/SKILL.md and its references/open-and-challenge.md), do not cover it"
proposal = "Add duplicates:<id> to each of those lists once the engine's duplicate check lands"

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 11"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^plan_next::/) + test(/^capabilities::/) + test(plan::next::)'"
result = "pass"
```

## What changed

- `tomlctl/src/plan/next.rs`: where the gate rule holds, `step` answers `duplicates` instead of `gate` when the milestone has no recorded gate run of any scope, more than one row besides those minted under `gate ` or `duplicates ` reasons, and no finished or skipped `duplicates:<id>` run. Sitting inside the gate rule, it comes after the drain, reproduce, settle and visual-fix rules, and never holds for a milestone whose gate list is empty, which goes to the commit as before.
- A run that finished with any outcome but `abandoned`, `errors` included, ends the step for good. An abandoned run leaves it owed.
- An open `duplicates:<id>` run needed no code: `settle` already lists every open run that is not an elaboration, cold read or checkpoint. A test pins it.
- `tomlctl/tests/plan_next.rs`: four `duplicates_step` tests, over the run's states, the open run under `settle`, the one-task and already-gated cases, and rows the check minted; plus the changed assertion above.
- `claude/skills/tomlctl/references/plan-next.md`: the step's row, before `gate`, and its place in the empty-gate-list sentence.
- `plan_next_duplicates` is in `FEATURES`, its pin, the README sample and table, and `references/capabilities.md`.

The second check ran 106 tests, all passing.
