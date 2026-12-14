Status: done — plan modules read review store and run-dir names from crate::layout

```toml run-note
files_touched = ["tomlctl/src/plan/store.rs", "tomlctl/src/plan/lane.rs", "tomlctl/src/plan/emit.rs", "tomlctl/src/plan/claims.rs"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 4"
result = "pass"
```

## What changed

- store.rs: REVIEW_STORE_FILE is now a re-export of the layout constant.
- lane.rs: REVIEW_STORE aliases layout::REVIEW_STORE_FILE.
- emit.rs: REVIEW_RUNS_DIR imported from layout; FLOW_REVIEW_SUFFIX and SCOPE_REVIEW_PREFIX became functions built from layout constants.
- claims.rs: FlowPaths builds the review store path from layout::REVIEW_STORE_FILE.
