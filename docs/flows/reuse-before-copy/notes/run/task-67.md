Status: done — tasks/schema.rs holds the shared lookups and words, and every task verb answers an unknown id with `not_found`; the task check still exits 1 on two accept checks that ruling Q4 moved to tasks 77 and 78

```toml run-note
files_touched = [
  "claude/skills/tomlctl/references/tasks-write.md",
  "tomlctl/src/tasks/add.rs",
  "tomlctl/src/tasks/check.rs",
  "tomlctl/src/tasks/dispatch.rs",
  "tomlctl/src/tasks/graph.rs",
  "tomlctl/src/tasks/milestones.rs",
  "tomlctl/src/tasks/ready.rs",
  "tomlctl/src/tasks/remove.rs",
  "tomlctl/src/tasks/schema.rs",
  "tomlctl/src/tasks/show.rs",
  "tomlctl/src/tasks/snapshot.rs",
  "tomlctl/src/tasks/store.rs",
  "tomlctl/src/tasks/update.rs",
  "tomlctl/tests/tasks_write.rs",
]

[[deviations]]
what = "`own_state` calls `Store::milestone_committed` and gathers its rows itself, in place of testing the rows it was handed with `is_committed`"
why = "it is the same rule, and it gives the new function a shipped caller now; testing the rows in place would have written the rule again and left the function unused until task 74"
means = "in own_state, test the rows with is_committed"

[[provides]]
symbol = "TaskRow::is_committed"
path = "tomlctl/src/tasks/schema.rs"
use = "whether a row is done and carries a commit that is not blank"
changed = ""

[[provides]]
symbol = "Store::milestone_committed"
path = "tomlctl/src/tasks/schema.rs"
use = "whether a milestone holds rows and every one is committed"
changed = ""

[[provides]]
symbol = "Store::milestone"
path = "tomlctl/src/tasks/schema.rs"
use = "find a milestone's record by id"
changed = ""

[[provides]]
symbol = "PREMISE_AT_BASE, VERDICT_HOLDS, VERDICT_FAILS"
path = "tomlctl/src/tasks/schema.rs"
use = "the words of a premise's `at` and of its probe's verdict"
changed = ""

[[provides]]
symbol = "tasks::schema::unknown_task"
path = "tomlctl/src/tasks/schema.rs"
use = "the `not_found` refusal of a task id no row carries"
changed = "`tasks update`, `remove`, `closure --task` and `ready --in-flight` answer `not_found` where they answered `validation`; the last two now say `in the store`, not `in the graph`"

[[provides]]
symbol = "tasks::graph::refuse"
path = "tomlctl/src/tasks/graph.rs"
use = "tag a graph error as a validation refusal"
changed = "an error that already carries a kind keeps it"

[[reuse]]
need = "whether a milestone is committed"
found = "tomlctl/src/plan/check.rs milestone_committed"
did = "copied"
why = "task 74 holds that file and deletes its copy"

[[reuse]]
need = "find a milestone by id"
found = "tomlctl/src/plan/checkpoint.rs spec_of"
did = "copied"
why = "task 77 holds that file and moves it to Store::milestone"

[[reuse]]
need = "the words of a premise and its verdict"
found = "tomlctl/src/plan/probes.rs, emit.rs, next.rs and check.rs constants"
did = "copied"
why = "tasks 74 and 77 hold those files and delete those copies"

[[reuse]]
need = "refuse an unknown task id"
found = "tomlctl/src/tasks/show.rs, the refusal written inside show"
did = "extended"

[[reuse]]
need = "read a body flag or its file"
found = "tomlctl/src/io.rs literal_or_file"
did = "called"

[[reuse]]
need = "the folder of a flow's stores"
found = "tomlctl/src/layout.rs flow_dir"
did = "called"

[[reuse]]
need = "a one-line validation refusal"
found = "tomlctl/src/errors.rs refusal"
did = "called"

[[reuse]]
need = "start git in the store's directory"
found = "tomlctl/src/git_stdin.rs git_at"
did = "called"

[[reuse]]
need = "drop repeated ids"
found = "tomlctl/src/convert.rs distinct"
did = "called"

[[tangential]]
kind = "debt"
area = "tomlctl/src/tasks/schema.rs"
summary = "`VERDICT_HOLDS` and `VERDICT_FAILS` carry `#[allow(dead_code)]`, which must go once task 77 uses them"
why = "a stale allow hides a constant that later falls out of use"
proposal = "task 77's worker requests tasks/schema.rs and deletes the two attributes, or the orchestrator schedules it at the drain"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 67"
result = "fail"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^tasks::/) + test(/^tasks_(write|read|graph|audit|spec_add)::/)'"
result = "pass"
```

## The task check

17 of its 19 checks pass, clippy, the `cli::dispatch::tests` subset and both new tests among them. It exits 1 on two:

- "the premise words are declared once" finds the constants in `plan/check.rs`, `plan/next.rs`, `plan/emit.rs` and `plan/probes.rs`.
- "no module finds a milestone with a function of its own" finds `spec_of` in `plan/checkpoint.rs` and `plan/emit.rs`.

Tasks 74, 77 and 78 hold those files and wait on this one. Request Q4 asked to move both checks, and both changes were **granted**: the first goes to task 77 and the second to task 78, at the drain. The stored row still listed both when the check ran. `done` is by the amended spec.

## What changed

- `schema.rs`: the functions and constants above, with a test of the blank-commit case. `in_deferred_milestone` finds its milestone through `Store::milestone`.
- `add.rs`, `dispatch.rs`: `add::body` is gone. `--action-file` and `--detail-file` lose one leading BOM and one trailing newline, and a file that cannot be read is named with its flag.
- `update.rs`: both unknown-id refusals, `is_committed` in `stamped_owners`, `distinct` in place of `dedupe`, and `git_at` in `verify_commit`. `verify_commit` keeps its own handling of git's output, since its refusals are `validation` and explain an empty stderr, which `git_stdout` does not. It now ignores the repository variables a git hook exports, as every `git_at` caller does.
- `graph.rs`: `position` returns the shared refusal and `refuse` passes on a tagged error. A cycle stays `validation`.
- `remove.rs`, `show.rs`, `store.rs`, `ready.rs`, `snapshot.rs`, `check.rs`, `milestones.rs`: moved to the shared helpers.
- A commit that is only blanks no longer counts as a commit in `overlap_findings`, `stamped_owners` or `own_state`. `is_started` in `milestones.rs` keeps its plain empty test: it asks about rows that are not done, which no finding names.
- `tasks-write.md`: the output tables of `update` and `remove` name `not_found`, and the body flags say how their file is read.
- `tasks_write.rs`: two new tests, and two existing ones now expect `not_found`.
