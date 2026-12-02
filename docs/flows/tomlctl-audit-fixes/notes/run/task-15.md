Status: done — tasks update takes --dry-run, previewing the change through a new store::preview that writes nothing.

```toml run-note
files_touched = [
  "tomlctl/src/tasks/store.rs",
  "tomlctl/src/tasks/update.rs",
  "tomlctl/src/tasks/dispatch.rs",
  "tomlctl/src/cli/types/tasks.rs",
  "claude/skills/tomlctl/references/tasks-write.md",
]

[[deviations]]
what = "The flag is threaded through update_many and update_rows; the test-only update keeps its signature and always writes."
why = "tomlctl/src/tasks/import_plan.rs (not this task's file) calls update::update with four arguments in its tests, so adding a parameter would break that file. The CLI reaches only update_many and update_rows."
means = "threaded through the three update entry points"

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml --all-targets"
result = "pass"

[[checks]]
command = "rustfmt --edition 2024 --check (update.rs, store.rs, dispatch.rs, cli/types/tasks.rs)"
result = "pass"

[[checks]]
command = "cargo test --manifest-path tomlctl/Cargo.toml --lib -- cli::dispatch::tests"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/tasks::update::tests::.*dry_run/)'"
result = "not-run"
```

## What changed

- `tomlctl/src/tasks/store.rs`: new `preview`, which loads the store with `strict_read` on, so a missing store is refused with `file does not exist` and nothing is created. It passes `--verify-integrity` through, runs the closure on the in-memory store and drops it. One unit test checks that a missing store is refused and still absent afterwards.
- `tomlctl/src/tasks/update.rs`: new private `run` helper, which calls `store::mutate` for a real update and `store::preview` for a dry run. `update_many` and `update_rows` take a `dry_run: bool`. The test-only `update` passes `false`. Three tests carry the `dry_run_` prefix:
  - a positional preview over two ids reports the same `(id, ref, changed)` list as the real write, and leaves the store and sidecar bytes unchanged;
  - the same holds for an `--ndjson` row that renames `ref`;
  - a refused patch gives the same error with and without the flag, and leaves the bytes unchanged.
- `tomlctl/src/tasks/dispatch.rs`: the `Update` arm passes `dry_run` through. It adds `"dry_run": true` to the single-row envelope and to the batch envelope only under the flag, so a real update prints exactly what it printed before.
- `tomlctl/src/cli/types/tasks.rs`: the `--dry-run` flag on `Update`.
- `claude/skills/tomlctl/references/tasks-write.md`: a `--dry-run` row in the flag table and a `dry_run` row in the envelope table.

I left the task 14 edits I found in `update.rs` and `tasks-write.md` (probe and `spec.ref` echo) in place and built on them.

The first clippy run failed on `tomlctl/src/review/resolve.rs`, which a sibling worker holds, because its edit was still in progress. The next run was clean.

The accept check is marked `Run by: gate`, so I did not run it. The `cli::dispatch::tests` subset was run because a `claude/**/*.md` file was edited.
