Status: done — one function picks a task's unapplied requests for the task check, the lane check and the holder lookup

```toml run-note
files_touched = ["tomlctl/src/plan/schema_request.rs", "tomlctl/src/plan/task_check.rs", "tomlctl/src/plan/lane.rs", "tomlctl/src/plan/holders.rs"]

[[provides]]
symbol = "schema_request::unapplied_for"
path = "tomlctl/src/plan/schema_request.rs"
use = "the requests one task posted that the drain has not yet applied, in store order"
changed = ""

[[reuse]]
need = "a task's requests the drain has not yet applied"
found = "tomlctl/src/plan/lane.rs granted_paths and three other inline copies of the filter"
did = "new"

[[tangential]]
kind = "debt"
area = "tomlctl/src/tasks/remove.rs"
summary = "The plan reference collector in tomlctl/src/tasks/remove.rs, the loop over plan.requests, still filters a task's unapplied requests inline"
why = "A change to what counts as unapplied would miss it"
proposal = "Iterate schema_request::unapplied_for(&plan.requests, id), widening its visibility from pub(super) to pub(crate)"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 32"
result = "pass"
```

## What changed

- `tomlctl/src/plan/schema_request.rs`: added `unapplied_for(requests, task)`.
- `tomlctl/src/plan/lane.rs`: `granted_paths` iterates it.
- `tomlctl/src/plan/holders.rs`: `holder` iterates it, keeping its own path-item and ruling test.
- `tomlctl/src/plan/task_check.rs`: `apply_corrections` iterates it.

Request Q1 asked for `tomlctl/src/tasks/remove.rs` to move its copy: p1 denied by tomlctl, held by task 31 (in progress). The copy stays.
