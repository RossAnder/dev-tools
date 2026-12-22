Status: done — all six places feed git through `git_stdin::output_with_input`

```toml run-note
files_touched = [
  "tomlctl/src/git_stdin.rs",
  "tomlctl/src/lib.rs",
  "tomlctl/src/gate/base.rs",
  "tomlctl/src/review/survey.rs",
  "tomlctl/src/plan/worktree.rs",
  "tomlctl/src/flow/tracking.rs",
  "tomlctl/src/backlog/evidence_ops.rs",
  "tomlctl/src/plan/gate/list.rs",
]

[[deviations]]
what = "the shared function returns the result of the stdin write beside git's output, not the output alone"
why = "three callers (plan/worktree.rs, flow/tracking.rs, plan/gate/list.rs) treat a failed write as a failure and two ignore it, so dropping it or raising it inside would change one group"

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 29"
result = "pass"
```

## What changed

- `git_stdin.rs`: new. `output_with_input(cmd, input)` pipes stdin and stdout, writes the input from
  a scoped thread, and returns the output and the write's result. Stderr stays the caller's.
- `lib.rs`: declares the module.
- `gate/base.rs`: its own `git_stdin` stays as a thin wrapper holding this module's command and error
  text for its two callers. It still ignores a failed write.
- `review/survey.rs`: `read_tree` no longer goes through a temporary file. The exit-code check of
  `git_output` is split into `successful_stdout`, which both paths use. A failed write is reported
  under the former `git cat-file input:` text, after git's own failure.
- `plan/worktree.rs`: same error texts, the writer-panic one included, now raised by the shared
  function.
- `flow/tracking.rs`, `plan/gate/list.rs`: the input was written inline and is now written from the
  thread. A failed write is still an error in the first and no answer in the second. In
  `tracking.rs` git is now waited for before that error is returned. The uncommitted edits already
  in `tracking.rs`, to the exclude block, are not this task's.
- `backlog/evidence_ops.rs`: same behaviour, a failed write still ignored.
