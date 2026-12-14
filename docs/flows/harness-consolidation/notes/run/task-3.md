Status: done — layout module added with today's names; review store reads them from it

```toml run-note
files_touched = ["tomlctl/src/layout.rs", "tomlctl/src/lib.rs", "tomlctl/src/review/store.rs"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 3"
result = "pass"
```

## What changed
- tomlctl/src/layout.rs: new, holds REVIEW_STORE_FILE, REVIEW_SCOPE_DIR, REVIEW_RUNS_DIR, IMPLEMENT_RUNS_DIR, REVIEW_COMMANDS, LENS_SKILL_DIR.
- tomlctl/src/lib.rs: `pub mod layout;` and header comment names it the public module.
- tomlctl/src/review/store.rs: STORE_FILE, SCOPE_DIR, RUNS_DIR are now aliased imports from layout.
