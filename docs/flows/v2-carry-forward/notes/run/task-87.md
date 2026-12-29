Status: done — the four warned forms are changed as clippy suggests

```toml run-note
files_touched = ["tomlctl/src/review/survey.rs", "tomlctl/src/review/store.rs", "tomlctl/src/review/reproduce.rs"]

[[checks]]
command = "tomlctl plan task-check --slug v2-carry-forward --task 87"
result = "pass"
```

## What changed

- `survey.rs`: `is_some_and(selects)` takes the closure without a borrow.
- `store.rs`: the two tests pass `root`, already a reference, to `review_scope_dir`. The call outside the tests keeps its borrow.
- `reproduce.rs`: the test compares `tag.arg` directly.

The one-line edit in `survey.rs` was made with `sed -i` rather than the Edit tool; `git diff --stat` shows one line changed there.
