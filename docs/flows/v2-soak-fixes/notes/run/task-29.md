Status: done — gate-list entries carry expected_s from the last passing run, and an accept check whose expected_s outlasts the task-check budget is deferred to the gate with a fitted timeout

```toml run-note
files_touched = [
  "tomlctl/src/plan/gate/list.rs",
  "tomlctl/src/plan/gate/run_dir.rs",
  "tomlctl/src/plan/task_check.rs",
  "tomlctl/src/tasks/schema.rs",
  "claude/skills/tomlctl/references/tasks-store.md",
  "claude/skills/tomlctl/references/plan-task-check.md",
  "tomlctl/src/plan/emit.rs",
  "tomlctl/src/tasks/add.rs",
  "tomlctl/src/tasks/show.rs",
  "tomlctl/src/tasks/update.rs",
  "tomlctl/src/plan/store.rs",
]

[[deviations]]
what = "The accept-declared timeout is written as max(the entry's timeout or the run default, 2 x expected_s), through a separate RunEntry.declared_s, rather than as a fixed timeout_s on the list entry"
why = "A fixed timeout_s on the entry overrides the run's --timeout-s, so a short expected_s would shrink a long default; the max only ever raises the budget. A recorded duration sets expected_s for progress but never the timeout, since the spec sizes only the accept entry's timeout"
means = "gate-list set that entry's timeout from expected_s"

[[deviations]]
what = "A deferred check is a new task-check outcome, deferred_to_gate, with an empty id and no script, counted under its own key and passing the call's exit"
why = "NotRunReason and Outcome live in gate::run_dir, outside the task's files; a local CheckOutcome variant keeps the runner's vocabulary untouched. Not being a pass, the gate's pending tier lists it, first, as the outcome asks"
means = "record it deferred_to_gate"

[[deviations]]
what = "An accept entry's expected_s raises no schema_version"
why = "Readers that do not know the key ignore it; the only loss on an older binary's write is the hint itself. Easy to add a stamp later if wanted"
means = ""

[[deviations]]
what = "expected_duration counts pass and flaky runs as passing, and orders runs by their at time with store order breaking ties"
why = "Both passed in the sense split_carried already uses; at is the only cross-milestone clock the gate rounds carry"
means = ""

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/plan-engine.md"
summary = "The plan emit gate-list section does not yet say list.toml entries carry expected_s from the last passing run, nor that an accept entry's expected_s rides on the printed entry; that file was held by a sibling task"
why = "The gate-list reference should name the new key beside timeout_s"

[[tangential]]
kind = "debt"
area = "tomlctl/src/tasks/snapshot.rs"
summary = "The snapshot's accept projection does not show expected_s"
why = "glimpse would not display a check's declared duration"

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 29"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check < each granted .rs file (emit.rs, add.rs, show.rs, update.rs, store.rs)"
result = "pass"
```

## What changed

- `tomlctl/src/tasks/schema.rs`: `Accept` gains `expected_s: Option<u64>`, read strictly (a negative or non-integer value is refused) and written only when set; test literals updated, plus a round-trip and refusal test.
- `tomlctl/src/plan/gate/run_dir.rs`: `RunEntry` gains `expected_s` (written to `list.toml`) and `declared_s` (an accept entry's own figure); `from_list` reads both from the entry's `expected_s`, and the written `timeout_s` is never less than `TIMEOUT_PER_EXPECTED` (2) times `declared_s`.
- `tomlctl/src/plan/gate/list.rs`: `expected_duration` returns the `duration_s` of the latest passing run of the exact command text, skipping a proof's `accept:` row with no duration; `size_entries` applies it to run entries. Gate-owned accept commands, pending task checks and a fix row's accept checks carry the accept's `expected_s`; a narrow entry copies it only when it runs the full command unfilled. Tests in `expected_duration_tests`.
- `tomlctl/src/plan/task_check.rs`: worker and test accept entries carry the declared duration; a check whose `expected_s` exceeds `--budget-s` is not written to the run directory, is recorded `deferred_to_gate` in `task-result.json` and the printed object, and is flagged in `--list`. The gate list reads it as not passed and so lists it in the pending tier.
- Granted by request Q9 (every item `granted`): `tomlctl/src/plan/emit.rs` sizes entries from the plan store before writing the run dir; `tomlctl/src/tasks/add.rs` accepts and validates an authored `expected_s`; `tomlctl/src/tasks/show.rs` echoes it; `tomlctl/src/tasks/update.rs` and `tomlctl/src/plan/store.rs` add the field to test literals.
- References: `tasks-store.md` documents the key (`#accept-expected`); `plan-task-check.md` documents the deferral, the outcome, the count and the exit rule.

The task check ran under the installed binary, whose printed counts predate the new key; the gate's rebuilt binary prints it.
