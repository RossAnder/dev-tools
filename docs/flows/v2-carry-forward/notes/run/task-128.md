Status: done — the task store answers which accept entry a task and an index name, and the five callers ask it

```toml run-note
files_touched = ["tomlctl/src/tasks/schema.rs", "tomlctl/src/plan/gate/list.rs", "tomlctl/src/plan/gate/record.rs", "tomlctl/src/plan/run_visual.rs", "tomlctl/src/review/tier.rs"]

[[provides]]
symbol = "Store::accept_of"
path = "tomlctl/src/tasks/schema.rs"
use = "the accept entry at a 0-based index of the row with a given task id"
changed = ""

[[provides]]
symbol = "Store::accept_of_ref"
path = "tomlctl/src/tasks/schema.rs"
use = "the accept entry at a 0-based index of the spec with a given ref"
changed = ""

[[reuse]]
need = "the accept entry a task or ref and an index name"
found = "tomlctl/src/plan/gate/list.rs accept_of_source"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 128"
result = "pass"
```

## What changed

- `tomlctl/src/tasks/schema.rs`: added `Store::accept_of` (task id and index) and `Store::accept_of_ref` (ref and index).
- `tomlctl/src/plan/gate/list.rs`: `accept_of_source` still parses its source and now asks the store; the proof check lookup calls `accept_of`.
- `tomlctl/src/plan/gate/record.rs`: the proof evaluation calls `accept_of`.
- `tomlctl/src/plan/run_visual.rs`: the look check keeps finding its row first and calls `accept_of_ref`.
- `tomlctl/src/review/tier.rs`: the probe proof calls `accept_of_ref`.

`tomlctl/src/plan/task_check.rs` indexes a spec it already holds and is unchanged. No caller sees a difference.
