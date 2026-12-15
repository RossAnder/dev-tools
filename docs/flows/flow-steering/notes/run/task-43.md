Status: done — dropping a milestone hands what it waited on to the milestones after it, and one method holds the finished states

```toml run-note
files_touched = [
  "tomlctl/src/tasks/milestones.rs",
  "tomlctl/src/plan/drop.rs",
  "tomlctl/src/plan/close.rs",
  "tomlctl/src/plan/checkpoint.rs",
  "tomlctl/src/plan/gate/list.rs",
  "tomlctl/tests/plan_milestone.rs",
]

[[tangential]]
kind = "debt"
area = "claude/skills/tomlctl/references/plan-milestone.md"
summary = "The `plan milestone drop` section does not say that a drop extends the `after` of the milestones that named the dropped one"
why = "A reader of the reference would not expect the drop to change other milestones' rows, or to see their `after` in the audit trail"
proposal = "Add a sentence: each milestone whose `after` names the dropped one gains the milestones it waited on, through its own `after` or its rows' edges, that are stored before it, with a `[[changes]]` row each on an audited store"

[[tangential]]
kind = "debt"
area = "tomlctl/src/backlog/edit.rs"
summary = "The test module's import of `FIELD_PROBLEM` is unused, so the lib test build warns"
why = "`cargo clippy --workspace --locked` does not build test targets, so the lint gate does not show it; another task's unfinished edit may be the cause"

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 43"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^plan_milestone::.*drop/) or test(/tasks::milestones::tests/)'"
result = "pass"
```

## What changed

- `tomlctl/src/plan/drop.rs`: the drop reads the milestone's direct upstream before its rows go, then adds those ids to the `after` of every milestone that names the dropped one. An id already listed, or not stored before that milestone, is left out. An audited store gets one `after` change row per milestone changed, carrying the drop's reason. The command's printed output is unchanged.
- `tomlctl/src/tasks/milestones.rs`: `MilestoneState::is_finished` and the private `finished` helper hold the set `done`, `empty`, `dropped`; `schedule` uses the helper.
- `tomlctl/src/plan/close.rs`, `tomlctl/src/plan/checkpoint.rs`, `tomlctl/src/plan/gate/list.rs`: the copied lists are gone and each caller uses `is_finished`.
- `tomlctl/tests/plan_milestone.rs`: a new test drops B while A is parked, once with B's edge to A held only by its row's needs and once only by its `after`, and expects C to stay `waiting` on A. Another drops a `deferred` row. The refusal cases gain a `pending` row with a commit stamp and no agent. The existing drop test expects the extra `after` change row.

## Behaviour to know

- Upstream ids are handed on whether or not they are finished, as the finding's fix describes, so a finished one is listed too and holds nothing back.
- `milestones::upstream` refuses an `after` naming no stored milestone, a dangling edge and a cycle. A drop in a store with one of those now fails with that error, as `plan emit schedule` already does there.
- A flow that dropped a middle milestone before this change is not repaired; its later milestones need `plan milestone update --after` by hand.

The accept check, that the findings no longer reproduce, is the gate's and was not run here.
