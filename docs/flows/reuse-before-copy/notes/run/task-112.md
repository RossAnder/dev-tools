Status: done — a proposal's date is read through `time::as_date` and `time::instant`

```toml run-note
files_touched = ["tomlctl/src/review/settle.rs"]

[[reuse]]
need = "read a stored date, native or quoted"
found = "tomlctl/src/time.rs as_date"
did = "called"

[[reuse]]
need = "turn a stored datetime into a timestamp"
found = "tomlctl/src/time.rs instant"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 112"
result = "pass"
```

## What changed

`tomlctl/src/review/settle.rs`: `proposal_at` is removed. It had one caller and said no more than the two
calls it now consists of, so `deferred` reads the `proposal_at` field through `time::as_date` and
`time::instant` directly. A native datetime and a quoted one both still count; a quoted value is now read
as a TOML datetime before it becomes an instant.

`deferred` still parses a run's `started` string into a timestamp itself. That field is a plain string,
not a stored TOML value, and the task names only the proposal's date.
