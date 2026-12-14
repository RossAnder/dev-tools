Status: done — store guard, review stats and flow tracking now read harness names from crate::layout

```toml run-note
files_touched = ["tomlctl/src/store_guard.rs", "tomlctl/src/review/stats.rs", "tomlctl/src/flow/tracking.rs"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 5"
result = "pass"
```

## What changed
- store_guard.rs: review scope dir and store file names from layout.
- review/stats.rs: store walk uses layout store file and scope dir.
- flow/tracking.rs: RUNS_DIR aliases layout::IMPLEMENT_RUNS_DIR; PATTERNS const became `patterns()` building a Vec<String> at runtime from layout constants; its three users in the file were updated.
