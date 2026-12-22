Status: done — the write that creates a covered store first brings a local clone's exclude block up to date

```toml run-note
files_touched = [
  "tomlctl/src/flow/tracking.rs",
  "tomlctl/src/io.rs",
  "tomlctl/tests/flow_tracking.rs",
  "claude/skills/tomlctl/references/flow.md",
]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 28"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(tracking) | test(the_exclude_block) | test(local_mode)'"
result = "pass"
```

## What changed

- `tomlctl/src/io.rs`: `write_serialized_with_sidecar` calls `tracking::refresh_block_for_new_store` before `layout::stamp_if_fresh`.
- `tomlctl/src/flow/tracking.rs`: the new function returns at once, with no git process, when the store exists, when the path names no flow data, or when no pattern covers it. Otherwise it reads the clone's mode and, for `local` only, runs `write_block`. A `.claude` directory below the top of the work tree is left alone, since the patterns are anchored at the top.
- `tomlctl/tests/flow_tracking.rs`: five `exclude_refresh` tests, covering the first owner add, tracked and unset clones, an existing store and an uncovered path, a refresh that fails, and a symlinked exclude file.
- `claude/skills/tomlctl/references/flow.md`: one paragraph on the refresh under `flow tracking`.

## Choices

- `write_block` now replaces the exclude file in one rename. The refresh runs unasked, possibly in several processes at once, and a truncating write could let a second process read a half-written file and drop the user's lines. The alternative was a lock, but tomlctl's locks are kept per work tree while linked work trees share the exclude file. The file's permissions and a symlink at its path are kept.
- A local clone with no block at all also gets one, as `flow tracking --set local` would write.
- The failure warning uses the crate's `advise!`, which `io.rs` requires for every advisory. It prints only when stderr is a terminal, so an agent whose stderr is captured does not see it. The reference text says so. The failure test checks that the store is written, not the warning text.
- `cargo xtask migrate` may now refresh the block when it creates a renamed store, before its own rewrite step. The result is the same, but its `done` list can then omit the "rewrote the local-mode block" line. This comes from reading the code; no xtask test was run.
