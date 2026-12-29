Status: done — a listed check now carries the id its run gives it, and a deferred one carries none

```toml run-note
files_touched = ["tomlctl/src/plan/task_check.rs", "tomlctl/tests/plan_task_check.rs", "claude/skills/tomlctl/references/plan-task-check.md"]

[[reuse]]
need = "the id a run gives a check"
found = "tomlctl/src/plan/gate/run_dir.rs entry_id"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 91"
result = "pass"
```

## What changed

- `tomlctl/src/plan/task_check.rs`: `plan task-check --list` numbers only the checks the call would run, through `run_dir::entry_id`; a check left to the gate has no `id`.
- `tomlctl/tests/plan_task_check.rs`: added `a_listed_check_has_the_id_its_run_gives_it`, with a deferred check listed before another.
- `claude/skills/tomlctl/references/plan-task-check.md`: the `--list` row says so.
