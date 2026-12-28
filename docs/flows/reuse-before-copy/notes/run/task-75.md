Status: done — plan approve and close read and write the flow's status through `flow/schema.rs`, and `FlowPaths` is built from the names in `layout.rs`

```toml run-note
files_touched = [
  "tomlctl/src/flow/schema.rs",
  "tomlctl/src/plan/approve.rs",
  "tomlctl/src/plan/authored.rs",
  "tomlctl/src/plan/claims.rs",
  "tomlctl/src/plan/close.rs",
  "tomlctl/src/plan/commit_paths.rs",
  "tomlctl/src/plan/run_note.rs",
]

[[deviations]]
what = "`plan approve` takes the committed documents' paths from `FlowPaths::docs_dir`, not `layout::flow_docs_dir`"
why = "git takes them as repo-relative text beside the store paths, which `FlowPaths` already holds; `flow_docs_dir` gives a path under the root that would have to be made relative again"
means = "take the folder of a flow's documents from `layout::flow_docs_dir`"

[[reuse]]
need = "read and write a flow's status"
found = "tomlctl/src/flow/schema.rs status_of and set_status"
did = "called"

[[reuse]]
need = "a flow's own directories as repo-relative text"
found = "tomlctl/src/plan/claims.rs FlowPaths"
did = "extended"

[[reuse]]
need = "the directory of a flow's documents under a root"
found = "tomlctl/src/layout.rs flow_docs_dir"
did = "called"

[[reuse]]
need = "a validation refusal that is its message alone"
found = "tomlctl/src/errors.rs refusal"
did = "called"

[[reuse]]
need = "start git and refuse with its stderr"
found = "tomlctl/src/git_stdin.rs git_at and git_stdout"
did = "called"

[[reuse]]
need = "whether a stored path is absolute on any platform"
found = "tomlctl/src/io.rs absolute_anywhere"
did = "called"

[[reuse]]
need = "strip a leading byte-order mark"
found = "tomlctl/src/io.rs strip_bom"
did = "called"

[[tangential]]
kind = "question"
area = "tomlctl/src/plan/approve.rs"
summary = "`head_commit` honours an exported `GIT_DIR` while the uncommitted-files check before it now reads only the repository at the root"
why = "with a `GIT_DIR` naming another repository, the approval would check one repository and stamp a commit of the other"
proposal = "start `head_commit`'s git through `git_at` and drop its `GIT_DIR` test, or say in its comment why it keeps the caller's repository"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 75"
result = "pass"
```

## What changed

- `flow/schema.rs`: the three `allow(dead_code)` marks are gone, since the status word, `status_of` and `set_status` now have callers. Their behaviour is unchanged.
- `plan/claims.rs`: `FlowPaths` is built from `FLOWS_DIR` and `DOCS_FLOWS_DIR`, with the same strings as before. `escapes` calls `absolute_anywhere` on the canonical path and the sidecar suffix is imported. Their users should see no change.
- `plan/approve.rs`: `context_status`, the private refusal, the private `git_stdout` and the private constants are gone. `activate` passes the branch and scope to `set_status`, which writes the same keys in the same order. The uncommitted-files check starts through `git_at`, so it ignores the variables a git hook exports.
- `plan/close.rs`: `context_status`, `complete`, the private refusal and the private constants are gone.
- `plan/commit_paths.rs`: `flow_closed` uses `status_of` and the shared names.
- `plan/authored.rs`, `plan/run_note.rs`: the byte-order mark is stripped with `strip_bom`, and the documents' folder comes from `flow_docs_dir`.

`head_commit` keeps its own `git -C root` start, as the task's detail says, and runs it through the shared `git_stdout`. The detail says a comment there explains why, but the function has none; its `GIT_DIR` test is the only sign of the intent.

The task check ran format, lint, the dispatch tests and both accept checks. The integration tests of approve, close and commit-paths were not run here; the gate runs them.
