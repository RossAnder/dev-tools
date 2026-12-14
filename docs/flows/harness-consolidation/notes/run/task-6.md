Status: done — review commands, lens root and ledger regex now read crate::layout

```toml run-note
files_touched = ["tomlctl/src/review/fields.rs", "tomlctl/src/review/catalogue.rs", "tomlctl/src/agents/correlate.rs"]

[[checks]]
command = "tomlctl plan task-check --slug harness-consolidation --task 6"
result = "pass"
```

## What changed
- fields.rs: COMMANDS is now crate::layout::REVIEW_COMMANDS.
- catalogue.rs: default root joins crate::layout::LENS_SKILL_DIR.
- correlate.rs: ledger regex built with format!, review store name from REVIEW_STORE_FILE (escaped, .toml stripped); v1 alternatives unchanged.
