Status: done — closed-flow promote test now seeds `complete`

```toml run-note
files_touched = ["tomlctl/tests/backlog_write.rs"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 89"
result = "pass"
```

## What changed
`tomlctl/tests/backlog_write.rs`: `promote_into_a_closed_flow_needs_allow_closed` seeds the flow at `complete` and expects `` `complete` `` in the refusal message. Other assertions unchanged.
