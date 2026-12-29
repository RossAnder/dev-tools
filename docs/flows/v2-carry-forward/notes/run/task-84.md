Status: done — one method judges finished-or-open runs, and the schedule's state words are written once

```toml run-note
files_touched = [
  "tomlctl/src/plan/schema.rs",
  "tomlctl/src/plan/checkpoint.rs",
  "tomlctl/src/plan/duplicates.rs",
  "tomlctl/src/plan/progress.rs",
  "tomlctl/src/plan/next.rs",
  "tomlctl/src/tasks/milestones.rs",
]

[[provides]]
symbol = "Run::ran_or_is_running"
path = "tomlctl/src/plan/schema.rs"
use = "tell a finished or open run from a skipped or abandoned one"
changed = ""
owns = "which runs of a step count as having run"

[[provides]]
symbol = "DONE, UNSTAMPED, DEFERRED and the other state words"
path = "tomlctl/src/tasks/milestones.rs"
use = "name a milestone's schedule state"
changed = "they are now visible across the crate"
owns = "the words for a milestone's schedule state"

[[reuse]]
need = "judge whether a run finished or is open"
found = "tomlctl/src/plan/schema.rs Run::is_open"
did = "followed"

[[reuse]]
need = "the words for a milestone's schedule state"
found = "tomlctl/src/tasks/milestones.rs constants"
did = "extended"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 84"
result = "pass"
```

## What changed

- `tomlctl/src/plan/schema.rs`: added `Run::ran_or_is_running` beside `is_open`; its comment says why skipped and abandoned runs are left out.
- `tomlctl/src/plan/checkpoint.rs`: `departs` calls the method; `DONE`, `EMPTY` and the two words of `UNELABORATED` are imported.
- `tomlctl/src/plan/duplicates.rs`: `fix_time` calls the method.
- `tomlctl/src/plan/progress.rs`: `implement_runs` calls the method; the unused `RunState` import is gone.
- `tomlctl/src/plan/next.rs`: `DONE` and `UNSTAMPED` are imported.
- `tomlctl/src/tasks/milestones.rs`: the state words are `pub(crate)`.

The readers that leave out only skipped runs are unchanged.
