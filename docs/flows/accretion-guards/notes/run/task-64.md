Status: done — a failed migration keeps both sets of exclude names, leaves no stamp, and can be repaired and rerun

```toml run-note
files_touched = ["xtask/src/migrate/apply.rs", "xtask/src/migrate/classify.rs"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 64"
result = "pass"

[[checks]]
command = "cargo nextest run -p xtask -E 'test(/migrate::(apply|classify)::/)'"
result = "pass"
```

## What changed

`xtask/src/migrate/apply.rs`: `restore_exclude` writes the saved exclude text with each pattern of the current block that it lacks, so both old and new names stay hidden. When `migrate` fails, `apply` also removes the layout stamp and reports a removal that fails. The local-mode test now asserts both sets of names, and a new test fails on a second scope store, repairs it and reruns, with and without a flow.

`xtask/src/migrate/classify.rs`: the merge-and-clash logic of `run_dirs` is now `directory_rename`, which `scope_stores` also calls, so an existing `.claude/review/` is merged into and only a shared entry other than `.gitignore` blocks.
