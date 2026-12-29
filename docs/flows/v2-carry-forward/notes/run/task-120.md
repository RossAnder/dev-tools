Status: done — the seven test sites call `ReadIntegrityArgs::unverified()` and the three helpers that only returned it are gone

```toml run-note
files_touched = [
  "tomlctl/src/tasks/snapshot.rs",
  "tomlctl/src/backlog/cluster.rs",
  "tomlctl/src/backlog/check.rs",
  "tomlctl/src/backlog/query.rs",
  "tomlctl/src/plan/next.rs",
  "tomlctl/src/review/store.rs",
]

[[reuse]]
need = "read arguments with both checks off"
found = "tomlctl/src/cli/types/shared.rs ReadIntegrityArgs::unverified"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 120"
result = "pass"
```

## What changed

Test modules only; no shipped code or behaviour changed.

- `tasks/snapshot.rs`: `args()` deleted, its three uses call `ReadIntegrityArgs::unverified()`. The strict literal stays.
- `backlog/cluster.rs`: `read_args()` deleted, its three uses replaced.
- `backlog/check.rs`: `read_args()` deleted, its one use replaced in the struct update.
- `backlog/query.rs`, `plan/next.rs`, `review/store.rs` (two sites): the literal replaced in place.

A multi-line search of `tomlctl/src` and `tomlctl/tests` before the edit found these seven literals and no others. The task check's formatter rewrapped the longer calls in `cluster.rs` and `snapshot.rs`.
