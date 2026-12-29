Status: done — the two unverified reads are built with `ReadIntegrityArgs::unverified`

```toml run-note
files_touched = ["tomlctl/src/lib.rs", "tomlctl/src/plan/lane.rs"]

[[reuse]]
need = "read flags with both checks off"
found = "tomlctl/src/cli/types/shared.rs ReadIntegrityArgs::unverified"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 88"
result = "pass"
```

## What changed

- `tomlctl/src/lib.rs`: `snapshot_if_changed` builds its read flags with `ReadIntegrityArgs::unverified`.
- `tomlctl/src/plan/lane.rs`: the store read in `run_store_digest` does the same. The struct that passes on the caller's `verify_integrity` is unchanged.

Request Q5: change item c1 (accept entry 0) was granted by the orchestrator. The stored check also matched the `verify_integrity: false` field of the two `WriteIntegrityArgs` literals in `lib.rs`, which are write flags outside this task. The amended check matches only a `ReadIntegrityArgs` literal.
