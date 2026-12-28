Status: done — both refused-select cases now reach the refused selection and leave the written file unchanged

```toml run-note
files_touched = ["tomlctl/tests/output_options.rs"]

[[reuse]]
need = "open a plan for the plan progress case"
found = "tomlctl/tests/output_options.rs open_plan"
did = "called"

[[checks]]
command = "tomlctl plan task-check --slug reuse-before-copy --task 247"
result = "pass"
```

## What changed

`tomlctl/tests/output_options.rs`: `a_bad_select_leaves_the_written_file_alone` now calls `open_plan` for `PLAN_SLUG` before its calls, so `plan progress` gets as far as shaping its report, and each case asserts that stderr names `nope`. Both pass, so `plan progress` leaves the feed unchanged when the selection is refused.
