Status: done — F79, F80, F87 fixed in migrate-transcripts

```toml run-note
files_touched = ["xtask/src/migrate_transcripts.rs", "xtask/tests/migrate_transcripts.rs"]

[[checks]]
command = "tomlctl plan task-check --slug trustworthy-flow-runs --task 34"
result = "pass"

[[checks]]
command = "cargo test --manifest-path xtask/Cargo.toml --test migrate_transcripts"
result = "pass"
```

## What changed
- migrate_transcripts.rs: relativise rewrites the Claude shape only for harness claude-code/empty with a non-empty session_id; other rows return None; doc comment updated; unit case added. Linked-worktree message reworded.
- tests/migrate_transcripts.rs: added `an_unreadable_store_is_named_and_fails_the_run`.
