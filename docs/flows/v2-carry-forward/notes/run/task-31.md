Status: done — one latest-attempt lookup and one lenient plan store read

```toml run-note
files_touched = [
  "tomlctl/src/plan/schema.rs",
  "tomlctl/src/plan/store.rs",
  "tomlctl/src/tasks/update.rs",
  "tomlctl/src/tasks/remove.rs",
  "tomlctl/src/plan/view/usable.rs",
  "tomlctl/src/plan/emit.rs",
  "tomlctl/src/review/stats.rs",
]

[[provides]]
symbol = "PlanStore::latest_attempt"
path = "tomlctl/src/plan/schema.rs"
use = "the last recorded attempt of a task"
changed = ""
owns = "a task's latest recorded attempt"

[[provides]]
symbol = "plan::store::load_readable"
path = "tomlctl/src/plan/store.rs"
use = "read a plan store by path where a missing or unreadable one counts as none"
changed = ""
owns = "reading a flow's plan store where a failure counts as none"

[[reuse]]
need = "the latest recorded attempt of a task"
found = "inline rfind in update.rs, usable.rs and emit.rs"
did = "new"

[[reuse]]
need = "a lenient read of the plan store"
found = "tomlctl/src/plan/store.rs load"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 31"
result = "pass"
```

## What changed

- `plan/schema.rs`: added `PlanStore::latest_attempt`.
- `plan/store.rs`: added `load_readable`, which wraps `load` with no sidecar or strict check.
- `tasks/update.rs`: `readable_plan` is gone; `record_owners` resolves the slug and calls `load_readable` and `latest_attempt`.
- `tasks/remove.rs`: `plan_records_naming` calls `load_readable`.
- `plan/view/usable.rs`, `plan/emit.rs`: call `latest_attempt`.
- `review/stats.rs`: `first_approval` calls `load_readable`. Its `is_file` test is dropped, since a missing store already fails `load` and yields none.

Request Q2: item p1 (`tomlctl/src/review/stats.rs`) granted.

The edits to the source files were made with a short Python replacement script rather than the Edit tool. It kept line endings and required each old text to match exactly once; the diff holds only the intended changes.
