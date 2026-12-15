Status: done — backlog projection fills problem, proposal and value

```toml run-note
files_touched = ["tomlctl/src/review/query.rs", "tomlctl/tests/review_query.rs"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 8"
result = "pass"
```

## What changed
- `query.rs` `backlog_row`: rationale and challenges go to `problem`, alternative to `proposal`, adoption cost to `value` ("Adoption cost: ..."); no `context` key. A defect now projects as kind `defect` (was `bug`).
- `review_query.rs`: the backlog projection test is renamed `the_backlog_projection_fills_the_new_fields` and asserts the new fields.
