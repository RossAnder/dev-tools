Status: done — the seven findings are fixed, with tests, and the task check passes

```toml run-note
files_touched = [
    "tomlctl/src/review/bounds.rs",
    "tomlctl/tests/review_runs.rs",
    "tomlctl/src/tasks/update.rs",
    "tomlctl/src/concern_owners.rs",
    "tomlctl/src/review/reconcile.rs",
    "tomlctl/tests/tasks_write.rs",
    "claude/skills/tomlctl/references/tasks-write.md",
    "claude/skills/tomlctl/references/tasks-store.md",
    "tomlctl/src/layout.rs",
    "tomlctl/src/flow/tracking.rs",
    "tomlctl/src/plan/holders.rs",
    "tomlctl/src/plan/claims.rs",
    "tomlctl/src/store_guard.rs",
    "tomlctl/src/plan/check.rs",
    "tomlctl/src/plan/emit.rs",
    "claude/skills/tomlctl/references/owners.md",
    "tomlctl/tests/owners.rs",
    "tomlctl/src/generated.rs",
]

[[tangential]]
kind = "defect"
area = "tomlctl/src/review/bounds.rs"
summary = "`compute` reads a merge stamp's files with a plain `git show`, which lists none for a clean merge"
why = "a flow-bound run over a merge stamp and an ordinary one leaves the merge's files out of its scope, yet records the merge among its `stamps`, so --unreviewed later counts it as reviewed"
proposal = "pass `--diff-merges=first-parent` in `compute`'s `show` too, as `scope_holds` does"

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 34"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --no-fail-fast -E 'test(/^(owners::|tasks_write::owner_note|review_reconcile::|review_runs::(a_scoped|flow_bounds|unreviewed|older)|plan_view::owner|layout::|store_guard::|concern_owners::|generated::|review::bounds::|review::reconcile::|plan::(claims|holders|check)::|flow::tracking::)/)'"
result = "pass"
```

## What changed

- **F96**, `review/bounds.rs`: `scope_holds` runs `git show --diff-merges=first-parent`, which
  ignores `log.diffMerges`. A run by hand in a scratch repository (git 2.98.0) showed `-m
  --first-parent` listing no file of a clean merge under `remerge`, `cc`, `combined` and `off`, and
  the new form listing it under each. `review_runs.rs` covers those settings and `separate`.
- **F77**: already settled by the merge rule in the tree when this task began (automatic writers
  only add to a held entry's paths), with its test `owner_note_stamp_keeps_the_held_paths`.
  `NewOwner.paths` is unchanged. That test now also expects the path the stamp adds.
- **F81**, `concern_owners.rs`: `record_each` folds each concern to one line through `one_line`,
  which `concern_key` shares; `owner_entry` passes the concern as given. `owners add` still refuses
  a multi-line concern.
- **F99**: `stamped_owners` collects the row's other files and those of the rows that need it, less
  the owner file and any file one of those rows notes `(delete)`. The new
  `concern_owners::path_globs` turns them into globs, with `generated::is_folder` (now a free
  function) telling a folder from a file; `owner_entry` in `review/reconcile.rs` calls it too, so a
  finding on a folder now records `<folder>/**`, and a blank path is skipped. The new test checks
  who sees the owner through `owners list --touching`, which uses the same `touched` match as the
  worker view.
- **F82**, `layout.rs`: holds the four store paths and `REPO_STORES`; `tracking`, `holders`,
  `claims`, `bounds`, `store_guard` and `concern_owners` read them. In a local clone's exclude block
  the `backlog-evidence/` line now follows the four stores; the set of patterns is the same.
- **F84**: `plan/check.rs` reads `emit::EXECUTORS`.
- **F87**: `concern_owners::list` reads through `io::read_toml`, so a store that is not TOML fails
  as `parse` with its path, and a malformed row stays `validation`. `load` is unchanged.

The references `owners.md`, `tasks-store.md` and `tasks-write.md` say the same.

The hand-run test selection passed 133 of 133. The accept check is the gate's and was not run here.
