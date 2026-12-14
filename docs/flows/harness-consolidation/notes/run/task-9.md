Status: done — plan close integration tests added and passing

```toml run-note
files_touched = ["tomlctl/tests/plan_close.rs", "tomlctl/tests/it.rs"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 9"
result = "pass"
```

## What changed

- `tomlctl/tests/plan_close.rs`: six tests covering the refusal without plan.toml, a pending row (milestone named), a done row without a commit stamp, a clean close (status complete, registry entry gone, both sidecars verify), warnings for open and scheduled findings and an unlinked backlog claim that still close, and a second close reporting already_closed.
- `tomlctl/tests/it.rs`: `mod plan_close;`.

The fixture registers the flow with `flow active add`, since `plan open` leaves a draft out of the registry.
