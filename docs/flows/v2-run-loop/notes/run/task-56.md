Status: done — review apply now refreshes every run's digest entry that holds the applied record

```toml run-note
files_touched = ["tomlctl/src/review/apply.rs", "tomlctl/tests/plan_approve.rs"]

[[checks]]
command = "cargo clippy --manifest-path tomlctl/Cargo.toml"
result = "pass"

[[checks]]
command = "cargo nextest run -E 'test(/^plan_approve::apply_refreshes/)'"
result = "pass"
```

## What changed
- `stamp` in apply.rs inserts the post-edit hash into the finding's own run and into every other run whose plan_digest already holds the key.
- plan_approve.rs: new test with a later run that digested the same target; after apply and finishing both, the delta is empty.
