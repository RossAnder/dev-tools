Status: done — added two unit tests for back_up in convert.rs

```toml run-note
files_touched = ["tomlctl/src/backlog/convert.rs"]

[[checks]]
command = "tomlctl plan task-check --slug flow-steering --task 53"
result = "pass"

[[checks]]
command = "cargo nextest run --manifest-path tomlctl/Cargo.toml --lib -E 'test(/backlog::convert::tests::(a_linked|repeated)/)'"
result = "pass"
```

## What changed
tomlctl/src/backlog/convert.rs: added `a_linked_worktree_backs_up_into_the_common_git_directory` (returns early without git) and `repeated_backups_never_overwrite_an_earlier_one`. The formatter was applied by the task check. An unused-import warning at the FIELD_PROBLEM import (line ~503) predates this task.
