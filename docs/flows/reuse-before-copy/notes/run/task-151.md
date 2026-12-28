Status: done — a refused output option now stops the two writing verbs before they write, and no longer fails the task check

```toml run-note
files_touched = ["tomlctl/src/review/digest.rs", "tomlctl/src/plan/progress.rs", "tomlctl/src/plan/task_check.rs", "tomlctl/tests/output_options.rs", "tomlctl/tests/plan_task_check.rs"]

[[reuse]]
need = "shape a report before the verb writes its file"
found = "tomlctl/src/output.rs print_json_line_after"
did = "called"

[[reuse]]
need = "print a result that must not fail on a shaping error"
found = "tomlctl/src/output.rs print_json_compact"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 151"
result = "pass"
```

## What changed

- `tomlctl/src/review/digest.rs`: `report` writes the markdown inside `print_json_line_after`, and the comment defending the old order is gone.
- `tomlctl/src/plan/progress.rs`: `progress` writes the feed inside `print_json_line_after`.
- `tomlctl/src/plan/task_check.rs`: the final line is printed with `print_json_compact`; the `--list` branch is unchanged.
- `tomlctl/tests/output_options.rs`: a test that `review report --out` and `plan progress` with `--select nope` fail and leave their file as it was.
- `tomlctl/tests/plan_task_check.rs`: a test that the task check with `--select nope` exits 0 over passing checks, prints its result and warns.
