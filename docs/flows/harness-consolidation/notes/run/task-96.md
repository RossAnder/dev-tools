Status: done — -v2 names replaced in the 16 files' tests, messages and docs

```toml run-note
files_touched = ["tomlctl/src/plan/gate/run_dir.rs","tomlctl/src/plan/gate/record.rs","tomlctl/src/plan/request.rs","tomlctl/src/plan/run_report.rs","tomlctl/src/plan/schema_request.rs","tomlctl/src/plan/schema.rs","tomlctl/src/plan/store.rs","tomlctl/src/plan/progress.rs","tomlctl/src/plan/stage.rs","tomlctl/src/plan/note_sources.rs","tomlctl/src/gate/run_list.rs","tomlctl/src/agents/record.rs","tomlctl/src/store_guard.rs","tomlctl/src/review/reconcile.rs"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 96"
result = "pass"
```

## What changed
Plain names for run-dir paths, review store paths, command and Workflow names, doc comments and the note_sources fixture path. In plan/store.rs the test's empty review store body became `schema_version = 3\n`, since the store now requires its version. holders.rs and check.rs needed no edit (already plain). Test literals stay literals rather than layout consts.
