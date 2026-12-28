Status: done — a duplicate takes an optional `own`, and `plan duplicates` counts a milestone's own shipped copies

```toml run-note
files_touched = [
  "tomlctl/src/plan/schema_duplicates.rs",
  "tomlctl/src/plan/schema.rs",
  "tomlctl/src/plan/run_duplicates.rs",
  "tomlctl/src/plan/duplicates.rs",
  "tomlctl/tests/plan_duplicates.rs",
  "claude/skills/tomlctl/references/plan-duplicates.md",
  "claude/skills/tomlctl/references/plan-store.md",
]

[[provides]]
symbol = "DuplicateCheck::own_shipped"
path = "tomlctl/src/plan/schema_duplicates.rs"
use = "count the shipped duplicates the checked change wrote a copy of, none when any duplicate does not say"
changed = ""

[[provides]]
symbol = "OWN_COPY_SCHEMA_VERSION"
path = "tomlctl/src/plan/schema.rs"
use = "the newest plan store stamp; the next added shape goes above it in write_version"
changed = "SCHEMA_VERSION is now 16"

[[reuse]]
need = "read an optional boolean from a stored duplicate"
found = "tomlctl/src/plan/schema.rs bool_or_false"
did = "called"

[[reuse]]
need = "read a required-if-present boolean from a note's block"
found = "tomlctl/src/plan/run_duplicates.rs noted"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 6"
result = "pass"
```

## What changed

- `schema_duplicates.rs`: `Duplicate` has `own: Option<bool>`, read and written only when present; `DuplicateCheck::own_shipped` counts it.
- `schema.rs`: stamp 16 (`OWN_COPY_SCHEMA_VERSION`) while a stored duplicate carries `own`.
- `run_duplicates.rs`: the note's block may give `own`; a value that is not a boolean is refused with the other faults.
- `duplicates.rs`: the first line says `N its own in shipped code`, and the digest has `duplicates.own`; both are left out when any duplicate lacks `own`. The `plan run duplicates` report is unchanged.
- `plan_duplicates.rs`: one test for the count and one for the stamp.
- The two reference pages describe the key, the figure and the stamp.

A check that found no duplicate has no duplicate lacking `own`, so it reports `0 its own in shipped code`, including a check stored before this change.
