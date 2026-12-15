Status: done — `plan milestone drop` removes a milestone's unheld rows and keeps the milestone as a finished, readable record

```toml run-note
files_touched = [
  "tomlctl/src/plan/drop.rs",
  "tomlctl/src/plan/mod.rs",
  "tomlctl/src/plan/dispatch.rs",
  "tomlctl/src/plan/milestone.rs",
  "tomlctl/src/plan/check.rs",
  "tomlctl/src/plan/close.rs",
  "tomlctl/src/plan/gate/list.rs",
  "tomlctl/src/cli/types/plan.rs",
  "tomlctl/src/tasks/milestones.rs",
  "tomlctl/src/tasks/mod.rs",
  "tomlctl/src/tasks/remove.rs",
  "tomlctl/src/tasks/schema.rs",
  "tomlctl/tests/output_options.rs",
  "tomlctl/tests/plan_check.rs",
  "tomlctl/tests/plan_close.rs",
  "tomlctl/tests/plan_milestone.rs",
]

[[deviations]]
what = "A row of another milestone coupled to one of the rows refuses the drop, as one that needs it does"
why = "The schedule counts a coupling edge as a dependency and `tasks remove` refuses on one; stripping it silently would leave an unaudited edit on a row outside the milestone"
means = "the design names only `needs` and `after:` premises"

[[deviations]]
what = "A dropped milestone is final: `update`, a second `drop` and `add --before` it are refused"
why = "`update --defer` or a review edit would otherwise revive it while its rows stay gone and its drop record stays on it; the alternative, allowing edits to other fields, has no use"
means = "the design does not say what a later edit does"

[[deviations]]
what = "`dropped` holds only while the milestone has no row: a row added to it later makes it read by its rows again, in the schedule and in `plan check`"
why = "`tasks add` and `tasks update --milestone` still accept a dropped milestone, and treating it as finished would let the flow close over live work"
means = "the design does not cover a row joining a dropped milestone"

[[deviations]]
what = "`plan check` skips a dropped milestone in every milestone class, and a contract whose tasks were all dropped raises nothing, its missing `check` included"
why = "A finding with no row ids, or naming a removed row, is kept in every `--milestone` scope, so an old error on the dropped milestone would have stopped every other milestone's check"
means = "the design says to skip it wherever a deferred one is skipped"

[[tangential]]
kind = "question"
area = "tomlctl/src/tasks/milestones.rs"
summary = "Dropping the middle of an `after` chain loses the order of its ends: with C after B after A, dropping B lets C run before A is done"
why = "The design treats a dropped milestone as finished, and an `empty` one already behaves this way, but `plan milestone drop` does not say the order was lost; printing the milestones it freed, or carrying B's `after` over to C, would"

[[tangential]]
kind = "debt"
area = "tomlctl/src/tasks/add.rs"
summary = "`tasks add` and `tasks update --milestone` accept a dropped milestone"
why = "The row then makes the milestone run again; `reject_undeclared_milestone` is the one place to refuse it"

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 12"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E '<the new drop tests, the neighbouring plan_check tests, output_options, and the tasks and plan unit tests of the edited modules>'"
result = "fail"
```

## What changed

- `plan/drop.rs`: the verb. One locked write removes the rows and sets `elaboration = "dropped"`, `drop_reason`, `dropped_rows` and `dropped_files`, with a trail row for each on an audited store. `defer_reason` stays as it was. It prints `{ok, id, dropped_rows, dropped_files, backlog, plan_refs}`: `backlog` is the items the rows were to close, and each `plan_refs` entry is `{task, kind, id, field}`, the shape `tasks remove` prints plus the row it names.
- `tasks/remove.rs`: `retire_milestone` holds the refusals and removes the rows, each with the tombstone `tasks remove` writes. A row counts as held when its `agent` or `commit` is set, whatever its status, because a replan returns a row to `pending` with its `agent` kept.
- `tasks/schema.rs`, `tasks/milestones.rs`: the new fields, written only when set so other stores keep their bytes and the schema version is unchanged, and the `dropped` schedule state, which satisfies what waits on it. It wins over an open elaborate run.
- `plan/close.rs`, `plan/gate/list.rs`: `dropped` counts as finished; a narrow gate run before only dropped milestones still owes the closing full run.
- `plan/check.rs`: a decision, contract or undone handover naming a removed row, and a decision binding a removed row's file, is settled. An id no drop recorded is still an error.
- `plan/milestone.rs`: the refusals on a dropped milestone.

The hand run ended with 125 of 126 tests passing. The one failure was `drop_frees_what_waited_on_it_and_lets_the_flow_close`, whose own setup stamped a commit the sandbox does not have. The setup was corrected and the test then passed in the task check; the other 125 were not rerun, since only that test's body changed after them.

The reference pages do not describe the verb yet; a later task owns them.
