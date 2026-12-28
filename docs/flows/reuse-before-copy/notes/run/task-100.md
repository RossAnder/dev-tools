Status: done — datetimes that both carry an offset compare as instants

```toml run-note
files_touched = ["tomlctl/src/convert.rs", "tomlctl/src/query.rs", "claude/skills/tomlctl/references/query.md"]

[[provides]]
symbol = "convert::cmp_datetime"
path = "tomlctl/src/convert.rs"
use = "order a stored datetime against a query right-hand side"
changed = "two datetimes that both carry an offset compare as instants, whatever offset each is written with"

[[reuse]]
need = "turn a stored datetime into an instant"
found = "tomlctl/src/time.rs instant"
did = "called"

[[reuse]]
need = "order a datetime field against a query right-hand side"
found = "tomlctl/src/convert.rs cmp_datetime"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 100"
result = "pass"
```

## What changed

- `tomlctl/src/convert.rs`: `cmp_datetime` compares the two instants when `time::instant` reads both sides, and the Display text otherwise. The bare-date arm is as before. The doc comment matches.
- `tomlctl/src/query.rs`: new test `a_datetime_matches_in_any_offset`.
- `claude/skills/tomlctl/references/query.md`: one sentence beside the "Same-day dates" paragraph.

The test was added before the first run of the task check, since the reproducer did not exist yet. That run failed on the new test with no rows found for `+00:00`, and the run after the fix passed.
