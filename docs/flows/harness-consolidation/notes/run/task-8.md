Status: done — plan_close registered in FEATURES, capabilities test, README; plan close case added to output_options.

```toml run-note
files_touched = ["tomlctl/src/cli/types/mod.rs", "tomlctl/tests/capabilities.rs", "tomlctl/README.md", "tomlctl/tests/output_options.rs"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 8"
result = "pass"
```

## What changed
- FEATURES, the capabilities test copy and the README sample block and feature table carry `plan_close` (already in the tree when I arrived).
- output_options.rs: CLOSE_SLUG fixture flow (all rows done with a commit stamp), a `plan close` write case, and an execution-record.toml put into fixture() so the render-progress-log and flow record cases keep passing.
