Status: done — `review triage` and `review apply` read the ids they are given through one function

```toml run-note
files_touched = ["tomlctl/src/review/mod.rs", "tomlctl/src/review/apply.rs", "tomlctl/src/review/triage.rs"]

[[provides]]
symbol = "review::distinct_ids"
path = "tomlctl/src/review/mod.rs"
use = "read the finding ids a review verb is given: trimmed, no blanks or repeats, an empty list refused in the verb's name"
changed = ""

[[reuse]]
need = "read the finding ids a review verb is given"
found = "tomlctl/src/review/triage.rs distinct_ids"
did = "extended"

[[reuse]]
need = "drop repeats in first-seen order"
found = "tomlctl/src/convert.rs distinct"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 110"
result = "pass"
```

## What changed

- `tomlctl/src/review/mod.rs`: `distinct_ids` lives here, takes the verb as an argument and drops repeats with `convert::distinct`.
- `tomlctl/src/review/apply.rs`: `execute` calls it in place of its own loop.
- `tomlctl/src/review/triage.rs`: its copy is removed; both callers use the shared one.

`review show` is unchanged and still keeps repeats.
