Status: done — one function now gives the latest start of a milestone's finished reproduce runs

```toml run-note
files_touched = ["tomlctl/src/plan/checkpoint.rs", "tomlctl/src/plan/emit.rs", "tomlctl/src/plan/next.rs"]

[[provides]]
symbol = "checkpoint::last_reproduce"
path = "tomlctl/src/plan/checkpoint.rs"
use = "when a milestone's reproduce check last started, counting finished runs only"
changed = ""

[[reuse]]
need = "latest start of a milestone's finished reproduce runs"
found = "tomlctl/src/plan/emit.rs dispatched_files"
did = "extended"

[[reuse]]
need = "the implement step name of a milestone"
found = "tomlctl/src/plan/checkpoint.rs implement_step"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 61"
result = "pass"
```

## What changed

- `tomlctl/src/plan/checkpoint.rs`: added `last_reproduce` beside `first_launch`, carrying the comment that an abandoned run never checked anything.
- `tomlctl/src/plan/emit.rs`: `dispatched_files` calls `checkpoint::last_reproduce` and `checkpoint::implement_step`.
- `tomlctl/src/plan/next.rs`: `reproduce_ran_since` is removed; the step rule compares `last_reproduce` with the fix round's time.

The first two task-check calls failed on one test, `cli::dispatch::tests::finding_classes::a_class_key_of_another_record_is_no_finding_class`, in a file another task held and was editing. The call made after that task finished exited 0.
