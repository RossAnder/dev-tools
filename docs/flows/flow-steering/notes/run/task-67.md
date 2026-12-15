Status: done — a passing narrow run no longer stands as the gate until every external command has passed in its latest recorded run

```toml run-note
files_touched = [
  "tomlctl/src/plan/gate/list.rs",
  "tomlctl/tests/plan_run_records.rs",
  "tomlctl/tests/plan_next.rs",
  "claude/skills/implement-engine/references/gate-fix.md",
  "claude/skills/tomlctl/references/plan-run.md",
]

[[deviations]]
what = "The fact reads the gate list's held set, so it covers gate-owned accept checks marked external as well as the milestone's external_gates, and it asks for the latest recorded run of each to have passed, not any run."
why = "An external accept check is held out of the narrow list exactly as an external gate is, so reading external_gates alone would leave the same hole; and a command that failed after an earlier pass does not stand as passed. Reading only external_gates was simpler but incomplete."
means = "Add the fact to Closing beside the others, read from the milestone's external_gates and its recorded gate runs"

[[tangential]]
kind = "debt"
area = "claude/skills/implement-engine/references/gate.md"
summary = "The Held commands bullet says to write the held rows with the same flags and --held, which after a narrow run would carry --narrow and write none of the external commands that were never run."
why = "An orchestrator following that bullet alone would prepare a held run that omits the install or deploy; gate-fix.md now gives the right form, so only the general bullet is loose."
proposal = "Have the bullet send a narrow run's never-run external commands to gate-fix.md, section An external command not yet run."

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 67"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --lib -E 'test(/closing_run/)'"
result = "pass"
```

## What changed

- `tomlctl/src/plan/gate/list.rs`: `Closing` gains `external`, which `closes()` requires. `held_passed` works it out by walking the milestone's gate runs in round and seq order up to the narrow run, mapping a narrowed command back to its full text. `accepts()` does not read it and the full-run branch of `gate_passed` is untouched, so a full run and a round the user accepted behave as before. `plan run gate`, `plan next` and the snapshot get the rule through `gate_passed`. One unit test covers never run, passed when merged into the narrow run, and failed after an earlier pass.
- `tomlctl/tests/plan_run_records.rs`: `gate_passed` is false after the narrow pass and true once the external gate is recorded with `--narrow --rerun`.
- `tomlctl/tests/plan_next.rs`: the step is `gate`, then `commit` once the external gate's pass is recorded.
- `claude/skills/tomlctl/references/plan-run.md`: condition (g) of the closing-run rule.
- `claude/skills/implement-engine/references/gate-fix.md`: the condition, and what the orchestrator does: write the held rows with `--held` and no `--narrow`, run them, record them into the narrow run, and read `plan next` again. When another condition is unmet, the full list still comes first. The acceptance paragraph now names the external condition among those it leaves out.

`plan next` prints the same `gate` step for an unrun external command as for an owed full run; the reference tells the two apart by the other conditions.

This file had an earlier uncommitted edit by another task (`list.rs`, the finished-milestone test in `closing_run`), which is kept.

The unit-test build printed one unused-import warning under the test profile; the workspace clippy in the task check passed. Its source was cut from the output I kept, so I did not trace it.
