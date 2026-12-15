Status: done — schedule.rs and close.rs call stage::elaborating; unused import removed

```toml run-note
files_touched = ["tomlctl/src/plan/schedule.rs", "tomlctl/src/plan/close.rs", "tomlctl/src/backlog/edit.rs"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 76"
result = "pass"
```

## What changed
- schedule.rs and close.rs: removed the ELABORATE_PREFIX constant and BTreeSet import; both call `super::stage::elaborating`. stage.rs unchanged (visibility already sufficient).
- backlog/edit.rs: removed the unused test import FIELD_PROBLEM.
