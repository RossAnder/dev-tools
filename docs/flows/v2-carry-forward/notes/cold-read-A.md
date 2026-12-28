Verdict: a worker could carry out tasks 1, 2, 5, 6, 7 and 8 as written; two points stop it, one in task 3 and one in task 4. No premise was false.

```toml sources
read_at = "396e04bf75f017702c2bc12bc04cfa5622af8fca"
dirty = [".claude/flows/v2-carry-forward/tasks.toml"]

[[source]]
path = ".claude/flows/v2-carry-forward/tasks.toml"
claim = "The eight task rows and specs, read through plan view and tasks show"

[[source]]
path = "tomlctl/src/plan/view/usable.rs"
line = 108
claim = "The finished list picks rows by status Done, the only mark of a finished row"

[[source]]
path = "tomlctl/src/plan/view/usable.rs"
line = 147
claim = "owner_entry joins several concerns of one owner file on one line ending in the path"

[[source]]
path = "tomlctl/src/tasks/schema.rs"
line = 572
claim = "Status is Pending, InProgress, Done, Failed, Deferred or Parked"

[[source]]
path = "tomlctl/src/plan/holders.rs"
line = 210
claim = "closure walks needs both ways, transitively, and reads no status"

[[source]]
path = "tomlctl/src/gate/run_dir.rs"
line = 100
claim = "NotRunReason is a closed enum of tier, lock, budget, skip and stopped"

[[source]]
path = "tomlctl/src/plan/task_check.rs"
line = 173
claim = "A recorded reason that NotRunReason cannot parse makes the whole task result unreadable"

[[source]]
path = "tomlctl/src/plan/task_check.rs"
line = 402
claim = "A not_run check fails the task unless its reason is lock or budget"

[[source]]
path = "tomlctl/src/plan/check.rs"
line = 886
claim = "rows_being_authored covers only elaborating milestones once a plan is approved"

[[source]]
path = "tomlctl/src/cli/types/mod.rs"
line = 46
claim = "The FEATURES list, which holds none of the seven new names"
```

## Unactionable points

1. **Task 3, which rows count as unfinished.** The detail asks for "up to five unfinished rows of the milestone" and then says to "take the rows from the needs graph and never from a status". The two cannot both be followed. `closure` (`tomlctl/src/plan/holders.rs:210`) says which rows are related and nothing about which are finished; the only mark of a finished row is `status == Done`, which the finished list itself uses (`tomlctl/src/plan/view/usable.rs:108`). Read literally, the new list also holds every unrelated done row, which then appears again under `Finished beside this task`. The accept entry, "an unfinished task ... whatever that task's status says", repeats the conflict. `Status` also has `Failed`, `Deferred` and `Parked` (`tomlctl/src/tasks/schema.rs:572`), and the plan does not say whether those are planned work.
   Missing: the statuses that are left out. The likely meaning is every status but `done`, with `in-progress` never required; `deferred` and `parked` need a word of their own.

2. **Task 4, how a left-out entry is recorded.** The detail says "each recorded as `not_run` with the request's id as the reason". `reason` in `task-result.json` is `NotRunReason`, a closed enum of five words in `tomlctl/src/gate/run_dir.rs:100`, a file the task does not hold. Reading the record back parses that word, and an unknown one makes the whole record unreadable (`tomlctl/src/plan/task_check.rs:173`), so `plan run notes` and the gate list would lose the task's other results too. A worker must choose between asking for `gate/run_dir.rs`, giving the task check a reason type of its own, and putting the id in `summary`.
   The same sentence leaves the exit code open: a `not_run` check fails the task unless its reason is `lock` or `budget` (`tomlctl/src/plan/task_check.rs:402`), while the outcome says no failure is recorded.
   Missing: which field holds the request's id, and that a left-out entry does not fail the check. No accept entry covers a granted change that carries no command, so a wrong choice would not show.

## False premises

None. Every `at base` premise of tasks 1 to 5 holds, and each named symbol exists in the file given for it.

Each `call` entry can be reached from the task's own files with no other edit: `symbol_regex`, `same_text` and `git_quiet` are `pub(crate)`, and `stamps_of` is `pub(super)` in `plan/checkpoint.rs`, which reaches the new `plan/change_size.rs`. Task 2 can load the plan store from `tasks/update.rs`, since `plan::store::resolve` and `load` are `pub(crate)`.

## Check commands

| Task | Command | Result |
|---|---|---|
| 1 | `grep -q 'const KEYS: \[&str; 6\]' tomlctl/src/concern_owners.rs` | exit 0, holds |
| 1 | `grep -q 'pub(crate) fn symbol_regex' tomlctl/src/anchor.rs` | exit 0, holds |
| 2 | `grep -q '"symbol", "path", "use", "changed"' tomlctl/src/plan/run_note.rs` | exit 0, holds |
| 3 | `grep -q 'other.status == Status::Done' tomlctl/src/plan/view/usable.rs` | exit 0, holds |
| 3 | `grep -q '^fn closure(tasks: &Store, id: u32)' tomlctl/src/plan/holders.rs` | exit 0, holds |
| 4 | `grep -q 'const CHANGE_KEYS: &\[&str\] = &\["field", "what", "evidence"\]' tomlctl/src/plan/request.rs` | exit 0, holds |
| 5 | `grep -q 'it is minted after approval, so it is not checked' tomlctl/src/plan/check.rs` | exit 0, holds |
| 8 | the loop over the seven feature names in `tomlctl/src/cli/types/mod.rs`, run without its early exit so that it names each | exit 1, all seven missing, as a forward check should be |

The `cargo nextest` checks were not run, because they build the crate. A search of the test files' function names found none that already matches a forward filter, so each should fail now for want of its test. The filter of task 8's guard, `^capabilities::`, matches tests that exist. No check covers a path that a later task has still to clear.

## Weighed and not counted

- Task 1: nearby owners print `path::symbol`, but `owner_entry` (`tomlctl/src/plan/view/usable.rs:147`) joins several concerns of one file on one line that ends in the path. Concerns with different symbols need separate lines. A deep worker can settle that, and no check depends on it.
- Task 5: `rows_being_authored` also feeds `plan/extend-outside-files`, so that warning widens as well. The class table already says it is raised on the same rows as `plan/precedent-no-use`, so nothing contradicts it.

## Coverage

Tasks 1 to 8 were read through the worker view and `tasks show`. Milestone A holds no `ui_states`, no task has a Surface section, and every task cites `design/direction.md#milestone-a`.

Read whole or in the parts the tasks name, under `tomlctl/src/`: `concern_owners.rs`, `anchor.rs`, `convert.rs`, `git_stdin.rs`, `gate/run_dir.rs`, `tasks/update.rs`, `tasks/schema.rs`, `review/anchor.rs`, `review/reconcile.rs`, `review/schedule.rs`, `cli/types/mod.rs`, and in `plan/`: `view.rs`, `view/usable.rs`, `holders.rs`, `page.rs`, `run_note.rs`, `run_notes.rs`, `schema.rs`, `schema_request.rs`, `request.rs`, `task_check.rs`, `lane.rs`, `gate/list.rs`, `check.rs`, `origin.rs`, `duplicates.rs`, `schema_duplicates.rs`, `run_duplicates.rs`, `checkpoint.rs`, `store.rs`. The test files, the README and the reference pages were searched, not read through.

Not checked: the measured figures the details quote (231 qualified names in task 1, the 52-task replay in task 3), and anything that needs a build.
