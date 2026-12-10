Status: done — added two integration tests for `review run start --flow-bounds`

```toml run-note
files_touched = ["tomlctl/tests/review_runs.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-soak-fixes --task 86"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml -E 'test(/^review_runs::flow_bounds/)'"
result = "pass"
```

## What changed
`tomlctl/tests/review_runs.rs`: a stamped-flow test (stored base is the oldest stamp's parent, stored and printed scope are the stamped files, stamps printed, follow_ups empty then one after a later commit) and a refusal test (plan family, supplied scope, --scope instead of --slug). No change to runs.rs.
