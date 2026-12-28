Status: done — git's answers about a commit, a row's missing commit and a milestone's latest implement run each have one home, and the old copies are gone

```toml run-note
files_touched = [
  "tomlctl/src/agents/schema.rs",
  "tomlctl/src/backlog/add.rs",
  "tomlctl/src/backlog/convert.rs",
  "tomlctl/src/flow/tracking.rs",
  "tomlctl/src/gate/base.rs",
  "tomlctl/src/git_stdin.rs",
  "tomlctl/src/io.rs",
  "tomlctl/src/plan/approve.rs",
  "tomlctl/src/plan/checkpoint.rs",
  "tomlctl/src/plan/drift.rs",
  "tomlctl/src/plan/emit.rs",
  "tomlctl/src/plan/lane.rs",
  "tomlctl/src/plan/next.rs",
  "tomlctl/src/plan/run_notes.rs",
  "tomlctl/src/plan/run_report.rs",
  "tomlctl/src/review/bounds.rs",
  "tomlctl/src/review/runs.rs",
  "tomlctl/src/review/schedule.rs",
  "tomlctl/src/tasks/milestones.rs",
  "tomlctl/src/tasks/remove.rs",
  "tomlctl/src/tasks/schema.rs",
  "tomlctl/tests/plan_approve.rs",
]

[[deviations]]
what = "git_stdin.rs gained a fourth function, head_commit, over the rev lookup, and `plan emit launch-args` and `backlog add --auto-base-sha` moved to the shared lookup too"
why = "approve.rs and emit.rs both need HEAD's commit or a refusal; without it each would word that refusal itself. The alternative, leaving emit.rs on its own rev-parse, kept a second copy of the question"

[[deviations]]
what = "WORKER_AGENTS moved to tasks/schema.rs, and its two copies in plan/emit.rs and tasks/milestones.rs are gone"
why = "is_started, now a method of the row, needs the list, and it stood twice in this task's files"

[[provides]]
symbol = "git_stdin::commit_of"
path = "tomlctl/src/git_stdin.rs"
use = "the full sha of the commit a rev names, none when it names none"
changed = ""

[[provides]]
symbol = "git_stdin::head_commit"
path = "tomlctl/src/git_stdin.rs"
use = "the full sha of HEAD's commit, or an error when it has none"
changed = "`plan approve` and `plan emit launch-args` say that HEAD names no commit in the folder, in place of git's `Needed a single revision`"

[[provides]]
symbol = "git_stdin::is_ancestor"
path = "tomlctl/src/git_stdin.rs"
use = "whether one commit is another or in its history; a commit git cannot read is an error"
changed = "the error `review run start` gives when git fails now names both commits"

[[provides]]
symbol = "git_stdin::common_git_dir"
path = "tomlctl/src/git_stdin.rs"
use = "the git directory a repository's worktrees share, joined onto the root, links unresolved"
changed = "`flow tracking` names the failed command as `git rev-parse --git-common-dir`, and refuses a path that is not UTF-8 where it used a mangled one"

[[provides]]
symbol = "TaskRow::has_commit"
path = "tomlctl/src/tasks/schema.rs"
use = "whether a row carries a commit, a blank one counting as none"
changed = "`plan next`, `plan emit launch-args` and the milestone schedule now read a blank commit as none"

[[provides]]
symbol = "TaskRow::is_started"
path = "tomlctl/src/tasks/schema.rs"
use = "whether a worker has started the row and no commit holds its edits yet"
changed = ""

[[provides]]
symbol = "tasks::schema::WORKER_AGENTS"
path = "tomlctl/src/tasks/schema.rs"
use = "the agent names that say a worker has started a row"
changed = ""

[[provides]]
symbol = "checkpoint::latest_implement_run"
path = "tomlctl/src/plan/checkpoint.rs"
use = "a milestone's latest implement run that was not skipped, or none"
changed = ""

[[provides]]
symbol = "checkpoint::dispatching_run"
path = "tomlctl/src/plan/checkpoint.rs"
use = "the same run, refused when there is none or it records no task ids"
changed = ""

[[reuse]]
need = "run git at a root and read its status"
found = "tomlctl/src/git_stdin.rs git_at, git_output, git_stdout, git_failed"
did = "called"

[[reuse]]
need = "whether a row carries a commit"
found = "tomlctl/src/tasks/schema.rs TaskRow::is_committed"
did = "extended"

[[reuse]]
need = "a milestone's latest implement run"
found = "tomlctl/src/plan/run_report.rs latest_run"
did = "extended"

[[reuse]]
need = "line endings and text fields of a stored agent record"
found = "tomlctl/src/tasks/schema.rs lf, str_or"
did = "called"

[[reuse]]
need = "whether an error is tagged not found"
found = "tomlctl/src/io.rs is_not_found"
did = "called"

[[reuse]]
need = "a flow's two folders as path prefixes"
found = "tomlctl/src/plan/claims.rs FlowPaths, tomlctl/src/layout.rs FLOWS_DIR and DOCS_FLOWS_DIR"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 104"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(a_rev_with_no_commit_is_none_and_an_ancestor_test_of_one_is_an_error)'"
result = "pass"
```

## What changed

**Git (`git_stdin.rs`).** `commit_of`, `head_commit`, `is_ancestor` and `common_git_dir` stand beside `git_at`.

- `plan/drift.rs`: its `resolve` and `is_ancestor_of_head` are gone.
- `review/runs.rs` and `gate/base.rs`: each `resolve_rev` keeps its own refusal, word for word, around `commit_of`.
- `review/bounds.rs`: its `is_ancestor` is gone, and `runs.rs` calls the shared one.
- `flow/tracking.rs`, `backlog/add.rs` and `backlog/convert.rs` ask `common_git_dir`. `add.rs` resolves links on top, and `convert.rs` still falls back when it fails.
- `plan/approve.rs` starts no git by hand and no longer tests `GIT_DIR`. `loose_head` stays.
- `flow/active.rs`, the ancestor test in `plan/checkpoint.rs` and `latest_run` in `plan/gate/list.rs` are untouched.

What a user sees changed in `plan approve`: with `GIT_DIR` exported, it now stamps the commit of the repository at its root, the one it already checked for uncommitted files. Before, it stamped the commit of the repository `GIT_DIR` named.

**A row's commit (`tasks/schema.rs`).** `has_commit` trims, and `is_committed` uses it. It replaces the tests in `emit.rs`, `next.rs` (two), `drift.rs`, `remove.rs` and `review/schedule.rs`. `is_started` replaces the function in `milestones.rs` and the same rule in `lane_paths`. The two in `drift.rs` and `remove.rs` that also look at the row's status or any agent name keep the rest of their own rule.

**The latest implement run (`plan/checkpoint.rs`).** `run_notes.rs` and `lane.rs` call `dispatching_run`, whose two refusals keep their words. `run_report.rs` calls `latest_implement_run`.

**Private copies.** `lf` and `str_or` in `agents/schema.rs` and `is_not_found` in `backlog/add.rs` are deleted. `str_or` in `tasks/schema.rs` is now visible to the crate.

**Folder names.** `patterns`, the two flow-record tests in `bounds.rs` and the settle note's path take the names from their owners. The values are the same.

**One comment.** The doc comment of `capture_row_id` in `io.rs` lost its list of call sites and keeps why an absent id reads as empty text.

## Tests

- `approve_stamps_the_roots_head_under_an_exported_git_dir` runs with a loose branch ref and with a packed one, so both ways of reading HEAD are covered.
- `a_blank_commit_is_no_commit_and_leaves_a_worked_row_started` covers the row's methods, and `a_blank_commit_is_no_commit_to_the_schedule` the milestone's state. The callers in `next.rs` and `emit.rs` have no test of their own for a blank commit; they call the same method.
- `a_rev_with_no_commit_is_none_and_an_ancestor_test_of_one_is_an_error` covers the git functions, and was run by hand. The wider suite is left to the milestone's gate.
