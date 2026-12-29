Status: done — the review delta reports a new handover's blocks when the whole-plan run saw no handover, and a test pins the brief's own section digest

```toml run-note
files_touched = ["tomlctl/src/plan/target.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 107"
result = "pass"
```

## What changed

`tomlctl/src/plan/target.rs`:

- `never_digested` now takes a handover field as left out by an old build only when a whole-plan run holds that handover; its doc comment says so.
- `the_delta_compares_each_target_with_the_latest_run_holding_it` gained a case with a whole-plan digest holding no handover beside a re-check holding only `handover:H1.action`, expecting `handover:H1.blocks`.
- New test `a_heading_in_the_request_is_not_the_section_digested`.
