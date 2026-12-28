Status: done — `landed` in `plan emit commit-paths --for flow` now asks `Store::milestone_committed`

```toml run-note
files_touched = ["tomlctl/src/plan/commit_paths.rs"]

[[reuse]]
need = "whether a milestone is committed"
found = "tomlctl/src/tasks/schema.rs Store::milestone_committed"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 251"
result = "pass"
```

## What changed

`tomlctl/src/plan/commit_paths.rs`: `run` sets `landed` from `Store::milestone_committed`, the comment above it says "committed" in place of "stamped", and the `TaskRow` import is gone. `tomlctl/src/tasks/schema.rs` is unchanged.

What a user of `--for flow` sees changed: a milestone now counts as landed only when it holds at least one row and every row is `done` and stamped. A stamped row that is no longer `done`, or a milestone with no rows, no longer counts, so a changed store and sidecar pair that the work commit also owns is then left out of the flow list. The other callers of `milestone_committed` see no change.

The earlier uncommitted edits to `commit_paths.rs` in the tree were already there and are kept.
