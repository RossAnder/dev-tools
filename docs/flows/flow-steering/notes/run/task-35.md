Status: done — all ten findings fixed; only the gate-owned reproduce check is left, by the orchestrator's ruling on Q5

```toml run-note
files_touched = [
  "glimpse/src/actions.rs",
  "tomlctl/src/plan/approve.rs",
  "tomlctl/tests/plan_approve.rs",
  "claude/skills/tomlctl/references/plan.md",
  "tomlctl/src/backlog/query.rs",
  "tomlctl/tests/backlog_read.rs",
  "tomlctl/src/backlog/normalise.rs",
  "tomlctl/src/backlog/check.rs",
  "tomlctl/src/backlog/cluster.rs",
  "claude/skills/tomlctl/references/backlog.md",
  "tomlctl/tests/backlog_check_batch.rs",
]

[[tangential]]
kind = "defect"
area = "tomlctl/src/plan/task_check.rs"
summary = "plan task-check runs the milestone-wide review reproduce-status check for the first fix row, where it can never pass"
why = "The gate list merges the identical check of every fix row onto the first row, so that row's task check exits 1 until the reproduce round that follows all rows, and the worker contract forbids done on a non-zero exit."
proposal = "Leave a gate-owned review reproduce-status check out of plan task-check, or record it deferred_to_gate."

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 35"
result = "fail"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/backlog::(check|query|cluster|normalise)::/) | test(/^backlog_(read|check_batch)::/) | test(/^plan_approve::/)'"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path glimpse/Cargo.toml -E 'test(/actions::/)'"
result = "pass"
```

## Checks

The last task check passed 11 of its 12 checks. The one failure is `tomlctl review reproduce-status ... --expect gone`, which the spec marks `Run by: gate`. It reads a reproduction verdict for every finding of the milestone, and none is recorded until the reproduce round after all rows are done.

Request Q5 asked to defer that check, or to confirm that its failure does not stop this row. Item `c1` was ruled `denied` by the orchestrator: the check stays as it is, its failure in this task's own check is expected, and the row is set `done` when every other check passes. Only this gate-owned check was left to the gate.

The narrow runs passed 166 tomlctl tests and 21 glimpse tests.

## What changed

- `glimpse/src/actions.rs`: a move's undo restores `focus` only when the move ends at a closed status. Undoing a take or a reopen leaves the queue rank alone; park, dismiss and resolve still restore it. The take and park undo test asserts both.
- `tomlctl/src/plan/approve.rs`: `milestones`, `stops` and `gate_lists` skip a milestone finished by its drop, through one `live_milestones` helper. A new `plan_approve` test drops the last milestone, then adds a row to it and sees it listed again. `plan.md` says so below the table, since the rule covers three rows of it.
- `tomlctl/src/backlog/normalise.rs`: holds the one `path_components` and the one `evidence_components`. The copies in `check.rs`, `query.rs` and `cluster.rs` are gone, so `--area-prefix` and `cluster` treat `./` and `\` as `--touching` and `check` do.
- `tomlctl/src/backlog/query.rs`: each `--touching` value is settled before the store is read. An absolute path inside the repo becomes repo-relative; one outside it, one holding `..` (absolute ones included) and one with no component are refused with `kind=validation`. The module header no longer counts the filters.
- `tomlctl/src/backlog/check.rs`: a blank summary is refused in the single form and, by line number, in a batch. New unit tests pin the verdict precedence, an id collision over a near wording, an identical wording hiding near ones, and the closest-first direction order. The not-a-collision test now uses a reworded second row.
- `claude/skills/tomlctl/references/backlog.md`: the narrowing sentence names all eight flags, and the `--touching` row states what is refused.
