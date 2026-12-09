Status: done — /plan-v2 --add-milestone is a written procedure in elaborate.md, with --before insertion and the three record shapes the soak tripped on

```toml run-note
files_touched = ["claude/skills/plan-v2-engine/references/elaborate.md", "claude/skills/plan-v2-engine/SKILL.md", "claude/commands/plan-v2.md"]

[[deviations]]
what = "The follow-up milestone is always added with --defer, and --before is added on top when it must run earlier, rather than --before instead of --defer"
why = "tomlctl/src/tasks/milestones.rs own_state reads a non-deferred milestone with no rows as `empty`, and elaborate.md section 1 refuses any state but `deferred`; tomlctl/src/plan/milestone.rs add accepts --before and --defer together. Without --defer the new milestone could not be elaborated"
means = "action: --before <id> when it must run earlier, --defer otherwise"

[[deviations]]
what = "A milestone the schedule reads `started` or `unstamped` is excluded as a --before target, and the position is asked through AskUserQuestion after the goal is given in plain chat"
why = "plan milestone add refuses only a target whose rows are all done and committed; a milestone a running /implement-v2 already picked would gain an `after` entry it never waits on. The position is a pick among known alternatives, so v2-dialogue routes it to AskUserQuestion; the goal is open, so plain chat as the detail says"
means = ""

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 44"
result = "fail"
```

## What changed

- `claude/skills/plan-v2-engine/references/elaborate.md`: a new "Follow-up milestone" section ahead of section 1. It covers `/plan-v2 <slug> --add-milestone` on an approved or running plan: run section 1's preconditions, ask for the goal in plain chat, ask the position (append, or `--before` a milestone not yet run) through `AskUserQuestion`, record the decision with `plan decide --new` (example record with no `id` and `rejected` as `{option, because}`), pick a free id, run `plan milestone add ... --defer --reason ... [--before <later>]`, then elaborate by sections 1 to 7. It includes an `add-many` example row carrying `reason`. It separates this path from the implement engine's re-scope at the gate.
- `claude/skills/plan-v2-engine/SKILL.md`: `--add-milestone` added to Arguments as a bare flag, and the elaborate.md reference bullet now names it.
- `claude/commands/plan-v2.md`: `--add-milestone` added to the argument-hint and the Bindings table.

Flags and shapes were checked against the code: `plan milestone add --help` (`--before`, `--defer`, `--reason`), `tomlctl/src/plan/milestone.rs` `add` and `before_slot`, `tomlctl/src/plan/records.rs` `row_rejected` and `upsert_decision`, the provenance and class vocabularies in `tomlctl/src/plan/schema.rs`, and the schedule states in `tomlctl/src/tasks/milestones.rs`.

## Checks

The task check ran two commands. The accept check (c2) passed. The narrow `cli::dispatch::tests` run (c1) failed on one test, `cli::dispatch::tests::lint::workflow_scripts_logic_passes_under_node`. That test's assertions fail in `claude/workflows/tests/harness.test.mjs` (lines 651 and 674), which exercise `claude/workflows/implement-v2-milestone.js`. That file is modified in the working tree, and both files are held by sibling tasks. This task touched no workflow script, so the failure comes from a sibling's in-flight edit. I recorded it here and did not rerun it, as the procedure says. The other 55 dispatch tests passed, the carrier and skill catalogue gates among them.
