Status: done — task removal finds a task's unapplied requests through `schema_request::unapplied_for`

```toml run-note
files_touched = ["tomlctl/src/plan/schema_request.rs", "tomlctl/src/tasks/remove.rs"]

[[provides]]
symbol = "schema_request::unapplied_for"
path = "tomlctl/src/plan/schema_request.rs"
use = "the requests one task posted that the drain has not yet applied, in store order"
changed = "visible to the whole crate, not only the plan module"

[[reuse]]
need = "pick a task's unapplied requests"
found = "tomlctl/src/plan/schema_request.rs unapplied_for"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 35"
result = "pass"
```

## What changed

`tomlctl/src/plan/schema_request.rs`: `unapplied_for` is now `pub(crate)`.

`tomlctl/src/tasks/remove.rs`: the records a removal reports iterate `unapplied_for` in place of their own copy of the filter. The order of the reported records is unchanged.
