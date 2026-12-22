Status: done — a flow-bound run's scope holds the files a clean merge stamp brought in

```toml run-note
files_touched = ["tomlctl/src/review/bounds.rs", "tomlctl/tests/review_runs.rs", "claude/skills/tomlctl/references/review-runs.md"]

[[checks]]
command = "tomlctl plan task-check --slug accretion-guards --task 47"
result = "pass"
```

## What changed

- `tomlctl/src/review/bounds.rs`: the constant `SHOW_FIRST_PARENT` holds the `show` arguments and the comment on why. `scope_holds` and `compute` both pass it. The follow-up `git log` call and the coverage rules are unchanged.
- `tomlctl/tests/review_runs.rs`: added `flow_bounds_scope_holds_the_files_a_merge_stamp_brought_in`.
- `claude/skills/tomlctl/references/review-runs.md`: the `--flow-bounds` paragraph says a merge stamp counts the files it changes against its first parent.

The test was added first and the task check run before the fix: it failed with the side branch's file missing from the scope. After the fix the check passes.

`bounds.rs` and `review_runs.rs` already held uncommitted edits when this task started; they were left as found.
